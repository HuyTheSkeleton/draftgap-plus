#![cfg_attr(
    all(windows, not(debug_assertions), not(test)),
    windows_subsystem = "windows"
)]
mod data;
mod ui;
use data::Data;
use draftgap_native::{
    draft::{self, Team},
    league::{self, Event},
    stats::{build_url, ROLES, SITES},
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::mpsc, thread};
use ui::{DamageMix, Detail, DraftWindow, Metric, Pick, Portrait, Row};

enum Message {
    League(Event),
    Loaded(Result<Data, String>),
    Icons(data::Portraits),
}
#[derive(Clone)]
struct Sender(mpsc::Sender<Message>, slint::Weak<DraftWindow>);
impl Sender {
    fn send(&self, msg: Message) -> bool {
        self.0.send(msg).is_ok()
            && self
                .1
                .upgrade_in_event_loop(|w| w.invoke_received())
                .is_ok()
    }
    fn load(&self) {
        let sender = self.clone();
        thread::spawn(move || {
            let result = data::load();
            let version = result
                .as_ref()
                .ok()
                .map(|data| data.current.version.clone());
            if sender.send(Message::Loaded(result)) {
                if let Some(icons) = version.and_then(|v| data::portraits(&v)) {
                    sender.send(Message::Icons(icons));
                }
            }
        });
    }
}

#[derive(Default)]
struct Board {
    data: Option<Data>,
    manual: [Team; 2],
    event: Option<Event>,
    teams: [Team; 2],
    icons: HashMap<String, Portrait>,
}
fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}
fn percent(rate: f64) -> SharedString {
    format!("{:.2}%", 100. * rate).into()
}
fn normalize(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase()
}
fn mix(data: &Data, team: &Team) -> DamageMix {
    let Some([physical, magic, pure]) = draft::damage_shares(&data.current, team) else {
        return DamageMix::default();
    };
    DamageMix {
        physical: physical as f32,
        magic: magic as f32,
        legend: format!(
            "Phys {:.0}% · Magic {:.0}% · True {:.0}%",
            physical * 100.,
            magic * 100.,
            pure * 100.
        )
        .into(),
    }
}
fn metric(title: &str, rate: f64, absolute: bool) -> Metric {
    let diff = (rate - 0.5) * 100.;
    let direction = if diff.abs() < 0.005 {
        0
    } else if diff > 0. {
        1
    } else {
        -1
    };
    let value = if absolute {
        percent(rate)
    } else if direction == 0 {
        "0.00 pp".into()
    } else {
        format!("{diff:+.2} pp").into()
    };
    Metric {
        title: title.into(),
        value,
        direction,
    }
}
impl Board {
    fn analysis(&self, w: &DraftWindow, data: &Data, team: &Team, enemy: &Team, bans: &[String]) {
        let mut trial = team.clone();
        let key = w.get_preview_key().to_string();
        let slot = w.get_preview_slot() as usize;
        w.set_preview_title(SharedString::new());
        if let Some(champion) = data.current.champions.get(&key).filter(|_| {
            slot < 5
                && trial[slot].is_none()
                && !bans.contains(&key)
                && !team.iter().chain(enemy).flatten().any(|k| k == &key)
        }) {
            w.set_preview_title(format!("Preview: {} · {}", champion.name, ROLES[slot]).into());
            trial[slot] = Some(key);
        } else {
            w.set_preview_key(SharedString::new());
        }
        let mut rows = vec![];
        let summary = draft::analyze(&data.current, &data.history, &trial, enemy, |row| {
            use draft::Factor::*;
            let (a, b, relation) = match (w.get_category(), row.factor) {
                (0, Matchup(a, b)) => (a, self.pick(enemy[b].as_deref(), b), "vs"),
                (1, Duo(a, b)) => (a, self.pick(trial[b].as_deref(), b), "+"),
                (2, Champion(a)) => (a, Pick::default(), ""),
                _ => return,
            };
            let mut impact = metric("", row.rate, false);
            if row.games == 0.0 && !relation.is_empty() {
                impact.value = "—".into();
            }
            rows.push((
                row.rate,
                Detail {
                    first: self.pick(trial[a].as_deref(), a),
                    second: b,
                    relation: relation.into(),
                    games: format!("{:.0}", row.games).into(),
                    impact,
                },
            ));
        });
        rows.sort_by(|a, b| b.0.total_cmp(&a.0));
        w.set_details(model(rows.into_iter().map(|(_, row)| row).collect()));
        w.set_metrics(model(vec![
            metric("Champions", summary.champions, false),
            metric("Duos", summary.duos, false),
            metric("Matchups", summary.matchups, false),
            metric("Overall", summary.overall, true),
        ]));
    }
    fn pick(&self, key: Option<&str>, slot: usize) -> Pick {
        let champ = key.and_then(|k| self.data.as_ref()?.current.champions.get(k));
        Pick {
            name: champ.map_or(key.unwrap_or_default(), |c| &c.name).into(),
            role: ROLES[slot].into(),
            icon: champ
                .and_then(|c| self.icons.get(&c.id))
                .cloned()
                .unwrap_or_default(),
        }
    }
    fn render(&mut self, w: &DraftWindow) {
        let bans = match &self.event {
            Some(Event::Draft {
                allies,
                enemies,
                fixed,
                bans,
            }) => {
                self.teams = [allies.clone(), enemies.clone()];
                if let Some(data) = &self.data {
                    for (team, mask) in self.teams.iter_mut().zip(fixed) {
                        *team = data.current.predict(team, *mask);
                    }
                }
                w.set_connection("●  Live champion select".into());
                bans.as_slice()
            }
            other => {
                self.teams = self.manual.clone();
                w.set_connection(
                    if matches!(other, Some(Event::Lobby)) {
                        "●  League connected"
                    } else {
                        "Manual draft  ·  League offline"
                    }
                    .into(),
                );
                &[]
            }
        };
        w.set_live(matches!(self.event, Some(Event::Draft { .. })));
        let side = |i: usize| {
            model(
                self.teams[i]
                    .iter()
                    .enumerate()
                    .map(|(slot, k)| self.pick(k.as_deref(), slot))
                    .collect(),
            )
        };
        w.set_allies(side(0));
        w.set_enemies(side(1));
        let Some(data) = &self.data else { return };
        w.set_ready(true);
        w.set_patch(
            format!(
                "Patch {}{}",
                data.current.version,
                if data.cached { " · cached" } else { "" }
            )
            .into(),
        );
        let i = w.get_opponent() as usize;
        let (team, enemy) = (&self.teams[i], &self.teams[1 - i]);
        let baseline = draft::winrate(&data.current, &data.history, team, enemy);
        let ally = if i == 0 { baseline } else { 1. - baseline };
        w.set_ally_rate(percent(ally));
        w.set_enemy_rate(percent(1. - ally));
        w.set_ally_mix(mix(data, &self.teams[0]));
        w.set_enemy_mix(mix(data, &self.teams[1]));
        if w.get_analysis() {
            self.analysis(w, data, team, enemy, bans);
            return;
        }
        let query = normalize(&w.get_query());
        let role = w.get_filter();
        let rows = draft::suggestions(&data.current, &data.history, team, enemy)
            .into_iter()
            .filter(|s| {
                let c = &data.current.champions[&s.key];
                (role < 0 || role == s.role as i32)
                    && !bans.contains(&s.key)
                    && (query.is_empty()
                        || normalize(&c.name).contains(&query)
                        || normalize(&c.id).contains(&query))
            })
            .map(|s| Row {
                pick: self.pick(Some(&s.key), s.role),
                key: s.key.into(),
                slot: s.role as i32,
                tier: s.tier.into(),
                games: format!("{:.0}", s.games).into(),
                delta: format!("{:+.2}%", 100. * (s.winrate - baseline)).into(),
                positive: s.winrate >= baseline,
                rate: percent(s.winrate),
            })
            .collect();
        w.set_rows(model(rows));
        w.set_notice(
            if w.get_live() {
                format!(
                    "Live · {} bans · Roles estimated where unassigned · Read only",
                    bans.len()
                )
            } else {
                "Click a row to pick · Select a sidebar slot to filter · × removes a pick".into()
            }
            .into(),
        );
    }
    fn receive(&mut self, w: &DraftWindow, msg: Message) {
        match msg {
            Message::League(event) => {
                if w.get_live() != matches!(event, Event::Draft { .. }) {
                    clear_filters(w);
                }
                if matches!(event, Event::Draft { .. }) {
                    w.set_preview_key(SharedString::new());
                }
                self.event = Some(event);
            }
            Message::Loaded(Ok(data)) => self.data = Some(data),
            Message::Loaded(Err(err)) => {
                w.set_failed(true);
                w.set_notice(format!("Could not load draft data: {err}").into());
            }
            Message::Icons(icons) => {
                let mut sheets = HashMap::new();
                for (id, (path, s)) in icons {
                    let image = sheets
                        .entry(path.clone())
                        .or_insert_with(|| slint::Image::load_from_path(&path).ok());
                    if let Some(sheet) = image {
                        self.icons.insert(
                            id,
                            Portrait {
                                sheet: sheet.clone(),
                                sx: s.x,
                                sy: s.y,
                                w: s.w,
                                h: s.h,
                            },
                        );
                    }
                }
            }
        }
        self.render(w);
    }
}
fn clear_filters(w: &DraftWindow) {
    w.set_analysis(false);
    w.set_preview_key(SharedString::new());
    w.set_filter(-1);
    w.set_query(SharedString::new());
    w.set_opponent(false);
}
fn main() -> Result<(), slint::PlatformError> {
    let window = DraftWindow::new()?;
    window.set_sites(model(SITES.into_iter().map(SharedString::from).collect()));
    let (tx, rx) = mpsc::channel();
    let sender = Sender(tx, window.as_weak());
    let board = Rc::new(RefCell::new(Board::default()));
    board.borrow_mut().render(&window);
    let state = board.clone();
    let weak = window.as_weak();
    window.on_received(move || {
        let w = weak.unwrap();
        for msg in rx.try_iter() {
            state.borrow_mut().receive(&w, msg);
        }
    });
    let weak = window.as_weak();
    let retry = sender.clone();
    window.on_retry(move || {
        let w = weak.unwrap();
        w.set_failed(false);
        w.set_notice("Retrying…".into());
        retry.load();
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_refresh(move || state.borrow_mut().render(&weak.unwrap()));
    let state = board.clone();
    let weak = window.as_weak();
    window.on_assign(move |key, slot| {
        let w = weak.unwrap();
        let mut board = state.borrow_mut();
        let i = w.get_opponent() as usize;
        if w.get_live()
            || !(0..5).contains(&slot)
            || board.manual[i][slot as usize].is_some()
            || board
                .manual
                .iter()
                .flatten()
                .flatten()
                .any(|k| k == key.as_str())
        {
            return;
        }
        board.manual[i][slot as usize] = Some(key.to_string());
        w.set_filter(-1);
        w.set_query(SharedString::new());
        board.render(&w);
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_remove(move |enemy, slot| {
        let w = weak.unwrap();
        if w.get_live() {
            return;
        }
        let mut board = state.borrow_mut();
        board.manual[enemy as usize][slot as usize] = None;
        w.set_preview_key(SharedString::new());
        w.set_analysis(false);
        w.set_opponent(enemy);
        w.set_query(SharedString::new());
        w.set_filter(slot);
        board.render(&w);
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_reset(move || {
        let w = weak.unwrap();
        if w.get_live() {
            return;
        }
        let mut board = state.borrow_mut();
        board.manual = Default::default();
        clear_filters(&w);
        board.render(&w);
    });
    let weak = window.as_weak();
    window.on_stats(move |enemy, slot| {
        let w = weak.unwrap();
        let board = board.borrow();
        let slot = slot as usize;
        let Some(key) = &board.teams[enemy as usize][slot] else {
            return;
        };
        let Some(champ) = board
            .data
            .as_ref()
            .and_then(|d| d.current.champions.get(key))
        else {
            return;
        };
        if let Ok(url) = build_url(&champ.id, ROLES[slot], &w.get_provider()) {
            if webbrowser::open(&url).is_err() {
                w.set_notice("Couldn't open your default browser.".into());
            }
        }
    });
    sender.load();
    league::watch(move |event| sender.send(Message::League(event)));
    window.run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::{
        platform::{
            self,
            software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        },
        Model, PhysicalSize, Rgb8Pixel,
    };

    struct Headless(Rc<MinimalSoftwareWindow>);
    impl platform::Platform for Headless {
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    #[ignore = "requires published datasets in native/target"]
    fn draft_screen() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.set_sites(model(SITES.into_iter().map(SharedString::from).collect()));
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(1220, 790));
        let load = |name| {
            draft::Dataset::parse(&std::fs::read(format!("target/{name}.json")).unwrap()).unwrap()
        };
        let mut board = Board::default();
        board.receive(
            &w,
            Message::Loaded(Ok(Data {
                current: load("current-patch"),
                history: load("30-days"),
                cached: false,
            })),
        );
        if let Some(icons) =
            data::read_portraits(|name, _| Some(std::path::Path::new("target").join(name)))
        {
            board.receive(&w, Message::Icons(icons));
            assert!(board.icons.contains_key("Ahri"));
        }
        w.set_query("Ahri".into());
        w.set_filter(2);
        board.render(&w);
        assert_eq!(w.get_rows().row_data(0).unwrap().key, "103");
        board.manual[0][2] = Some("103".into());
        clear_filters(&w);
        board.render(&w);
        assert!(w.get_rows().iter().all(|r| r.slot != 2 && r.key != "103"));
        let mut enemies = Team::default();
        enemies[0] = Some("238".into());
        board.receive(
            &w,
            Message::League(Event::Draft {
                allies: board.manual[0].clone(),
                enemies,
                fixed: [[true; 5], [false; 5]],
                bans: vec!["14".into()],
            }),
        );
        assert!(w.get_live());
        assert_eq!(w.get_enemies().row_data(2).unwrap().name, "Zed");
        assert!(w.get_rows().iter().all(|r| r.key != "14"));
        let mut pixels = vec![Rgb8Pixel::default(); 1220 * 790];
        assert!(screen.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, 1220);
        }));
        let rgb: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write("target/draft.rgb", rgb).unwrap();
        let original = board.teams.clone();
        let baseline = w.get_ally_rate();
        let candidate = w.get_rows().row_data(0).unwrap();
        w.set_preview_key(candidate.key.clone());
        w.set_preview_slot(candidate.slot);
        w.set_analysis(true);
        board.render(&w);
        assert_eq!(w.get_metrics().row_data(3).unwrap().value, candidate.rate);
        assert_eq!(w.get_details().row_count(), 2);
        assert_eq!(board.teams, original);
        assert_eq!(w.get_ally_rate(), baseline);
        assert!(!w.get_ally_mix().legend.is_empty());
        screen.request_redraw();
        assert!(screen.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, 1220);
        }));
        let rgb: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write("target/analysis.rgb", rgb).unwrap();
        w.set_category(1);
        board.render(&w);
        assert_eq!(w.get_details().row_count(), 1);
        let mut live = board.event.clone().unwrap();
        if let Event::Draft { bans, .. } = &mut live {
            bans.push(candidate.key.to_string());
        }
        board.receive(&w, Message::League(live));
        assert!(w.get_preview_key().is_empty());
        assert_eq!(w.get_details().row_count(), 0);
        assert_eq!(w.get_metrics().row_data(3).unwrap().value, baseline);
        board.receive(&w, Message::League(Event::Lobby));
        assert!(!w.get_live());
        assert_eq!(board.teams, board.manual);
    }
}
