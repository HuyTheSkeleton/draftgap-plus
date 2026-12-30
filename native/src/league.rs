use reqwest::{blocking::Client, header::CONTENT_TYPE, redirect, Certificate, StatusCode};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

mod events;

/// Session positions map to the input slots before prediction or local overrides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Live {
    pub slots: [[usize; 5]; 2],
    pub cells: [[Option<i64>; 5]; 2],
    pub local: Option<i64>,
    pub next: Option<i64>,
    pub local_hover: Option<String>,
    pub local_pick_action: Option<i64>,
    pub local_picking: bool,
}

impl Default for Live {
    fn default() -> Self {
        Self {
            slots: [[0, 1, 2, 3, 4]; 2],
            cells: [[None; 5]; 2],
            local: None,
            next: None,
            local_hover: None,
            local_pick_action: None,
            local_picking: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Hover { action_id: i64, champion_id: i64 },
    LockIn { action_id: i64, champion_id: i64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionResult {
    pub command: Command,
    pub ok: bool,
}

impl Live {
    pub fn local_slot(&self) -> Option<usize> {
        self.ally_position(self.local)
            .map(|position| self.slots[0][position])
    }

    pub fn ally_position(&self, cell: Option<i64>) -> Option<usize> {
        let id = cell?;
        self.cells[0].iter().position(|c| *c == Some(id))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Offline,
    /// The client is reachable but has no active champ select session.
    Lobby,
    InGame,
    Draft {
        allies: [Option<String>; 5],
        enemies: [Option<String>; 5],
        hovers: [crate::draft::Team; 2],
        // Requested role by input slot. Duplicate requests are resolved only
        // after Board knows which intents participate in this composition.
        assigned: [[Option<usize>; 5]; 2],
        bans: Vec<String>,
        live: Live,
    },
}

/// Delivers the initial state and subsequent changes on a worker thread.
/// Returning false from the callback stops the worker.
pub fn watch(
    enabled: Arc<AtomicBool>,
    send: impl Fn(Event) -> bool + Send + 'static,
    send_pickable: impl Fn(HashSet<String>) -> bool + Send + 'static,
    send_favorites: impl Fn(Vec<(String, usize)>) -> bool + Send + 'static,
    send_action: impl Fn(ActionResult) -> bool + Send + 'static,
) -> mpsc::Sender<Command> {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let active: Arc<Mutex<Option<Connection>>> = Arc::new(Mutex::new(None));
    let cmd_active = active.clone();
    let cmd_enabled = enabled.clone();
    thread::spawn(move || {
        let Ok(client) = client() else {
            return;
        };
        let mut pending = None;
        loop {
            let mut command = match pending.take() {
                Some(command) => command,
                None => match cmd_rx.recv() {
                    Ok(command) => command,
                    Err(_) => return,
                },
            };
            while matches!(command, Command::Hover { .. }) {
                match cmd_rx.try_recv() {
                    Ok(next @ Command::Hover { .. }) => command = next,
                    Ok(next) => {
                        pending = Some(next);
                        break;
                    }
                    Err(_) => break,
                }
            }
            let ok = cmd_enabled.load(Ordering::Relaxed)
                && cmd_active
                    .lock()
                    .ok()
                    .and_then(|guard| guard.clone())
                    .is_some_and(|lcu| lcu.execute(&client, &command));
            if !send_action(ActionResult { command, ok }) {
                return;
            }
        }
    });
    thread::spawn(move || {
        let Ok(client) = client() else {
            send(Event::Offline);
            return;
        };
        let mut previous = None;
        let mut publish = |event: &Event| {
            if previous.as_ref() == Some(event) {
                return true;
            }
            previous = Some(event.clone());
            send(event.clone())
        };
        loop {
            if !enabled.load(Ordering::Relaxed) {
                if !publish(&Event::Offline) {
                    return;
                }
                thread::sleep(Duration::from_millis(500));
                continue;
            }
            if let Some(lcu) = discover() {
                if let Ok(mut guard) = active.lock() {
                    *guard = Some(lcu.clone());
                }
                let keep_going = lcu.follow(
                    &client,
                    &enabled,
                    &mut publish,
                    &send_pickable,
                    &send_favorites,
                );
                if let Ok(mut guard) = active.lock() {
                    *guard = None;
                }
                if !keep_going {
                    return;
                }
            }
            // League can close its client UI during a match. Don't keep trying
            // to discover it or make session requests until the game exits.
            if game_running() {
                if !publish(&Event::InGame) {
                    return;
                }
                while game_running() {
                    if !enabled.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_secs(5));
                }
            } else {
                if !publish(&Event::Offline) {
                    return;
                }
                thread::sleep(Duration::from_secs(5));
            }
        }
    });
    cmd_tx
}

fn client() -> reqwest::Result<Client> {
    Client::builder()
        .https_only(true)
        .no_proxy()
        .redirect(redirect::Policy::none())
        .tls_built_in_root_certs(false)
        .add_root_certificate(Certificate::from_pem(RIOT_GAMES_CERTIFICATE.as_bytes())?)
        .timeout(Duration::from_secs(3))
        .build()
}

#[derive(Clone)]
struct Connection {
    port: u16,
    token: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ActionPatch {
    champion_id: i64,
    completed: bool,
}

impl Connection {
    fn parse(line: &str) -> Option<Self> {
        let mut port = None;
        let mut token = None;
        for arg in line.split_ascii_whitespace() {
            let arg = arg.trim_matches('"');
            if let Some(value) = arg.strip_prefix("--app-port=") {
                port = value
                    .trim_matches('"')
                    .parse::<u16>()
                    .ok()
                    .filter(|p| *p != 0);
            } else if let Some(value) = arg.strip_prefix("--remoting-auth-token=") {
                let value = value.trim_matches('"');
                if !value.is_empty()
                    && value
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                {
                    token = Some(value.to_owned());
                }
            }
        }
        Some(Self {
            port: port?,
            token: token?,
        })
    }

    // Subscribe before taking a snapshot so picks during startup aren't missed.
    // A broken socket alone must never clear the live board or role overrides.
    fn follow(
        &self,
        client: &Client,
        enabled: &AtomicBool,
        publish: &mut impl FnMut(&Event) -> bool,
        send_pickable: &impl Fn(HashSet<String>) -> bool,
        send_favorites: &impl Fn(Vec<(String, usize)>) -> bool,
    ) -> bool {
        let mut lookup = PickableLookup::default();
        let mut stream = events::subscribe(self);
        let mut retry = Instant::now() + Duration::from_secs(30);
        let mut current = self.poll(client);
        let mut favorites_fetched = false;
        while let Some(event) = current {
            if !enabled.load(Ordering::Relaxed) {
                return true;
            }
            // Session deletion also occurs on a dodge. Only a running match
            // should release the socket and put the worker into standby.
            if matches!(event, Event::Lobby) && game_running() {
                break;
            }
            if !publish(&event) {
                return false;
            }
            if matches!(event, Event::Draft { .. }) {
                if !favorites_fetched {
                    favorites_fetched = true;
                    if let Some(favorites) = self.grid_favorites(client) {
                        if !send_favorites(favorites) {
                            return false;
                        }
                    }
                }
            } else {
                favorites_fetched = false;
            }
            if !matches!(event, Event::Draft { .. }) {
                lookup = PickableLookup::default();
            } else if let Some(ids) = lookup.fetch(Instant::now(), || self.pickable(client)) {
                if !send_pickable(ids) {
                    return false;
                }
            }
            if let Some(socket) = &mut stream {
                let (next, keep_stream) =
                    events::reconcile(events::next(socket, &event), &event, || self.poll(client));
                current = next;
                if !keep_stream {
                    stream = None;
                    retry = Instant::now() + Duration::from_secs(30);
                }
            } else {
                if matches!(event, Event::Lobby) && Instant::now() >= retry {
                    stream = events::subscribe(self);
                    retry = Instant::now() + Duration::from_secs(30);
                } else {
                    thread::sleep(if matches!(event, Event::Lobby) {
                        Duration::from_secs(1)
                    } else {
                        Duration::from_millis(500)
                    });
                }
                current = self.poll(client);
            }
        }
        true
    }

    fn pickable(&self, client: &Client) -> Option<HashSet<String>> {
        let response = client
            .get(format!(
                "https://127.0.0.1:{}/lol-champ-select/v1/pickable-champion-ids",
                self.port
            ))
            .basic_auth("riot", Some(&self.token))
            .timeout(Duration::from_millis(500))
            .send()
            .ok()?;
        if response.status() != StatusCode::OK {
            return None;
        }
        parse_pickable(&response.bytes().ok()?)
    }

    fn grid_favorites(&self, client: &Client) -> Option<Vec<(String, usize)>> {
        let response = client
            .get(format!(
                "https://127.0.0.1:{}/lol-champ-select/v1/all-grid-champions",
                self.port
            ))
            .basic_auth("riot", Some(&self.token))
            .timeout(Duration::from_millis(500))
            .send()
            .ok()?;
        if response.status() != StatusCode::OK {
            return None;
        }
        parse_grid_favorites(&response.bytes().ok()?)
    }

    fn execute(&self, client: &Client, command: &Command) -> bool {
        let (action_id, patch) = match *command {
            Command::Hover {
                action_id,
                champion_id,
            } => (
                action_id,
                ActionPatch {
                    champion_id,
                    completed: false,
                },
            ),
            Command::LockIn {
                action_id,
                champion_id,
            } => (
                action_id,
                ActionPatch {
                    champion_id,
                    completed: true,
                },
            ),
        };
        let Ok(body) = serde_json::to_vec(&patch) else {
            return false;
        };
        client
            .patch(format!(
                "https://127.0.0.1:{}/lol-champ-select/v1/session/actions/{}",
                self.port, action_id
            ))
            .basic_auth("riot", Some(&self.token))
            .header(CONTENT_TYPE, "application/json")
            .timeout(Duration::from_secs(2))
            .body(body)
            .send()
            .is_ok_and(|response| response.status().is_success())
    }

    fn poll(&self, client: &Client) -> Option<Event> {
        let response = client
            .get(format!(
                "https://127.0.0.1:{}/lol-champ-select/v1/session",
                self.port
            ))
            .basic_auth("riot", Some(&self.token))
            .send()
            .ok()?;
        match response.status() {
            StatusCode::NOT_FOUND => Some(Event::Lobby),
            StatusCode::OK => parse_session(&response.bytes().ok()?),
            _ => None,
        }
    }
}

// The client may not have populated this list when the session first appears.
// Retry on existing sync ticks only, never on every hover or UI refresh.
#[derive(Default)]
struct PickableLookup {
    attempts: u8,
    retry_at: Option<Instant>,
}

impl PickableLookup {
    fn fetch(
        &mut self,
        now: Instant,
        request: impl FnOnce() -> Option<HashSet<String>>,
    ) -> Option<HashSet<String>> {
        if self.attempts >= 3 || self.retry_at.is_some_and(|time| time > now) {
            return None;
        }
        let result = request();
        self.attempts = if result.is_some() {
            3
        } else {
            self.attempts + 1
        };
        self.retry_at = Some(now + Duration::from_secs(2));
        result
    }
}

fn parse_pickable(bytes: &[u8]) -> Option<HashSet<String>> {
    let ids: Vec<i32> = serde_json::from_slice(bytes).ok()?;
    let ids: HashSet<_> = ids
        .into_iter()
        .filter(|&id| id > 0)
        .map(|id| id.to_string())
        .collect();
    (!ids.is_empty()).then_some(ids)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GridChampion {
    id: i64,
    #[serde(default)]
    positions_favorited: Vec<String>,
}

fn parse_grid_favorites(bytes: &[u8]) -> Option<Vec<(String, usize)>> {
    let champions: Vec<GridChampion> = serde_json::from_slice(bytes).ok()?;
    let favorites: Vec<_> = champions
        .into_iter()
        .filter(|champion| champion.id > 0)
        .flat_map(|champion| {
            let key = champion.id.to_string();
            champion
                .positions_favorited
                .into_iter()
                .filter_map(|position| role(&position).map(|role| (key.clone(), role)))
                .collect::<Vec<_>>()
        })
        .collect();
    (!favorites.is_empty()).then_some(favorites)
}

fn game_running() -> bool {
    #[cfg(windows)]
    return process_running("League of Legends.exe") == Some(true);
    #[cfg(not(windows))]
    false
}

/// Updates must also be safe with LCU disabled, disconnected or between events.
#[cfg(windows)]
pub fn clear_for_update() -> bool {
    [
        "LeagueClientUx.exe",
        "LeagueClient.exe",
        "League of Legends.exe",
    ]
    .iter()
    .all(|name| process_running(name) == Some(false))
}

#[cfg(windows)]
fn process_running(name: &str) -> Option<bool> {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE},
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        },
    };

    // SAFETY: transfer the valid snapshot to OwnedHandle exactly once. Each call
    // writes to a sized PROCESSENTRY32W while the snapshot is still alive.
    unsafe {
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if raw == INVALID_HANDLE_VALUE {
            return None;
        }
        let snapshot = OwnedHandle::from_raw_handle(raw);
        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = Process32FirstW(snapshot.as_raw_handle(), &mut entry);
        while found != 0 {
            let end = entry.szExeFile.iter().position(|&c| c == 0)?;
            if end == name.len()
                && String::from_utf16_lossy(&entry.szExeFile[..end]).eq_ignore_ascii_case(name)
            {
                return Some(true);
            }
            found = Process32NextW(snapshot.as_raw_handle(), &mut entry);
        }
        (GetLastError() == ERROR_NO_MORE_FILES).then_some(false)
    }
}

#[cfg(windows)]
#[test]
fn snapshot_finds_current_process_and_handles_absent_names() {
    let exe = std::env::current_exe().unwrap();
    let name = exe.file_name().unwrap().to_str().unwrap();
    assert_eq!(process_running(&name.to_ascii_uppercase()), Some(true));
    assert_eq!(process_running("not/a/process"), Some(false));
}

#[cfg(windows)]
fn discover() -> Option<Connection> {
    use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};

    // Fall back to the existing lookup on snapshot errors, not on confirmed absence.
    if process_running("LeagueClientUx.exe") == Some(false) {
        return None;
    }
    let powershell = PathBuf::from(std::env::var_os("SystemRoot")?)
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    let output = Command::new(powershell)
        .creation_flags(0x08000000) // CREATE_NO_WINDOW
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"])
        .arg(r#"Get-CimInstance -ClassName Win32_Process -Filter "Name='LeagueClientUx.exe'" -Property CommandLine -OperationTimeoutSec 3 | Select-Object -ExpandProperty CommandLine"#)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    // Never combine fields from different processes or log their command lines.
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(Connection::parse)
}

#[cfg(not(windows))]
fn discover() -> Option<Connection> {
    None
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    local_player_cell_id: Option<i64>,
    my_team: Vec<Player>,
    their_team: Vec<Player>,
    #[serde(default)]
    actions: Vec<Vec<Action>>,
    #[serde(default)]
    bans: Bans,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Player {
    cell_id: Option<i64>,
    assigned_position: Option<String>,
    champion_id: Option<i64>,
    champion_pick_intent: Option<i64>,
}

#[derive(Deserialize)]
struct Action {
    #[serde(default)]
    id: Option<i64>,
    #[serde(rename = "type")]
    kind: String,
    completed: bool,
    #[serde(default, rename = "isInProgress")]
    is_in_progress: bool,
    #[serde(rename = "championId")]
    champion_id: Option<i64>,
    #[serde(rename = "actorCellId")]
    actor_cell_id: Option<i64>,
    #[serde(rename = "isAllyAction")]
    is_ally_action: Option<bool>,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Bans {
    my_team_bans: Vec<i64>,
    their_team_bans: Vec<i64>,
}

fn role(position: &str) -> Option<usize> {
    match position.to_ascii_lowercase().as_str() {
        "top" => Some(0),
        "jungle" => Some(1),
        "middle" | "mid" => Some(2),
        "bottom" | "adc" | "bot" => Some(3),
        "utility" | "support" => Some(4),
        _ => None,
    }
}

fn picks(
    players: Vec<Player>,
    order: &mut [usize; 5],
    local_cell: Option<i64>,
    local_uncompleted: bool,
    unavailable: &mut HashSet<i64>,
) -> (crate::draft::Team, crate::draft::Team, [Option<usize>; 5]) {
    // Reserve even unpicked players' roles so later locks don't shift unknowns.
    let mut players: Vec<_> = players.iter().take(5).enumerate().collect();
    players.sort_by_key(|(_, p)| p.cell_id);
    let mut vacant = players.len();
    let mut slots = [None; 5];
    let mut unknown = Vec::new();
    for player in players {
        match player.1.assigned_position.as_deref().and_then(role) {
            Some(i) if slots[i].is_none() => slots[i] = Some(player),
            _ => unknown.push(player),
        }
    }
    let mut remaining = unknown.into_iter();
    for (role, slot) in slots.iter_mut().enumerate() {
        *slot = slot.or_else(|| remaining.next());
        if let Some((position, _)) = slot {
            order[*position] = role;
        } else {
            order[vacant] = role;
            vacant += 1;
        }
    }
    let slots = slots.map(|slot| slot.map(|(_, player)| player));
    let assigned = slots.map(|slot| slot?.assigned_position.as_deref().and_then(role));
    let locks = slots.map(|slot| {
        let player = slot?;
        if local_uncompleted && local_cell.is_some() && player.cell_id == local_cell {
            return None;
        }
        player.champion_id.filter(|id| *id > 0)
    });
    let hovers = std::array::from_fn(|i| {
        let player = slots[i]?;
        if locks[i].is_some() || (local_cell.is_some() && player.cell_id == local_cell) {
            return None;
        }
        player
            .champion_pick_intent
            .filter(|id| *id > 0 && unavailable.insert(*id))
            .map(|id| id.to_string())
    });
    (
        locks.map(|id| id.map(|id| id.to_string())),
        hovers,
        assigned,
    )
}

fn parse_session(bytes: &[u8]) -> Option<Event> {
    Some(session_event(serde_json::from_slice(bytes).ok()?))
}

fn session_event(session: Session) -> Event {
    let mut live = Live {
        local: session.local_player_cell_id,
        ..Live::default()
    };
    for (cells, team) in live
        .cells
        .iter_mut()
        .zip([&session.my_team, &session.their_team])
    {
        for (cell, player) in cells.iter_mut().zip(team) {
            *cell = player.cell_id;
        }
    }
    if let Some(action) = session
        .actions
        .iter()
        .flatten()
        .find(|a| a.kind == "pick" && !a.completed)
    {
        if action.is_ally_action == Some(true) && live.ally_position(action.actor_cell_id).is_some()
        {
            live.next = action.actor_cell_id;
        }
    }
    let local = session.local_player_cell_id;
    let local_action = local.and_then(|cell| {
        let mut actions = session
            .actions
            .iter()
            .flatten()
            .filter(|a| a.kind == "pick" && !a.completed && a.actor_cell_id == Some(cell));
        let first = actions.next()?;
        if first.is_in_progress {
            Some(first)
        } else {
            actions.find(|a| a.is_in_progress).or(Some(first))
        }
    });
    let local_uncompleted = local_action.is_some();
    let local_action_champ = local_action.and_then(|a| a.champion_id.filter(|&id| id > 0));
    if let Some(action) = local_action {
        live.local_pick_action = action.id;
        live.local_picking = action.is_in_progress;
    }
    let local_player_hover = local.and_then(|cell| {
        let player = session.my_team.iter().find(|p| p.cell_id == Some(cell))?;
        let champ = if local_uncompleted {
            local_action_champ.or_else(|| player.champion_id.filter(|&id| id > 0))
        } else if player.champion_id.is_some_and(|id| id > 0) {
            return None;
        } else {
            None
        };
        champ.or_else(|| player.champion_pick_intent.filter(|&id| id > 0))
    });
    let mut bans: Vec<_> = session
        .actions
        .into_iter()
        .flatten()
        .filter(|a| a.completed && a.kind == "ban")
        .filter_map(|a| a.champion_id)
        .chain(session.bans.my_team_bans)
        .chain(session.bans.their_team_bans)
        .filter(|id| *id > 0)
        .collect();
    // The same ban can appear in both sources, in different orders across polls.
    bans.sort_unstable();
    bans.dedup();
    // Both teams' locks take priority, then the first eligible hover wins.
    let mut unavailable: HashSet<_> = bans.iter().copied().collect();
    unavailable.extend(
        session
            .my_team
            .iter()
            .filter(|player| !(local_uncompleted && local.is_some() && player.cell_id == local))
            .chain(&session.their_team)
            .filter_map(|player| player.champion_id.filter(|&id| id > 0)),
    );
    live.local_hover = local_player_hover
        .filter(|id| !unavailable.contains(id))
        .map(|id| id.to_string());
    let (allies, ally_hovers, ours) = picks(
        session.my_team,
        &mut live.slots[0],
        local,
        local_uncompleted,
        &mut unavailable,
    );
    let (enemies, enemy_hovers, theirs) = picks(
        session.their_team,
        &mut live.slots[1],
        local,
        false,
        &mut unavailable,
    );
    Event::Draft {
        allies,
        enemies,
        hovers: [ally_hovers, enemy_hovers],
        assigned: [ours, theirs],
        bans: bans.into_iter().map(|id| id.to_string()).collect(),
        live,
    }
}

const RIOT_GAMES_CERTIFICATE: &str = "-----BEGIN CERTIFICATE-----
MIIEIDCCAwgCCQDJC+QAdVx4UDANBgkqhkiG9w0BAQUFADCB0TELMAkGA1UEBhMC
VVMxEzARBgNVBAgTCkNhbGlmb3JuaWExFTATBgNVBAcTDFNhbnRhIE1vbmljYTET
MBEGA1UEChMKUmlvdCBHYW1lczEdMBsGA1UECxMUTG9MIEdhbWUgRW5naW5lZXJp
bmcxMzAxBgNVBAMTKkxvTCBHYW1lIEVuZ2luZWVyaW5nIENlcnRpZmljYXRlIEF1
dGhvcml0eTEtMCsGCSqGSIb3DQEJARYeZ2FtZXRlY2hub2xvZ2llc0ByaW90Z2Ft
ZXMuY29tMB4XDTEzMTIwNDAwNDgzOVoXDTQzMTEyNzAwNDgzOVowgdExCzAJBgNV
BAYTAlVTMRMwEQYDVQQIEwpDYWxpZm9ybmlhMRUwEwYDVQQHEwxTYW50YSBNb25p
Y2ExEzARBgNVBAoTClJpb3QgR2FtZXMxHTAbBgNVBAsTFExvTCBHYW1lIEVuZ2lu
ZWVyaW5nMTMwMQYDVQQDEypMb0wgR2FtZSBFbmdpbmVlcmluZyBDZXJ0aWZpY2F0
ZSBBdXRob3JpdHkxLTArBgkqhkiG9w0BCQEWHmdhbWV0ZWNobm9sb2dpZXNAcmlv
dGdhbWVzLmNvbTCCASIwDQYJKoZIhvcNAQEBBQADggEPADCCAQoCggEBAKoJemF/
6PNG3GRJGbjzImTdOo1OJRDI7noRwJgDqkaJFkwv0X8aPUGbZSUzUO23cQcCgpYj
21ygzKu5dtCN2EcQVVpNtyPuM2V4eEGr1woodzALtufL3Nlyh6g5jKKuDIfeUBHv
JNyQf2h3Uha16lnrXmz9o9wsX/jf+jUAljBJqsMeACOpXfuZy+YKUCxSPOZaYTLC
y+0GQfiT431pJHBQlrXAUwzOmaJPQ7M6mLfsnpHibSkxUfMfHROaYCZ/sbWKl3lr
ZA9DbwaKKfS1Iw0ucAeDudyuqb4JntGU/W0aboKA0c3YB02mxAM4oDnqseuKV/CX
8SQAiaXnYotuNXMCAwEAATANBgkqhkiG9w0BAQUFAAOCAQEAf3KPmddqEqqC8iLs
lcd0euC4F5+USp9YsrZ3WuOzHqVxTtX3hR1scdlDXNvrsebQZUqwGdZGMS16ln3k
WObw7BbhU89tDNCN7Lt/IjT4MGRYRE+TmRc5EeIXxHkQ78bQqbmAI3GsW+7kJsoO
q3DdeE+M+BUJrhWorsAQCgUyZO166SAtKXKLIcxa+ddC49NvMQPJyzm3V+2b1roP
SvD2WV8gRYUnGmy/N0+u6ANq5EsbhZ548zZc+BI4upsWChTLyxt2RxR7+uGlS1+5
EcGfKZ+g024k/J32XP4hdho7WYAS2xMiV83CfLR/MNi8oSMaVQTdKD8cpgiWJk3L
XWehWA==
-----END CERTIFICATE-----
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pickable_ids_ignore_duplicates_and_fail_open_without_a_list() {
        assert_eq!(
            parse_pickable(b"[103,238,103,0,-1]"),
            Some(HashSet::from(["103".into(), "238".into()]))
        );
        for response in ["[]", "[0,-1]", "null", "[103,null]", "{}"] {
            assert!(parse_pickable(response.as_bytes()).is_none());
        }
    }

    #[test]
    fn pickable_lookup_is_bounded_and_stops_after_success() {
        let now = Instant::now();
        let mut lookup = PickableLookup::default();
        assert!(lookup.fetch(now, || None).is_none());
        lookup.fetch(now + Duration::from_secs(1), || panic!("early retry"));
        assert!(lookup
            .fetch(now + Duration::from_secs(2), || parse_pickable(b"[103]"))
            .is_some());
        lookup.fetch(now + Duration::from_secs(10), || panic!("already loaded"));
        let mut missing = PickableLookup::default();
        for seconds in [0, 2, 4] {
            missing.fetch(now + Duration::from_secs(seconds), || None);
        }
        missing.fetch(now + Duration::from_secs(6), || panic!("retry limit"));
    }

    #[test]
    fn parses_only_complete_lcu_arguments() {
        let connection = Connection::parse(
            r#""LeagueClientUx.exe" "--app-port=1234" --remoting-auth-token="abc-123_X""#,
        )
        .unwrap();
        assert_eq!(connection.port, 1234);
        assert_eq!(connection.token, "abc-123_X");
        for line in [
            "--app-port=1 --riotclient-auth-token=abc",
            "--app-port=65536 --remoting-auth-token=abc",
            "--app-port=0 --remoting-auth-token=abc",
            "--app-port=1 --remoting-auth-token=",
        ] {
            assert!(Connection::parse(line).is_none());
        }
    }

    #[test]
    fn reserves_roles_and_keeps_hovers_separate_from_locks() {
        let event = parse_session(
            br#"{
            "myTeam": [
                {"championId": 2},
                {"assignedPosition":"utility", "championId": 5},
                {"assignedPosition":"middle", "championId": 3},
                {"assignedPosition":"bottom", "championId": 4},
                {"assignedPosition":"top", "championId": 0, "championPickIntent": 1}
            ],
            "theirTeam": [
                {"cellId": 7, "championId": 9},
                {"cellId": 5, "championId": 7, "assignedPosition":"JUNGLE"},
                {"cellId": 6, "championId": 8, "assignedPosition":"jungle"}
            ]
        }"#,
        );
        assert_eq!(
            event,
            Some(Event::Draft {
                allies: [
                    None,
                    Some("2".into()),
                    Some("3".into()),
                    Some("4".into()),
                    Some("5".into())
                ],
                enemies: [
                    Some("8".into()),
                    Some("7".into()),
                    Some("9".into()),
                    None,
                    None
                ],
                hovers: [
                    [Some("1".into()), None, None, None, None],
                    [None, None, None, None, None],
                ],
                assigned: [
                    [Some(0), None, Some(2), Some(3), Some(4)],
                    [Some(1), Some(1), None, None, None]
                ],
                bans: vec![],
                live: Live {
                    slots: [[1, 4, 2, 3, 0], [2, 1, 0, 3, 4]],
                    cells: [[None; 5], [Some(7), Some(5), Some(6), None, None]],
                    ..Live::default()
                },
            })
        );
    }

    #[test]
    fn live_identity_survives_role_sorting_and_ambiguous_actors() {
        let mut session = serde_json::json!({
            "localPlayerCellId": 4,
            "myTeam": [
                {"cellId":4,"assignedPosition":"middle","championPickIntent":103},
                {"cellId":0,"assignedPosition":"utility","championPickIntent":412},
                {"cellId":3,"assignedPosition":"top"},
                {"cellId":1,"assignedPosition":"jungle"},
                {"cellId":2,"assignedPosition":"bottom"}
            ],
            "theirTeam": [
                {"cellId":9,"championId":122}, {"cellId":5,"assignedPosition":"utility"},
                {"cellId":7,"championId":254}, {"cellId":6,"assignedPosition":"bottom"},
                {"cellId":8,"assignedPosition":"middle"}
            ],
            "actions":[[{"type":"pick","completed":false,"isAllyAction":true,"actorCellId":4}]]
        });
        let parse = |value: &serde_json::Value| {
            session_event(serde_json::from_value(value.clone()).unwrap())
        };
        let Event::Draft {
            live,
            hovers,
            enemies,
            assigned,
            ..
        } = parse(&session)
        else {
            unreachable!()
        };
        assert_eq!(live.slots, [[2, 4, 0, 1, 3], [1, 4, 0, 3, 2]]);
        assert_eq!(live.local_slot(), Some(2));
        assert_eq!(live.ally_position(live.next), Some(0));
        assert_eq!(hovers[0], [None, None, None, None, Some("412".into())]);
        assert_eq!(enemies[1].as_deref(), Some("122"));
        assert_eq!(enemies[0].as_deref(), Some("254"));
        assert_eq!(assigned[1], [None, None, Some(2), Some(3), Some(4)]);
        for role in ["middle", ""] {
            session["myTeam"][2]["assignedPosition"] = role.into();
            session["myTeam"][0]["assignedPosition"] = role.into();
            session["actions"][0][0]["actorCellId"] = 4.into();
            let first = parse(&session);
            session["actions"][0][0]["actorCellId"] = 3.into();
            let second = parse(&session);
            assert_ne!(first, second);
            let Event::Draft { live, .. } = second else {
                unreachable!()
            };
            assert_eq!(live.ally_position(live.next), Some(2));
        }
    }

    #[test]
    fn reports_the_next_actor_only_for_ally_turns() {
        let event = parse_session(
            br#"{
                "myTeam": [
                    {"cellId": 1, "assignedPosition": "middle"},
                    {"cellId": 2, "assignedPosition": "top"}
                ],
                "theirTeam": [],
                "actions": [[
                    {"type":"pick", "completed":true, "actorCellId":1, "isAllyAction":true, "championId":1},
                    {"type":"pick", "completed":false, "actorCellId":2, "isAllyAction":true, "championId":0}
                ]]
            }"#,
        );
        let Some(Event::Draft { live, .. }) = event else {
            panic!("expected draft")
        };
        assert_eq!(live.next, Some(2));
        assert_eq!(live.slots[0][live.ally_position(live.next).unwrap()], 0);

        let event = parse_session(
            br#"{
                "myTeam": [{"cellId": 1, "assignedPosition": "middle"}],
                "theirTeam": [],
                "actions": [[
                    {"type":"pick", "completed":false, "actorCellId": 9, "isAllyAction": false, "championId": 0}
                ]]
            }"#,
        );
        let Some(Event::Draft { live, .. }) = event else {
            panic!("expected draft")
        };
        assert_eq!(live.next, None);
    }

    #[test]
    fn parses_favorite_positions_from_the_lcu_grid() {
        let favorites = parse_grid_favorites(
            br#"[
                {"id": 103, "positionsFavorited": ["middle", "top"]},
                {"id": 238, "positionsFavorited": ["middle"]},
                {"id": 0, "positionsFavorited": ["top"]},
                {"id": 1, "positionsFavorited": ["unknown"]}
            ]"#,
        )
        .unwrap();
        assert_eq!(
            favorites,
            vec![("103".into(), 2), ("103".into(), 0), ("238".into(), 2)]
        );
        assert!(parse_grid_favorites(b"[]").is_none());
    }

    #[test]
    fn tracks_local_hover_separately_and_keeps_uncompleted_turn_hover_out_of_locks() {
        let event = parse_session(
            br#"{
                "localPlayerCellId": 0,
                "myTeam": [
                    {"cellId": 2, "championPickIntent": 11},
                    {"cellId": 0, "assignedPosition": "middle", "championPickIntent": 10}
                ],
                "theirTeam": [],
                "actions": [[
                    {"id": 7, "type": "ban", "completed": false, "isInProgress": true, "actorCellId": 0, "isAllyAction": true},
                    {"id": 14, "type": "pick", "completed": false, "isInProgress": false, "actorCellId": 0, "isAllyAction": true}
                ]]
            }"#,
        );
        let Some(Event::Draft {
            allies,
            hovers,
            live,
            ..
        }) = event
        else {
            panic!("expected draft")
        };
        assert!(allies.iter().all(Option::is_none));
        assert_eq!(hovers[0], [Some("11".into()), None, None, None, None]);
        assert_eq!(live.local_hover.as_deref(), Some("10"));
        assert_eq!(live.local_pick_action, Some(14));
        assert!(!live.local_picking);

        let active_hover = parse_session(
            br#"{
                "localPlayerCellId": 0,
                "myTeam": [{"cellId": 0, "assignedPosition": "middle", "championId": 103, "championPickIntent": 0}],
                "theirTeam": [],
                "actions": [[
                    {"id": 14, "type": "pick", "completed": false, "isInProgress": true, "actorCellId": 0, "isAllyAction": true, "championId": 103}
                ]]
            }"#,
        );
        let Some(Event::Draft {
            allies,
            hovers,
            live,
            ..
        }) = active_hover
        else {
            panic!("expected draft")
        };
        assert!(allies.iter().all(Option::is_none));
        assert!(hovers.iter().flatten().all(Option::is_none));
        assert_eq!(live.local_hover.as_deref(), Some("103"));
        assert_eq!(live.local_pick_action, Some(14));
        assert!(live.local_picking);

        let locked = parse_session(
            br#"{
                "localPlayerCellId": 0,
                "myTeam": [{"cellId": 0, "championId": 12, "championPickIntent": 11}],
                "theirTeam": [],
                "actions": [[
                    {"id": 14, "type": "pick", "completed": true, "isInProgress": false, "actorCellId": 0, "isAllyAction": true, "championId": 12}
                ]]
            }"#,
        );
        let Some(Event::Draft {
            allies,
            hovers,
            live,
            ..
        }) = locked
        else {
            panic!("expected draft")
        };
        assert_eq!(allies[0].as_deref(), Some("12"));
        assert!(hovers.iter().flatten().all(Option::is_none));
        assert_eq!(live.local_hover, None);
        assert_eq!(live.local_pick_action, None);
        assert!(!live.local_picking);
    }

    #[test]
    fn filters_bans_duplicate_hovers_and_locks_across_teams() {
        let event = parse_session(
            br#"{
                "myTeam": [
                    {"championPickIntent": 1},
                    {"championPickIntent": 2},
                    {"championPickIntent": 3},
                    {"championPickIntent": 4},
                    {"championPickIntent": 4}
                ],
                "theirTeam": [
                    {"championId": 3, "championPickIntent": 5},
                    {"championPickIntent": 4},
                    {"championPickIntent": -1},
                    {"championPickIntent": 0},
                    {"assignedPosition": "utility", "championPickIntent": 6}
                ],
                "actions": [[{"type":"ban", "completed":true, "championId":1}]],
                "bans": {"theirTeamBans":[2]}
            }"#,
        );
        let Some(Event::Draft {
            enemies, hovers, ..
        }) = event
        else {
            panic!("expected draft")
        };
        assert_eq!(enemies[0].as_deref(), Some("3"));
        assert_eq!(hovers[0], [None, None, None, Some("4".into()), None]);
        assert_eq!(hovers[1], [None, None, None, None, Some("6".into())]);
    }

    #[test]
    fn merges_completed_and_reported_bans() {
        let event = parse_session(
            br#"{
            "myTeam": [], "theirTeam": [],
            "actions": [[
                {"type":"ban", "completed":false, "championId":1},
                {"type":"pick", "completed":true, "championId":2}
            ], [
                {"type":"ban", "completed":true, "championId":10},
                {"type":"ban", "completed":true, "championId":-1},
                {"type":"ban", "completed":true, "championId":3}
            ]],
            "bans": {"myTeamBans":[10,0], "theirTeamBans":[4,-1]}
        }"#,
        );
        let Some(Event::Draft { bans, .. }) = event else {
            panic!("expected draft")
        };
        assert_eq!(bans, ["3", "4", "10"]);
    }

    #[test]
    fn rejects_invalid_sessions() {
        assert!(parse_session(b"not json").is_none());
        assert!(parse_session(br#"{"errorCode":"RPC_ERROR"}"#).is_none());
        assert!(parse_session(br#"{"myTeam":[],"theirTeam":null}"#).is_none());
    }
}
