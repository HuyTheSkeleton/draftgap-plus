#![cfg_attr(
    all(windows, not(debug_assertions), not(test)),
    windows_subsystem = "windows"
)]
mod data;
#[cfg(windows)]
mod desktop;
mod header;
mod recorder;
mod settings;
mod ui;
#[cfg(all(windows, target_arch = "x86_64"))]
mod updater;
use data::Data;
use oxidedraft::{
    draft::{self, Team},
    league::{self, Event},
    stats::{build_url, ROLES, SITES},
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread,
};
use ui::{DamageMix, Detail, DraftWindow, Metric, Pick, Portrait, Row};

enum Message {
    League(Event),
    LeagueAction(league::ActionResult),
    Pickable(HashSet<String>),
    GridFavorites(Vec<(String, usize)>),
    Loaded(Result<Data, String>),
    Icons(data::Portraits),
    Splash(String, bool, Option<image::RgbImage>),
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

// Store teams in scoring order. Bans and UI filters apply after tier assignment.
struct CachedScores {
    team: Team,
    enemy: Team,
    scoring: draft::Scoring,
    baseline: f64,
    suggestions: std::cell::OnceCell<Vec<draft::Suggestion>>,
}

struct Splash {
    hovering: bool,
    image: Option<slint::Image>,
}

// A permutation keeps every scoring role addressable, even for empty cards.
struct PickOrder([usize; 5]);

impl Default for PickOrder {
    fn default() -> Self {
        Self([0, 1, 2, 3, 4])
    }
}

impl PickOrder {
    fn position(&self, role: usize) -> usize {
        self.0.iter().position(|&r| r == role).unwrap()
    }

    fn swap_roles(&mut self, a: usize, b: usize) {
        let (left, right) = (self.position(a), self.position(b));
        self.0.swap(left, right);
    }

    // A later occupied session position displaces an earlier role request.
    // Empty positions and disabled intents cannot displace a scored champion.
    fn apply_assignments(&mut self, team: &mut Team, assigned: [Option<usize>; 5]) -> [bool; 5] {
        let mut fixed = [false; 5];
        for (position, original) in self.0.into_iter().enumerate() {
            let Some(role) = assigned[original] else {
                continue;
            };
            let source = self.0[position];
            if team[source].is_some() {
                team.swap(source, role);
                self.swap_roles(source, role);
                fixed[role] = true;
            }
        }
        fixed
    }

    // Place scored champions first. Keep unoccupied assignments where possible,
    // then give displaced empty cards the remaining slots, never scoring them.
    fn live(slots: [usize; 5], locks: &Team, hovers: &Team, scored: &Team) -> Self {
        let mut order = Self(slots);
        for (position, source) in slots.into_iter().enumerate() {
            if let Some(key) = locks[source].as_ref().or(hovers[source].as_ref()) {
                if let Some(role) = scored.iter().position(|k| k.as_ref() == Some(key)) {
                    let other = order.position(role);
                    order.0.swap(position, other);
                }
            }
        }
        order
    }

    fn first_empty(&self, team: &Team) -> Option<usize> {
        self.0.iter().position(|&r| team[r].is_none())
    }
}

// Only retain the editable board, never the League session or player identities.
struct LastSelect {
    ended: std::time::Instant,
    locks: [Team; 2],
    order: [PickOrder; 2],
}

#[derive(Default)]
struct LocalHover {
    clicked_key: Option<String>,
    pending_hover: Option<String>,
    preferred_role: Option<usize>,
    synced_hover: Option<(String, Option<usize>)>,
    locking: bool,
    action_error: Option<String>,
}

#[derive(Default)]
struct Board {
    scores: Option<CachedScores>,
    prefs: settings::Settings,
    data: Option<Data>,
    search_names: HashMap<String, String>,
    manual: [Team; 2],
    // Empty-card hints belong to display positions, never scoring slots.
    manual_hints: [[Option<usize>; 5]; 2],
    order: [PickOrder; 2],
    live_order: [PickOrder; 2],
    last_select: Option<LastSelect>,
    unlocked: HashSet<String>,
    overrides: [Team; 2],
    event: Option<Event>,
    local_hover: LocalHover,
    lcu_commands: Option<mpsc::Sender<league::Command>>,
    pickable: Option<HashSet<String>>,
    grid_favorites: Vec<(String, usize)>,
    teams: [Team; 2],
    icons: HashMap<String, Portrait>,
    displayed: [Team; 2],
    role_probs: [HashMap<String, Vec<(usize, f64)>>; 2],
    art: HashMap<String, Splash>,
    requests: Option<mpsc::Sender<(String, bool)>>,
}
fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}
fn role_labels(slot: usize, probabilities: Option<&[(usize, f64)]>) -> Vec<ui::RoleProb> {
    let mut labels: Vec<_> = probabilities
        .unwrap_or_default()
        .iter()
        .filter(|(_, p)| *p > 0.05)
        .map(|&(role, p)| ui::RoleProb {
            slot: role as i32,
            label: format!("{:.1}", p * 100.0).trim_end_matches(".0").into(),
        })
        .collect();
    if labels.is_empty() {
        labels.push(ui::RoleProb {
            slot: slot as i32,
            label: "—".into(),
        });
    }
    labels
}
fn percent(rate: f64) -> SharedString {
    format!("{:.2}%", 100. * rate).into()
}
fn format_games(games: f64) -> String {
    let digits = format!("{:.0}", games.max(0.0));
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}
fn draft_rate(rate: f64) -> SharedString {
    format!("{:.2}", 100. * rate).into()
}
fn normalize(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_ascii_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(c))
        .map(|c| c.to_ascii_lowercase())
        .collect()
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
fn report_risk(scoring: draft::Scoring) -> SharedString {
    let level = ["Very low", "Low", "Medium", "High", "Very high"][scoring.risk.min(4)];
    format!("{level} risk").into()
}
fn reading(
    row: &draft::Contribution,
    title: &str,
    reverse: bool,
    scoring: draft::Scoring,
) -> ui::Reading {
    let orient = |rate: f64| if reverse { 1.0 - rate } else { rate };
    let adjusted = orient(row.rate);
    let observed = row.observed().map(orient);
    let kind = match row.factor {
        draft::Factor::Champion(_) => "Base",
        draft::Factor::Matchup(..) => "Matchup",
        draft::Factor::Duo(..) => "Duo",
    };
    let explanation = if observed.is_none() {
        "No games for this sample. A missing rate is not a 50% result."
    } else if matches!(row.factor, draft::Factor::Champion(_)) {
        "Observed uses this patch’s games in this role. The model adds prior games at the 30-day rate (50% if missing). Lower risk gives that baseline more weight."
    } else {
        "Both rates remove individual strength. Only adjusted adds prior games at expected strength, pulling small samples toward 50%."
    };
    ui::Reading {
        title: title.into(),
        kind: kind.into(),
        adjusted: observed.map_or_else(|| "—".into(), |_| percent(adjusted)),
        adjusted_wr: adjusted as f32,
        observed: observed.map_or_else(|| "—".into(), percent),
        observed_wr: observed.unwrap_or_default() as f32,
        has_observed: observed.is_some(),
        risk_label: report_risk(scoring),
        explanation: explanation.into(),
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
        rate: percent(rate),
        winrate: rate as f32,
        available: true,
        jump_target: -1,
        ..Default::default()
    }
}
impl Board {
    fn local_pick_info(&self) -> Option<(Option<i64>, bool, Option<&str>)> {
        if self.prefs.disable_league_client_integration {
            return None;
        }
        let Some(Event::Draft { allies, live, .. }) = &self.event else {
            return None;
        };
        let slot = live.local_slot()?;
        if allies[slot].is_some() {
            return None;
        }
        Some((
            live.local_pick_action,
            live.local_picking,
            live.local_hover.as_deref(),
        ))
    }

    fn effective_local_hover(&self) -> Option<&str> {
        let (_, _, lcu_hover) = self.local_pick_info()?;
        self.local_hover.pending_hover.as_deref().or(lcu_hover)
    }

    fn local_hover_display_slot(&self) -> Option<usize> {
        let Some(Event::Draft { allies, live, .. }) = &self.event else {
            return None;
        };
        let position = live.ally_position(live.local)?;
        let source = live.slots[0][position];
        if allies[source].is_some() {
            return None;
        }
        self.effective_local_hover()?;
        Some(self.live_order[0].0[position])
    }

    fn local_assigned_role(&self) -> Option<usize> {
        let Some(Event::Draft { assigned, live, .. }) = &self.event else {
            return None;
        };
        assigned[0][live.local_slot()?]
    }

    fn hover_live(&mut self, w: &DraftWindow, key: &str, slot: i32) {
        if !w.get_live() || w.get_opponent() {
            return;
        }
        let Some((Some(action_id), _, _)) = self.local_pick_info() else {
            return;
        };
        let Ok(champion_id) = key.parse::<i64>() else {
            return;
        };
        if champion_id <= 0 {
            return;
        }
        if let Some(Event::Draft {
            allies,
            enemies,
            bans,
            ..
        }) = &self.event
        {
            if bans.iter().any(|b| b == key)
                || allies
                    .iter()
                    .chain(enemies)
                    .flatten()
                    .any(|locked| locked == key)
            {
                return;
            }
        }
        if self
            .pickable
            .as_ref()
            .is_some_and(|ids| !ids.contains(key))
        {
            return;
        }
        self.local_hover.clicked_key = Some(key.to_string());
        self.local_hover.pending_hover = Some(key.to_string());
        self.local_hover.preferred_role = (0..5).contains(&slot).then_some(slot as usize);
        self.local_hover.synced_hover = None;
        self.local_hover.locking = false;
        self.local_hover.action_error = None;
        if let Some(tx) = &self.lcu_commands {
            let _ = tx.send(league::Command::Hover {
                action_id,
                champion_id,
            });
        }
        w.invoke_suppress_hints();
        self.render(w);
    }

    fn lock_in(&mut self, w: &DraftWindow) {
        if !w.get_live() || self.local_hover.locking || self.local_hover.clicked_key.is_none() {
            return;
        }
        let Some((Some(action_id), true, _)) = self.local_pick_info() else {
            return;
        };
        let Some(key) = self.effective_local_hover() else {
            return;
        };
        let Ok(champion_id) = key.parse::<i64>() else {
            return;
        };
        if champion_id <= 0 {
            return;
        }
        self.local_hover.locking = true;
        self.local_hover.action_error = None;
        if let Some(tx) = &self.lcu_commands {
            let _ = tx.send(league::Command::LockIn {
                action_id,
                champion_id,
            });
        }
        self.render(w);
    }

    fn toggle_hint(&mut self, w: &DraftWindow, side: usize, position: usize, role: usize) {
        if w.get_live()
            || position >= 5
            || role >= 5
            || self.manual[side][self.order[side].0[position]].is_some()
        {
            return;
        }
        let hint = &mut self.manual_hints[side][position];
        *hint = (*hint != Some(role)).then_some(role);
        self.sidebars(w);
    }

    fn clear_role_hint(&mut self, side: usize, role: usize) {
        for hint in &mut self.manual_hints[side] {
            if *hint == Some(role) {
                *hint = None;
            }
        }
    }

    fn move_slot(&mut self, w: &DraftWindow, side: usize, source: usize, target: usize) {
        if source >= 5 || target >= 5 {
            return;
        }
        if let Some(Event::Draft {
            allies, enemies, ..
        }) = &self.event
        {
            let locks = if side == 0 { allies } else { enemies };
            let Some(key) = self.teams[side][source].clone() else {
                return;
            };
            if source == target || !locks.contains(&Some(key.clone())) {
                return;
            }
            // Key pins by champion rather than LCU cell so a fresh prediction can't undo a correction.
            let displaced = &self.teams[side][target];
            self.overrides[side][source] = displaced
                .clone()
                .filter(|k| locks.iter().flatten().any(|v| v == k));
            self.overrides[side][target] = Some(key);
        } else {
            let Some(key) = &self.manual[side][source] else {
                return;
            };
            if source == target {
                if !self.unlocked.remove(key) {
                    self.unlocked.insert(key.clone());
                } else {
                    self.clear_role_hint(side, target);
                }
            } else {
                self.unlocked.remove(key);
                if let Some(displaced) = &self.manual[side][target] {
                    self.unlocked.insert(displaced.clone());
                }
                self.clear_role_hint(side, target);
                self.swap_roles(side, source, target);
            }
        }
        self.render(w);
    }
    fn swap_roles(&mut self, side: usize, source: usize, target: usize) {
        self.manual[side].swap(source, target);
        self.order[side].swap_roles(source, target);
    }
    fn predict_manual(&mut self, side: usize) {
        let team = &self.manual[side];
        let fixed = team
            .each_ref()
            .map(|key| key.as_ref().is_some_and(|k| !self.unlocked.contains(k)));
        self.role_probs[side].clear();
        if !team.iter().flatten().any(|k| self.unlocked.contains(k)) {
            return;
        }
        let Some(data) = &self.data else { return };
        let (predicted, probabilities) =
            data.current
                .predict_roles_in_order(team, fixed, self.order[side].0);
        self.role_probs[side] = probabilities;
        // Apply the permutation to scoring roles without moving any cards.
        for (target, key) in predicted.iter().enumerate() {
            if key.is_some() && self.manual[side][target] != *key {
                let source = self.manual[side].iter().position(|k| k == key).unwrap();
                self.swap_roles(side, source, target);
            }
        }
    }
    fn assign(&mut self, w: &DraftWindow, key: &str, slot: i32) {
        let i = w.get_manual_opponent() as usize;
        let position = w.get_manual_position() as usize;
        if w.get_live()
            || position >= 5
            || self.manual[i][self.order[i].0[position]].is_some()
            || !(0..5).contains(&slot)
            || self.manual[i][slot as usize].is_some()
            || self.manual.iter().flatten().flatten().any(|k| k == key)
        {
            return;
        }
        self.manual_hints[i][position] = None;
        self.clear_role_hint(i, slot as usize);
        let old_position = self.order[i].position(slot as usize);
        self.order[i].0.swap(position, old_position);
        self.manual[i][slot as usize] = Some(key.to_string());
        w.invoke_suppress_hints();
        w.set_filter(-1);
        w.set_pool_only(false);
        w.set_query(SharedString::new());
        let side = if self.order[i].first_empty(&self.manual[i]).is_some() {
            i
        } else {
            1 - i
        };
        if let Some(next) = self.order[side].first_empty(&self.manual[side]) {
            w.set_manual_opponent(side == 1);
            w.set_opponent(side == 1);
            w.set_manual_position(next as i32);
        } else {
            w.set_manual_position(-1);
            w.set_analysis(true);
            w.set_category(-1);
        }
        self.render(w);
        w.invoke_focus_draft();
    }
    fn remove(&mut self, w: &DraftWindow, enemy: bool, role: usize) {
        if w.get_live() {
            return;
        }
        let side = enemy as usize;
        let Some(key) = self.manual[side].get_mut(role).and_then(Option::take) else {
            return;
        };
        self.unlocked.remove(&key);
        clear_filters(w);
        w.set_opponent(enemy);
        w.set_manual_opponent(enemy);
        w.set_manual_position(-1);
        self.render(w);
    }
    fn reset(&mut self, w: &DraftWindow, team: Option<usize>) {
        if w.get_live() {
            return;
        }
        for side in 0..2 {
            if team.is_some_and(|i| i != side) {
                continue;
            }
            for key in self.manual[side].iter().flatten() {
                self.unlocked.remove(key);
            }
            self.manual[side] = Team::default();
            self.manual_hints[side] = [None; 5];
            self.order[side] = PickOrder::default();
        }
        clear_filters(w);
        w.set_manual_position(0);
        w.set_manual_opponent(team == Some(1));
        w.set_opponent(team == Some(1));
        self.render(w);
    }
    fn pick_build(&self, enemy: bool, role: usize, provider: &str) -> Option<String> {
        let key = self.displayed[enemy as usize][role].as_ref()?;
        let champ = self.data.as_ref()?.current.champions.get(key)?;
        build_url(&champ.id, ROLES[role], provider).ok()
    }
    fn scaling_curves(&self, w: &DraftWindow, data: &Data, ally: &Team, opponent: &Team) {
        let ours = self.prefs.scoring.scaling_buckets(&data.history, ally);
        let theirs = self.prefs.scoring.scaling_buckets(&data.history, opponent);
        let strongest = |buckets: &[draft::ScalingBucket; 5]| {
            let mut samples = buckets
                .iter()
                .enumerate()
                .filter_map(|(i, b)| Some((i, b.total?)))
                .collect::<Vec<_>>();
            samples.sort_by(|a, b| b.1.total_cmp(&a.1));
            match samples.as_slice() {
                [(_, first), (_, second), ..] if first == second => "tied peak",
                [(i, _), _, ..] => {
                    ["0–20 min", "20–25 min", "25–30 min", "30–35 min", "35+ min"][*i]
                }
                _ => "insufficient data",
            }
        };
        w.set_scale_takeaway(
            format!(
                "Strongest sampled windows: Ally {} · Opponent {}",
                strongest(&ours),
                strongest(&theirs)
            )
            .into(),
        );
        let peak = ours
            .iter()
            .chain(&theirs)
            .filter_map(|bucket| bucket.total)
            .map(|rate| (rate - 0.5).abs())
            .fold(0.0_f64, f64::max);
        let span = ((peak * 20.).ceil().max(1.) / 20.).min(0.5);
        let curve = |team: &Team, buckets: [draft::ScalingBucket; 5]| {
            let picks: Vec<_> = team
                .iter()
                .enumerate()
                .filter_map(|(role, key)| Some((role, self.pick(Some(key.as_deref()?), role))))
                .collect();
            model(
                buckets
                    .into_iter()
                    .map(|bucket| {
                        let rows = picks
                            .iter()
                            .map(|(role, pick)| {
                                let impact = bucket.ratings[*role].map(|rating| {
                                    metric("", draft::rating_to_winrate(rating), false)
                                });
                                ui::ScaleRole {
                                    pick: pick.clone(),
                                    effect: impact
                                        .as_ref()
                                        .map_or_else(|| "—".into(), |m| m.value.clone()),
                                    direction: impact.map_or(0, |m| m.direction),
                                }
                            })
                            .collect();
                        ui::ScalePoint {
                            roles: model(rows),
                            valid: bucket.total.is_some(),
                            label: bucket.total.map(percent).unwrap_or_else(|| "—".into()),
                            fraction: (0.5 - (bucket.total.unwrap_or(0.5) - 0.5) / (2. * span))
                                as f32,
                        }
                    })
                    .collect(),
            )
        };
        w.set_ally_curve(curve(ally, ours));
        w.set_enemy_curve(curve(opponent, theirs));
        w.set_scale_span((span * 100.).round() as i32);
    }
    fn analysis_overview(&self, w: &DraftWindow, data: &Data, team: &Team, enemy: &Team) {
        use slint::Model;
        use std::cmp::Ordering;

        struct Sort {
            column: i32,
            descending: bool,
        }
        impl Sort {
            fn compare<T: PartialOrd>(&self, a: T, b: T) -> Ordering {
                let order = a.partial_cmp(&b).unwrap_or(Ordering::Equal);
                if self.descending {
                    order.reverse()
                } else {
                    order
                }
            }

            fn name(&self, a: &Pick, b: &Pick) -> Ordering {
                self.compare(a.name.to_lowercase(), b.name.to_lowercase())
            }

            fn measured<T: PartialOrd>(&self, a: Option<T>, b: Option<T>) -> Ordering {
                match (a, b) {
                    (Some(a), Some(b)) => self.compare(a, b),
                    (a, b) => b.is_some().cmp(&a.is_some()),
                }
            }
        }
        let columns = w.get_overview_sort_col();
        let directions = w.get_overview_sort_desc();
        let sort = |index| Sort {
            column: columns.row_data(index).unwrap_or(-1),
            descending: directions.row_data(index).unwrap_or(false),
        };
        let winner = |rate: f64| {
            if rate > 0.5 {
                1
            } else if rate < 0.5 {
                -1
            } else {
                0
            }
        };
        let delta = |rate: f64| -> SharedString {
            if (rate - 0.5).abs() < 0.00005 {
                "0.00 pp".into()
            } else {
                format!("{:+.2} pp", (rate - 0.5) * 100.0).into()
            }
        };

        #[derive(Default, Clone, Copy)]
        struct Credit {
            base: f64,
            sampled_base: bool,
            matchup: Option<f64>,
            duo: Option<f64>,
        }
        impl Credit {
            fn total(self) -> f64 {
                self.base + self.matchup.unwrap_or_default() + self.duo.unwrap_or_default()
            }
        }
        let scoring = self.prefs.scoring;
        let mut pairs = Vec::new();
        let mut insights: Vec<_> = scoring
            .composition_insights(&data.current, &data.history, team, enemy)
            .into_iter()
            .map(|item| ui::Insight {
                title: item.title.into(),
                message: item.message.into(),
                direction: item.direction,
                ..Default::default()
            })
            .collect();
        let mut losing = Vec::new();
        let mut summaries = Vec::new();
        let head_to_head = w.get_head_to_head();
        let mut matchups = Vec::new();
        let mut matchup_games = 0.0;
        let mut matchup_rating = 0.0;
        for (side, (team, enemy)) in [(team, enemy), (enemy, team)].into_iter().enumerate() {
            let mut credit = [Credit::default(); 5];
            let mut champions = Vec::new();
            let mut duos = Vec::new();
            let mut champion_games = 0.0;
            let mut duo_games = 0.0;
            let summary =
                self.prefs
                    .scoring
                    .analyze(&data.current, &data.history, team, enemy, |row| {
                        let rating = draft::winrate_to_rating(row.rate);
                        if row.games > 0.0 {
                            match row.factor {
                                draft::Factor::Duo(3, 4) => {
                                    if let Some(direction) =
                                        draft::pair_direction(row.rate, if side == 0 { 1 } else { -1 })
                                    {
                                        let label = if side == 0 { "Ally" } else { "Enemy" };
                                        let strength =
                                            if row.rate >= 0.51 { "strong" } else { "weak" };
                                        pairs.push((
                                            (row.rate - 0.5).abs(),
                                            ui::Insight {
                                                title: format!("{label} bot duo").into(),
                                                message: format!(
                                                    "{label} bot lane has {strength} synergy ({:.1}%)",
                                                    row.rate * 100.0
                                                )
                                                .into(),
                                                direction,
                                                ..Default::default()
                                            },
                                        ));
                                    }
                                }
                                draft::Factor::Matchup(a, b)
                                    if side == 0 && a == b && matches!(a, 0 | 2) =>
                                {
                                    let label = if a == 0 { "Top matchup" } else { "Mid matchup" };
                                    if row.rate < 0.47 {
                                        losing.push(label);
                                    }
                                    if let Some(direction) = draft::pair_direction(row.rate, 1) {
                                        let first = self.pick(team[a].as_deref(), a);
                                        let second = self.pick(enemy[b].as_deref(), b);
                                        let rate = percent(row.rate);
                                        pairs.push((
                                            (row.rate - 0.5).abs(),
                                            ui::Insight {
                                                title: label.into(),
                                                message: format!(
                                                    "{} holds a {rate} winrate against {}",
                                                    first.name, second.name
                                                )
                                                .into(),
                                                direction,
                                                first,
                                                second,
                                                first_enemy: false,
                                                second_enemy: true,
                                                has_pair: true,
                                                relation: "vs".into(),
                                                headline: format!("holds a {rate} winrate against")
                                                    .into(),
                                            },
                                        ));
                                    }
                                }
                                _ => {}
                            }
                        }
                        match row.factor {
                            draft::Factor::Champion(role) => {
                                credit[role].base = rating;
                                credit[role].sampled_base = row.games > 0.0;
                                champion_games += row.games;
                                let pick = self.pick(team[role].as_deref(), role);
                                let entry = ui::ChampionRow {
                                    reading: reading(&row, &pick.name, false, self.prefs.scoring),
                                    role: role as i32,
                                    pick,
                                    rate: if row.games > 0.0 {
                                        percent(row.rate)
                                    } else {
                                        "—".into()
                                    },
                                    winrate: row.rate as f32,
                                };
                                champions.push((entry, row.rate));
                            }
                            draft::Factor::Duo(a, b) => {
                                if row.games > 0.0 {
                                    for role in [a, b] {
                                        *credit[role].duo.get_or_insert(0.0) += rating / 2.0;
                                    }
                                }
                                duo_games += row.games;
                                let first = self.pick(team[a].as_deref(), a);
                                let second = self.pick(team[b].as_deref(), b);
                                let label = format!("{} + {}", first.name, second.name);
                                let entry = ui::DuoRow {
                                    reading: reading(&row, &label, false, self.prefs.scoring),
                                    first,
                                    second,
                                    rate: if row.games > 0.0 {
                                        percent(row.rate)
                                    } else {
                                        "—".into()
                                    },
                                    winrate: row.rate as f32,
                                    has_sample: row.games > 0.0,
                                };
                                duos.push((entry, row.rate));
                            }
                            draft::Factor::Matchup(a, b) => {
                                // Head to Head filters evidence, never either team's contribution.
                                if row.games > 0.0 {
                                    *credit[a].matchup.get_or_insert(0.0) += rating;
                                }
                                if side != 0 || (head_to_head && a != b) {
                                    return;
                                }
                                matchup_games += row.games;
                                matchup_rating += rating;
                                let ally = self.pick(team[a].as_deref(), a);
                                let opponent = self.pick(enemy[b].as_deref(), b);
                                let forward = format!("{} vs {}", ally.name, opponent.name);
                                let reverse = format!("{} vs {}", opponent.name, ally.name);
                                let entry = ui::MatchupRow {
                                    ally_sample: reading(&row, &forward, false, self.prefs.scoring),
                                    enemy_sample: reading(&row, &reverse, true, self.prefs.scoring),
                                    ally,
                                    opponent,
                                    has_sample: row.games > 0.0,
                                    ally_rate: percent(row.rate),
                                    ally_wr: row.rate as f32,
                                    opponent_rate: percent(1.0 - row.rate),
                                    opponent_wr: (1.0 - row.rate) as f32,
                                    winner: winner(row.rate),
                                };
                                matchups.push((entry, row.rate));
                            }
                        }
                    });

            // Scoring visits roles and role pairs in order. Stable sorts preserve that
            // order for ties and reset, without comparing formatted text or Slint floats.
            let mut rows = Vec::new();
            for (role, slot) in team.iter().enumerate() {
                let Some(key) = slot else { continue };
                let c = credit[role];
                let base = draft::rating_to_winrate(c.base);
                let matchup = draft::rating_to_winrate(c.matchup.unwrap_or_default());
                let duo = draft::rating_to_winrate(c.duo.unwrap_or_default());
                let total = draft::rating_to_winrate(c.total());
                let sampled = c.sampled_base || c.matchup.is_some() || c.duo.is_some();
                rows.push(ui::ContributionRow {
                    role: role as i32,
                    pick: self.pick(Some(key), role),
                    base: if c.sampled_base {
                        percent(base)
                    } else {
                        "—".into()
                    },
                    base_wr: base as f32,
                    has_matchup: c.matchup.is_some(),
                    matchup: percent(matchup),
                    matchup_wr: matchup as f32,
                    has_duo: c.duo.is_some(),
                    duo: percent(duo),
                    duo_wr: duo as f32,
                    total: if sampled {
                        percent(total)
                    } else {
                        "—".into()
                    },
                    total_wr: total as f32,
                    delta: if sampled { delta(total) } else { "—".into() },
                    delta_value: (total - 0.5) as f32,
                });
            }
            let total = draft::rating_to_winrate(credit.iter().map(|c| c.total()).sum());
            let contribution_footer = ui::ContributionFooter {
                valid: champion_games > 0.0
                    || duo_games > 0.0
                    || credit.iter().any(|c| c.matchup.is_some()),
                label: "Total".into(),
                base: if champion_games > 0.0 {
                    percent(summary.champions)
                } else {
                    "—".into()
                },
                base_wr: summary.champions as f32,
                has_matchup: credit.iter().any(|c| c.matchup.is_some()),
                matchup: percent(summary.matchups),
                matchup_wr: summary.matchups as f32,
                has_duo: credit.iter().any(|c| c.duo.is_some()),
                duo: percent(summary.duos),
                duo_wr: summary.duos as f32,
                total: percent(total),
                total_wr: total as f32,
                delta: delta(total),
                delta_value: (total - 0.5) as f32,
            };
            let order = sort(side);
            rows.sort_by(|a, b| {
                let x = credit[a.role as usize];
                let y = credit[b.role as usize];
                match order.column {
                    0 => order.compare(a.role, b.role),
                    1 => order.name(&a.pick, &b.pick),
                    2 => order.measured(
                        x.sampled_base.then_some(x.base),
                        y.sampled_base.then_some(y.base),
                    ),
                    3 => order.measured(x.matchup, y.matchup),
                    4 => order.measured(x.duo, y.duo),
                    5 | 6 => order.compare(x.total(), y.total()),
                    _ => Ordering::Equal,
                }
            });

            let order = sort(2 + side);
            champions.sort_by(|(a, ar), (b, br)| match order.column {
                0 => order.compare(a.role, b.role),
                1 => order.name(&a.pick, &b.pick),
                3 => order.measured(
                    a.reading.has_observed.then_some(*ar),
                    b.reading.has_observed.then_some(*br),
                ),
                _ => Ordering::Equal,
            });
            let champion_footer = ui::ChampionFooter {
                valid: champion_games > 0.0,
                label: "Total".into(),
                rate: percent(summary.champions),
                winrate: summary.champions as f32,
            };
            let champions = model(champions.into_iter().map(|entry| entry.0).collect());

            let order = sort(5 + side);
            duos.sort_by(|(a, ar), (b, br)| match order.column {
                0 => order.compare(a.first.slot, b.first.slot),
                1 => order.name(&a.first, &b.first),
                2 => order.compare(a.second.slot, b.second.slot),
                3 => order.name(&a.second, &b.second),
                5 => order.measured(a.has_sample.then_some(*ar), b.has_sample.then_some(*br)),
                _ => Ordering::Equal,
            });
            let duo_footer = ui::DuoFooter {
                valid: duo_games > 0.0,
                label: "Total".into(),
                rate: percent(summary.duos),
                winrate: summary.duos as f32,
            };
            summaries.push((
                summary,
                [
                    champion_games > 0.0,
                    contribution_footer.has_matchup,
                    duo_games > 0.0,
                ],
            ));
            let duos = model(duos.into_iter().map(|entry| entry.0).collect());
            if side == 0 {
                w.set_ally_contributions(model(rows));
                w.set_ally_contrib_footer(contribution_footer);
                w.set_ally_champions(champions);
                w.set_ally_champ_footer(champion_footer);
                w.set_ally_duos(duos);
                w.set_ally_duo_footer(duo_footer);
            } else {
                w.set_enemy_contributions(model(rows));
                w.set_enemy_contrib_footer(contribution_footer);
                w.set_enemy_champions(champions);
                w.set_enemy_champ_footer(champion_footer);
                w.set_enemy_duos(duos);
                w.set_enemy_duo_footer(duo_footer);
            }
        }

        let order = sort(4);
        matchups.sort_by(|(a, ar), (b, br)| match order.column {
            0 => order.compare(a.ally.slot, b.ally.slot),
            1 => order.name(&a.ally, &b.ally),
            3 => order.measured(a.has_sample.then_some(*ar), b.has_sample.then_some(*br)),
            4 => order.measured(
                a.has_sample.then_some(a.winner),
                b.has_sample.then_some(b.winner),
            ),
            5 => order.compare(a.opponent.slot, b.opponent.slot),
            6 => order.name(&a.opponent, &b.opponent),
            7 => order.measured(a.has_sample.then_some(-*ar), b.has_sample.then_some(-*br)),
            _ => Ordering::Equal,
        });
        let rate = draft::rating_to_winrate(matchup_rating);
        w.set_matchup_footer(ui::MatchupFooter {
            valid: matchup_games > 0.0,
            label: "Total".into(),
            ally_rate: percent(rate),
            ally_wr: rate as f32,
            opponent_rate: percent(1.0 - rate),
            opponent_wr: (1.0 - rate) as f32,
            winner: winner(rate),
        });
        w.set_matchups(model(matchups.into_iter().map(|entry| entry.0).collect()));

        let available = summaries.iter().any(|(_, samples)| samples.contains(&true));
        let cards = |(summary, samples): &(draft::Summary, [bool; 3])| {
            model(
                [
                    (
                        "Champions",
                        "Base strength",
                        summary.champions,
                        1,
                        samples[0],
                    ),
                    ("Matchups", "Vs opponents", summary.matchups, 2, samples[1]),
                    ("Duos", "Pair synergy", summary.duos, 3, samples[2]),
                    ("Winrate", "Team estimate", summary.overall, 0, available),
                ]
                .into_iter()
                .map(|(title, definition, rate, target, sampled)| {
                    let off = target == 1 && scoring.ignore_champion_winrates;
                    let mut m = metric(title, rate, true);
                    m.definition = definition.into();
                    m.available = sampled && !off;
                    if m.available {
                        m.jump_target = target;
                    } else {
                        m.rate = if off { "Off" } else { "—" }.into();
                        m.value = m.rate.clone();
                    }
                    m
                })
                .collect(),
            )
        };
        w.set_ally_summary(cards(&summaries[0]));
        let ally = &summaries[0].0;
        let enemy_summary = &summaries[1].0;
        let overall = ally.overall;
        let (state, title, reason) = if !available {
            (
                0,
                "No estimate yet",
                "Add picks with available samples".to_string(),
            )
        } else if overall <= 0.42 {
            (
                2,
                "Critical draft",
                format!(
                    "Estimated ally winrate {} is at or below 42%",
                    percent(overall)
                ),
            )
        } else if losing.len() == 2 {
            (
                2,
                "Critical draft",
                "Top and mid are both below 47% adjusted".into(),
            )
        } else if let Some(lane) = losing.first() {
            (
                1,
                "Solo lane risk",
                format!(
                    "{lane} below 47% adjusted · Ally estimate {}",
                    percent(overall)
                ),
            )
        } else if (overall - 0.5).abs() < 0.00005 {
            (0, "Even draft", "Neither side has a measurable edge".into())
        } else {
            let rating = draft::winrate_to_rating;
            let factors = [
                (
                    "base strength",
                    rating(ally.champions) - rating(enemy_summary.champions),
                ),
                ("matchups", rating(ally.matchups)),
                (
                    "duo synergy",
                    rating(ally.duos) - rating(enemy_summary.duos),
                ),
            ];
            let (factor, _) = factors
                .into_iter()
                .max_by(|a, b| {
                    if overall > 0.5 {
                        a.1.total_cmp(&b.1)
                    } else {
                        b.1.total_cmp(&a.1)
                    }
                })
                .unwrap();
            let (state, title) = if overall > 0.5 {
                (3, "Ally advantage")
            } else {
                (1, "Opponent advantage")
            };
            (
                state,
                title,
                format!(
                    "Ally estimate {} · Biggest factor: {factor}",
                    percent(overall)
                ),
            )
        };
        w.set_dodge_state(state);
        w.set_dodge_title(title.into());
        w.set_dodge_message(reason.into());
        pairs.sort_by(|a, b| b.0.total_cmp(&a.0));
        insights.splice(..0, pairs.into_iter().map(|(_, item)| item));
        insights.sort_by_key(|item| -item.direction);
        let (good, bad) = insights.into_iter().partition(|item| item.direction >= 0);
        w.set_insights_good(model(good));
        w.set_insights_bad(model(bad));
        self.scaling_curves(w, data, team, enemy);
    }
    fn analysis(&self, w: &DraftWindow, data: &Data, team: &Team, enemy: &Team) {
        if w.get_category() != 4 {
            w.set_category(-1);
            self.analysis_overview(w, data, &self.teams[0], &self.teams[1]);
            return;
        }
        self.scaling_curves(w, data, &self.teams[0], &self.teams[1]);
        let summary = self
            .prefs
            .scoring
            .analyze(&data.current, &data.history, team, enemy, |_| {});
        let strength = "Champions";
        w.set_metrics(model(vec![
            if self.prefs.scoring.ignore_champion_winrates {
                Metric {
                    title: strength.into(),
                    value: "Off".into(),
                    ..Default::default()
                }
            } else {
                metric(strength, summary.champions, false)
            },
            metric("Matchups", summary.matchups, false),
            metric("Duos", summary.duos, false),
            metric("Winrate", summary.overall, true),
        ]));
    }
    fn report(
        &self,
        opponent: bool,
        pick: &Pick,
        preview_enemy: bool,
        preview: &Pick,
    ) -> ui::Report {
        let Some(data) = &self.data else {
            return Default::default();
        };
        // A linked champion sees the same hypothetical draft, even across teams.
        let mut teams = self.teams.clone();
        if !preview.key.is_empty() {
            if !data.current.champions.contains_key(preview.key.as_str())
                || teams
                    .iter()
                    .flatten()
                    .flatten()
                    .any(|key| key == preview.key.as_str())
            {
                return Default::default();
            }
            let Some(slot) = teams[preview_enemy as usize].get_mut(preview.slot as usize) else {
                return Default::default();
            };
            if slot.is_some() {
                return Default::default();
            }
            *slot = Some(preview.key.to_string());
        }
        let side = opponent as usize;
        let (team, enemy) = (&teams[side], &teams[1 - side]);
        let role = pick.slot as usize;
        if team.get(role).and_then(Option::as_deref) != Some(pick.key.as_str()) {
            return Default::default();
        }
        let Some(champion) = data.current.champions.get(pick.key.as_str()) else {
            return Default::default();
        };
        let scoring = self.prefs.scoring;
        let Some(summary) =
            scoring.champion_summary(&data.current, &data.history, team, enemy, role)
        else {
            return Default::default();
        };
        let mut lines = vec![];
        let mut base = ui::Reading::default();
        scoring.analyze(&data.current, &data.history, team, enemy, |row| {
            use draft::Factor::*;
            let (other, relation) = match row.factor {
                Champion(a) if a == role => {
                    base = reading(&row, &pick.name, false, scoring);
                    return;
                }
                Matchup(a, b) if a == role => (self.pick(enemy[b].as_deref(), b), "vs"),
                Duo(a, b) if a == role || b == role => {
                    let partner = if a == role { b } else { a };
                    (self.pick(team[partner].as_deref(), partner), "+")
                }
                _ => return,
            };
            let label = format!("{} {relation} {}", pick.name, other.name);
            let sample = reading(&row, &label, false, scoring);
            lines.push((
                row.rate,
                Detail {
                    first: pick.clone(),
                    second: other,
                    relation: relation.into(),
                    impact: metric("", row.rate, false),
                    reading: sample,
                },
            ));
        });
        lines
            .sort_by(|(ar, a), (br, b)| b.relation.cmp(&a.relation).then_with(|| br.total_cmp(ar)));
        let games = data.current.champion_games(&pick.key, role);
        let hint_list = self.hover_hint_list(games, summary.champions, &lines);
        let (insights_good, insights_bad): (Vec<_>, Vec<_>) =
            hint_list.iter().cloned().partition(|h| h.direction >= 0);
        let insights = model(hint_list);
        let sampled = |relation: &str| {
            lines
                .iter()
                .any(|(_, line)| line.relation == relation && line.reading.has_observed)
        };
        let matchup = sampled("vs");
        let duo = sampled("+");
        let mut metrics = vec![];
        let mut card = |title, rate, available: bool| {
            let mut m = metric(title, rate, true);
            if !available {
                m.available = false;
                m.rate = "—".into();
                m.value = "—".into();
            }
            metrics.push(m);
        };
        if !scoring.ignore_champion_winrates {
            card("Base strength", summary.champions, base.has_observed);
        }
        card("Matchups", summary.matchups, matchup);
        card("Duos", summary.duos, duo);
        card(
            "Combined",
            summary.overall,
            base.has_observed || matchup || duo,
        );
        // Choose the strongest effects on each side of neutral before rounding.
        let mut highlights = Vec::new();
        if lines.len() > 4 {
            let mut sampled: Vec<_> = lines
                .iter()
                .filter(|(_, line)| line.reading.has_observed)
                .collect();
            sampled.sort_by(|a, b| b.0.total_cmp(&a.0));
            for pair in sampled
                .iter()
                .filter(|p| p.0 > 0.5)
                .take(2)
                .chain(sampled.iter().rev().filter(|p| p.0 < 0.5).take(2))
            {
                highlights.push(pair.1.clone());
            }
        }
        ui::Report {
            insights,
            insights_good: model(insights_good),
            insights_bad: model(insights_bad),
            highlights: model(highlights),
            lines: model(lines.into_iter().map(|(_, line)| line).collect()),
            metrics: model(metrics),
            base,
            build: build_url(&champion.id, ROLES[role], &self.prefs.site)
                .unwrap_or_default()
                .into(),
        }
    }
    fn hints(&self, enemy: bool, row: &Row) -> ModelRc<ui::HoverHint> {
        self.report(enemy, &row.pick, enemy, &row.pick).insights
    }
    fn hover_hint_list(
        &self,
        games: f64,
        base: f64,
        lines: &[(f64, Detail)],
    ) -> Vec<ui::HoverHint> {
        let mut hints = vec![];
        let mut add = |title: &str, message: String, direction| {
            hints.push(ui::HoverHint {
                title: title.into(),
                message: message.into(),
                direction,
                ..Default::default()
            })
        };
        if games > 0.0 {
            if games >= 50_000.0 {
                add("Popular pick", format!("{} games", format_games(games)), 1);
            } else if games < 10_000.0 {
                add(
                    "Unpopular pick",
                    format!("{} games", format_games(games)),
                    -1,
                );
            }
            if !self.prefs.scoring.ignore_champion_winrates {
                if base >= 0.51 {
                    add("Strong overall", format!("{:.1}% winrate", base * 100.), 1);
                } else if base <= 0.49 {
                    add("Weak overall", format!("{:.1}% winrate", base * 100.), -1);
                }
            }
        }
        for (relation, strong, weak) in [
            ("+", "Strong with", "Weak with"),
            ("vs", "Strong against", "Weak against"),
        ] {
            for (label, sign) in [(strong, 1), (weak, -1)] {
                let mut pairs: Vec<_> = lines
                    .iter()
                    .filter(|(rate, line)| {
                        line.relation == relation
                            && line.reading.has_observed
                            && if sign == 1 {
                                *rate >= 0.51
                            } else {
                                *rate <= 0.49
                            }
                    })
                    .collect();
                if pairs.is_empty() {
                    continue;
                }
                pairs.sort_by(|a, b| {
                    if sign < 0 {
                        a.0.total_cmp(&b.0)
                    } else {
                        b.0.total_cmp(&a.0)
                    }
                });
                let pairs = pairs
                    .into_iter()
                    .take(3)
                    .map(|(rate, line)| ui::HoverPair {
                        name: line.second.name.clone(),
                        icon: line.second.icon.clone(),
                        pick: line.second.clone(),
                        effect: format!("{:+.1}%", (rate - 0.5) * 100.).into(),
                    })
                    .collect();
                hints.push(ui::HoverHint {
                    title: label.into(),
                    direction: sign,
                    relation: relation.into(),
                    pairs: model(pairs),
                    ..Default::default()
                });
            }
        }
        hints.sort_by_key(|h| -h.direction);
        hints
    }
    #[cfg(test)]
    fn hover_hints(
        &self,
        games: f64,
        base: f64,
        lines: &[(f64, Detail)],
    ) -> ModelRc<ui::HoverHint> {
        model(self.hover_hint_list(games, base, lines))
    }
    fn interaction(&self, pair: Option<draft::Interaction>, team: &Team) -> ui::PairMark {
        let Some(pair) = pair else {
            return ui::PairMark::default();
        };
        let other = self.pick(team[pair.role].as_deref(), pair.role);
        let pp = (pair.rate - 0.5) * 100.;
        ui::PairMark {
            name: other.name,
            icon: other.icon,
            effect: if pp.abs() < 0.005 {
                "0.00".into()
            } else {
                format!("{pp:+.2}").into()
            },
            exact: if pp.abs() < 0.005 {
                "0.00 pp".into()
            } else {
                format!("{pp:+.2} pp").into()
            },
            direction: if pair.rate >= 0.51 {
                1
            } else if pair.rate <= 0.49 {
                -1
            } else {
                0
            },
            value: pp as f32,
        }
    }
    fn pick(&self, key: Option<&str>, slot: usize) -> Pick {
        let champ = key.and_then(|k| self.data.as_ref()?.current.champions.get(k));
        Pick {
            key: key.unwrap_or_default().into(),
            pinned: false,
            hint_role: -1,
            name: champ.map_or(key.unwrap_or_default(), |c| &c.name).into(),
            role: ROLES[slot].into(),
            slot: slot as i32,
            art: Default::default(),
            hovering: false,
            local_hover: false,
            icon: champ
                .and_then(|c| self.icons.get(&c.id))
                .cloned()
                .unwrap_or_default(),
            roles: Default::default(),
        }
    }
    fn sidebars(&self, w: &DraftWindow) {
        let side = |i: usize| {
            model(
                self.displayed[i]
                    .iter()
                    .enumerate()
                    .map(|(slot, key)| {
                        let mut pick = self.pick(key.as_deref(), slot);
                        if let Some(Event::Draft { live, assigned, .. }) = &self.event {
                            let pos = self.live_order[i].position(slot);
                            let source = live.slots[i][pos];
                            pick.hint_role = assigned[i][source].map_or(-1, |role| role as i32);
                        } else if key.is_none() {
                            pick.hint_role = self.manual_hints[i][self.order[i].position(slot)]
                                .map_or(-1, |role| role as i32);
                        }
                        if let Some(k) = key {
                            if let Some(champ) =
                                self.data.as_ref().and_then(|d| d.current.champions.get(k))
                            {
                                pick.art = self
                                    .art
                                    .get(&champ.id)
                                    .and_then(|splash| splash.image.as_ref())
                                    .cloned()
                                    .unwrap_or_default();
                            }
                            let mut local_hover = false;
                            if let Some(Event::Draft { hovers, .. }) = &self.event {
                                local_hover =
                                    i == 0 && self.local_hover_display_slot() == Some(slot);
                                pick.pinned = !local_hover && self.overrides[i][slot] == *key;
                                pick.hovering = local_hover || hovers[i].contains(key);
                                pick.local_hover = local_hover;
                            } else {
                                pick.pinned = !self.unlocked.contains(k);
                            }
                            let label_slot = if local_hover && pick.hint_role >= 0 {
                                pick.hint_role as usize
                            } else {
                                slot
                            };
                            pick.roles = model(role_labels(
                                label_slot,
                                self.role_probs[i].get(k).map(Vec::as_slice),
                            ));
                        }
                        pick
                    })
                    .collect(),
            )
        };
        let order = |i: usize| {
            let roles = if w.get_live() {
                self.live_order[i].0
            } else {
                self.order[i].0
            };
            model(roles.map(|r| r as i32).to_vec())
        };
        w.set_ally_order(order(0));
        w.set_enemy_order(order(1));
        w.set_allies(side(0));
        w.set_enemies(side(1));
    }
    fn render(&mut self, w: &DraftWindow) {
        if !matches!(self.event, Some(Event::Draft { .. })) {
            self.predict_manual(0);
            self.predict_manual(1);
        }
        let disabled = self.prefs.disable_league_client_integration;
        let bans = match &self.event {
            Some(Event::Draft {
                allies,
                enemies,
                hovers,
                assigned,
                bans,
                live,
            }) => {
                self.teams = [allies.clone(), enemies.clone()];
                for i in 0..2 {
                    let mut team = self.teams[i].clone();
                    if w.get_analyze_hovers() {
                        for (slot, hover) in team.iter_mut().zip(&hovers[i]) {
                            if slot.is_none() {
                                *slot = hover.clone();
                            }
                        }
                    }
                    let mut order = PickOrder(live.slots[i]);
                    let mut mask = order.apply_assignments(&mut team, assigned[i]);
                    let locks = if i == 0 { allies } else { enemies };
                    for (target, pin) in self.overrides[i].iter_mut().enumerate() {
                        if pin.is_none() {
                            continue;
                        }
                        if !locks.contains(pin) {
                            *pin = None;
                            continue;
                        }
                        if let Some(source) = team.iter().position(|k| k == pin) {
                            team.swap(source, target);
                            order.swap_roles(source, target);
                            mask.swap(source, target);
                            mask[target] = true;
                        }
                    }
                    if let Some(data) = &self.data {
                        let (predicted, probabilities) =
                            data.current.predict_roles_in_order(&team, mask, order.0);
                        team = predicted;
                        self.role_probs[i] = probabilities;
                    }
                    self.teams[i] = team.clone();
                    self.live_order[i] = PickOrder::live(live.slots[i], locks, &hovers[i], &team);
                    // Disabled intents follow their owner without entering the scoring team.
                    if !w.get_analyze_hovers() {
                        for (position, source) in live.slots[i].iter().enumerate() {
                            if let Some(key) = &hovers[i][*source] {
                                team[self.live_order[i].0[position]] = Some(key.clone());
                            }
                        }
                    }
                    // Local hover displays on the player's card without ever affecting scoring.
                    if i == 0 {
                        if let (Some(key), Some(position)) =
                            (self.effective_local_hover(), live.ally_position(live.local))
                        {
                            let display_slot = self.live_order[0].0[position];
                            if team[display_slot].is_none() {
                                team[display_slot] = Some(key.to_string());
                            }
                        }
                    }
                    self.displayed[i] = team;
                }
                w.set_connection("Champ select".into());
                bans.as_slice()
            }
            other => {
                self.live_order = Default::default();
                w.set_live_position(-1);
                let side = w.get_manual_opponent() as usize;
                let order = &self.order[side];
                let team = &self.manual[side];
                if order
                    .0
                    .get(w.get_manual_position() as usize)
                    .is_none_or(|&r| team[r].is_some())
                {
                    w.set_manual_position(order.first_empty(team).map_or(-1, |p| p as i32));
                }
                self.teams = self.manual.clone();
                self.displayed = self.teams.clone();
                w.set_connection(
                    match other {
                        Some(Event::InGame) => "In game · Sync paused",
                        Some(Event::Lobby) => "League connected",
                        _ => "Not connected",
                    }
                    .into(),
                );
                &[]
            }
        };
        if disabled {
            w.set_connection("Disabled".into());
        }
        w.set_update_blocked(matches!(
            self.event,
            None | Some(Event::Draft { .. } | Event::InGame)
        ));
        w.set_live(!disabled && matches!(self.event, Some(Event::Draft { .. })));
        let local_info = self.local_pick_info();
        let can_hover = w.get_live() && local_info.is_some_and(|(action, _, _)| action.is_some());
        let hovered_key = self.effective_local_hover().map(str::to_string);
        let lock_in_visible =
            can_hover && self.local_hover.clicked_key.is_some() && hovered_key.is_some();
        let lock_in_enabled = lock_in_visible
            && !self.local_hover.locking
            && local_info.is_some_and(|(_, picking, _)| picking);
        w.set_can_hover(can_hover);
        w.set_lock_in_visible(lock_in_visible);
        w.set_lock_in_enabled(lock_in_enabled);
        w.set_lock_in_busy(self.local_hover.locking);
        if !w.get_live() {
            self.grid_favorites.clear();
            w.set_offer_import(false);
            w.set_imported_count(0);
            w.set_import_count(0);
        }
        let role = w.get_filter() as usize;
        if !w.get_analysis() && role < 5 && self.teams[w.get_opponent() as usize][role].is_some() {
            w.set_filter(-1);
        }
        w.set_connected(
            !disabled && matches!(self.event, Some(Event::Lobby | Event::Draft { .. })),
        );
        if let (Some(data), Some(tx)) = (&self.data, &self.requests) {
            let mut visible = Vec::with_capacity(10);
            for (side, team) in self.displayed.iter().enumerate() {
                for (slot, key) in team.iter().enumerate() {
                    let Some(key) = key else { continue };
                    if let Some(champ) = data.current.champions.get(key) {
                        let local_hover =
                            side == 0 && self.local_hover_display_slot() == Some(slot);
                        let hovering = local_hover
                            || matches!(&self.event, Some(Event::Draft { hovers, .. })
                                if hovers[side].iter().flatten().any(|hover| hover == key));
                        visible.push((&champ.id, hovering));
                    }
                }
            }
            self.art
                .retain(|id, splash| visible.contains(&(id, splash.hovering)));
            for (id, hovering) in visible {
                if !self.art.contains_key(id) {
                    let _ = tx.send((id.clone(), hovering));
                    self.art.insert(
                        id.clone(),
                        Splash {
                            hovering,
                            image: None,
                        },
                    );
                }
            }
        }
        self.sidebars(w);
        let Some(data) = &self.data else { return };
        w.set_ready(true);

        let i = w.get_opponent() as usize;
        let (team, enemy) = (&self.teams[i], &self.teams[1 - i]);
        let team_full = team.iter().all(Option::is_some);
        w.set_team_full(team_full);
        w.set_draft_full(team_full && enemy.iter().all(Option::is_some));
        let scoring = self.prefs.scoring;
        if self
            .scores
            .as_ref()
            .is_none_or(|s| s.team != *team || s.enemy != *enemy || s.scoring != scoring)
        {
            self.scores = Some(CachedScores {
                team: team.clone(),
                enemy: enemy.clone(),
                scoring,
                baseline: scoring.winrate(&data.current, &data.history, team, enemy),
                suggestions: Default::default(),
            });
        }
        let scores = self.scores.as_ref().unwrap();
        let baseline = scores.baseline;
        let ally = if i == 0 { baseline } else { 1. - baseline };
        w.set_ally_winrate(ally as f32);
        w.set_enemy_winrate((1. - ally) as f32);
        w.set_ally_rate(draft_rate(ally));
        w.set_enemy_rate(draft_rate(1. - ally));
        w.set_ally_mix(mix(data, &self.teams[0]));
        w.set_enemy_mix(mix(data, &self.teams[1]));
        if w.get_settings_open() {
            return;
        }
        if w.get_analysis() {
            self.analysis(w, data, team, enemy);
            return;
        }
        let query = normalize(&w.get_query());
        let role = w.get_filter();
        let favorites_only = i == 0 && w.get_pool_only();
        let suggestions = scores
            .suggestions
            .get_or_init(|| scoring.suggestions(&data.current, &data.history, team, enemy));
        let pickable = self.pickable.as_ref().filter(|_| i == 0 && w.get_live());
        let mut rows: Vec<Row> = suggestions
            .iter()
            .filter(|s| {
                (role < 0 || role == s.role as i32)
                    && (!favorites_only || self.prefs.pool[s.role].contains(&s.key))
                    && (query.is_empty() || self.search_names[&s.key].contains(&query))
            })
            .filter_map(|s| {
                let banned = bans.contains(&s.key);
                if banned && self.prefs.ban_placement == settings::Unavailable::Hidden {
                    return None;
                }
                let unavailable = pickable.is_some_and(|ids| !ids.contains(&s.key));
                if unavailable && self.prefs.unavailable == settings::Unavailable::Hidden {
                    return None;
                }
                Some(Row {
                    unavailable,
                    banned,
                    duo: self.interaction(s.duo, team),
                    matchup: self.interaction(s.matchup, enemy),
                    favorite: self.prefs.pool[s.role].contains(&s.key),
                    pick: self.pick(Some(&s.key), s.role),
                    key: s.key.as_str().into(),
                    slot: s.role as i32,
                    tier: s.tier.into(),
                    delta: format!("{:+.2}%", 100. * (s.winrate - baseline)).into(),
                    delta_value: (s.winrate - baseline) as f32,
                    positive: s.winrate >= baseline,
                    rate: draft_rate(s.winrate),
                    winrate: s.winrate as f32,
                    champions: draft_rate(s.champions),
                    champions_wr: s.champions as f32,
                    matchups: draft_rate(s.matchups),
                    matchups_wr: s.matchups as f32,
                    duos: draft_rate(s.duos),
                    duos_wr: s.duos as f32,
                })
            })
            .collect();
        // Stable column sorts retain the default placement and rank for ties.
        let playable_first =
            pickable.is_some() && self.prefs.unavailable == settings::Unavailable::Bottom;
        let banned_last = self.prefs.ban_placement == settings::Unavailable::Bottom;
        let favorites_first = i == 0 && self.prefs.favorites_first;
        if playable_first || banned_last || favorites_first {
            rows.sort_by_key(|row| {
                (
                    playable_first && row.unavailable,
                    banned_last && row.banned,
                    favorites_first && !row.favorite,
                )
            });
        }
        let sort_column = w.get_sort_column();
        let sort_descending = w.get_sort_descending();
        if sort_column >= 0 {
            let advanced = w.get_show_advanced_winrates();
            rows.sort_by(|a, b| {
                let order = match sort_column {
                    1 => a.slot.cmp(&b.slot),
                    2 => a
                        .pick
                        .name
                        .as_str()
                        .to_lowercase()
                        .cmp(&b.pick.name.as_str().to_lowercase()),
                    3 => a.champions_wr.total_cmp(&b.champions_wr),
                    4 => {
                        if advanced {
                            a.matchups_wr.total_cmp(&b.matchups_wr)
                        } else {
                            a.matchup.value.total_cmp(&b.matchup.value)
                        }
                    }
                    5 => {
                        if advanced {
                            a.duos_wr.total_cmp(&b.duos_wr)
                        } else {
                            a.duo.value.total_cmp(&b.duo.value)
                        }
                    }
                    7 => a.delta_value.total_cmp(&b.delta_value),
                    8 => a.winrate.total_cmp(&b.winrate),
                    _ => std::cmp::Ordering::Equal,
                };
                if sort_descending {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        let hovered_row = if w.get_live() && i == 0 {
            hovered_key.as_deref().and_then(|key| {
                let preferred = self
                    .local_hover
                    .preferred_role
                    .or_else(|| self.local_assigned_role());
                preferred
                    .and_then(|role| {
                        rows.iter()
                            .position(|r| r.key == key && r.slot == role as i32)
                    })
                    .or_else(|| rows.iter().position(|r| r.key == key))
            })
        } else {
            None
        };
        let hover_target = hovered_row.and_then(|_| {
            hovered_key
                .as_ref()
                .map(|key| (key.clone(), self.local_hover.preferred_role))
        });
        let should_scroll = hover_target.is_some() && self.local_hover.synced_hover != hover_target;
        self.local_hover.synced_hover = hover_target;
        w.set_hint_index(-1);
        w.set_hover_note(SharedString::new());
        // A live update or filter change can put a different champion at the same index.
        w.set_rows(model(rows));
        w.set_selected_row(hovered_row.map_or(-1, |idx| idx as i32));
        if should_scroll {
            w.set_center_scroll_request(w.get_center_scroll_request().wrapping_add(1));
        }
        w.set_notice(
            if w.get_live() {
                if let Some(err) = &self.local_hover.action_error {
                    format!("Live · {} bans · {err}", bans.len())
                } else {
                    let status = match (i, pickable, self.prefs.unavailable) {
                        (1, _, _) => "Opponent picks",
                        (_, None, _) => "Pickable list unavailable · Showing all eligible picks",
                        (_, Some(_), settings::Unavailable::Hidden) => "Playable only",
                        (_, Some(_), _) => "Dimmed champions are not pickable",
                    };
                    let mode = if can_hover && i == 0 {
                        "Click to hover · Right-click to preview"
                    } else {
                        "Read only"
                    };
                    format!("Live · {} bans · {status} · {mode}", bans.len())
                }
            } else {
                String::new()
            }
            .into(),
        );
    }
    fn refresh_import_count(&self, w: &DraftWindow) {
        let count = self
            .grid_favorites
            .iter()
            .filter(|(key, role)| !self.prefs.pool[*role].contains(key))
            .count();
        w.set_import_count(count as i32);
        if count == 0 {
            w.set_offer_import(false);
        }
    }
    fn offer_import(&mut self, w: &DraftWindow, now: i64) -> bool {
        if !w.get_live() || w.get_import_count() == 0 || !self.prefs.favorites_offer_due(now) {
            return false;
        }
        self.prefs.last_favorites_offer_utc = Some(now);
        w.set_offer_import(true);
        true
    }
    fn import_favorites(&mut self, w: &DraftWindow) {
        if !w.get_live() || self.prefs.disable_league_client_integration {
            return;
        }
        let mut added = 0;
        for (key, role) in self.grid_favorites.drain(..) {
            if self.prefs.pool[role].insert(key) {
                added += 1;
            }
        }
        w.set_imported_count(added);
        self.refresh_import_count(w);
    }
    fn sync_live_selection(&self, w: &DraftWindow, event: &Event) {
        let Event::Draft {
            live,
            allies,
            assigned,
            bans,
            ..
        } = event
        else {
            return;
        };
        let previous = match &self.event {
            Some(Event::Draft { live, allies, .. }) => Some((live, allies)),
            _ => None,
        };
        let local_lock = previous.is_some_and(|(old, locks)| {
            old.local == live.local
                && old.local_slot().is_some_and(|r| locks[r].is_none())
                && live.local_slot().is_some_and(|r| allies[r].is_some())
        });
        if local_lock {
            w.set_query(SharedString::new());
            w.set_pool_only(false);
            w.set_filter(-1);
        }
        let actor_changed = previous.is_none_or(|(old, _)| old.next != live.next);
        if actor_changed || local_lock {
            w.set_live_opponent(false);
            w.set_live_position(-1);
            if let Some(position) = live.ally_position(live.next) {
                let role = live.slots[0][position];
                w.set_opponent(false);
                w.set_live_position(position as i32);
                w.set_filter(assigned[0][role].map_or(-1, |r| r as i32));
            }
        } else if let Some((old, _)) = previous {
            // A session reorder must not move selection to a different player.
            let side = w.get_live_opponent() as usize;
            if let Some(Some(cell)) = old.cells[side].get(w.get_live_position() as usize) {
                w.set_live_position(
                    live.cells[side]
                        .iter()
                        .position(|c| *c == Some(*cell))
                        .map_or(-1, |p| p as i32),
                );
            }
        }
        if w.get_report_open()
            && bans.iter().any(|k| {
                k == w.get_trial_pick().key.as_str() || k == w.get_report_pick().key.as_str()
            })
        {
            w.invoke_close_reports();
        }
    }

    fn refresh_live_report(&self, w: &DraftWindow) {
        if !w.get_report_open() {
            if w.get_reading_open() {
                w.invoke_close_reports();
            }
            return;
        }
        // Samples are snapshots; a role swap can change both the pair and its baseline.
        w.invoke_close_reading();
        let enemy = w.get_report_enemy();
        let trial = w.get_trial_pick();
        let key = w.get_report_pick().key;
        let pick = if !trial.key.is_empty() && trial.key == key {
            trial.clone()
        } else if let Some(role) = self.teams[enemy as usize]
            .iter()
            .position(|p| p.as_deref() == Some(key.as_str()))
        {
            self.pick(Some(&key), role)
        } else {
            w.invoke_close_reports();
            return;
        };
        let report = self.report(enemy, &pick, w.get_trial_enemy(), &trial);
        if slint::Model::row_count(&report.metrics) == 0 {
            w.invoke_close_reports();
        } else {
            w.invoke_refresh_report(enemy, pick, report);
        }
    }

    fn track_match(&mut self, w: &DraftWindow, next: &Event) {
        if self.prefs.disable_league_client_integration {
            self.last_select = None;
            return;
        }
        if matches!(next, Event::Draft { .. }) {
            self.last_select = None;
        } else if let Some(Event::Draft {
            allies, enemies, ..
        }) = &self.event
        {
            // Preserve predicted/overridden roles and session order, but not scored hovers.
            let mut locks = self.teams.clone();
            for (team, confirmed) in locks.iter_mut().zip([allies, enemies]) {
                for pick in team {
                    if !confirmed.contains(pick) {
                        *pick = None;
                    }
                }
            }
            self.last_select = locks
                .iter()
                .flatten()
                .any(Option::is_some)
                .then(|| LastSelect {
                    ended: std::time::Instant::now(),
                    locks,
                    order: self.live_order.each_ref().map(|order| PickOrder(order.0)),
                });
        }
        // The session can disappear shortly before Windows sees the game process.
        // Don't promote an old dodge if an unrelated match starts much later.
        if self
            .last_select
            .as_ref()
            .is_some_and(|s| s.ended.elapsed() > std::time::Duration::from_secs(30))
        {
            self.last_select = None;
        }
        if matches!(next, Event::InGame) && !matches!(self.event, Some(Event::InGame)) {
            if let Some(game) = self.last_select.take() {
                self.manual = game.locks;
                self.order = game.order;
                self.manual_hints = Default::default();
                self.unlocked.clear();
                clear_filters(w);
                let enemy = self.manual[0].iter().all(Option::is_some)
                    && self.manual[1].iter().any(Option::is_none);
                w.set_manual_opponent(enemy);
                w.set_opponent(enemy);
                w.set_manual_position(-1);
                w.set_card_menu(false);
                w.invoke_close_reports();
            }
        }
    }

    fn receive(&mut self, w: &DraftWindow, msg: Message) {
        match msg {
            Message::Pickable(ids) => {
                if !w.get_live() || ids.is_empty() {
                    return;
                }
                self.pickable = Some(ids);
            }
            Message::LeagueAction(result) => {
                match result.command {
                    league::Command::Hover { champion_id, .. } => {
                        let key = champion_id.to_string();
                        if !result.ok {
                            if self.local_hover.pending_hover.as_deref() == Some(key.as_str()) {
                                self.local_hover.pending_hover = None;
                            }
                            if self.local_hover.clicked_key.as_deref() == Some(key.as_str()) {
                                self.local_hover.clicked_key = None;
                            }
                            self.local_hover.action_error =
                                Some("Could not hover champion in League client".into());
                        } else {
                            let lcu_hover = self.local_pick_info().and_then(|(_, _, h)| h);
                            if lcu_hover == Some(key.as_str())
                                && self.local_hover.pending_hover.as_deref() == Some(key.as_str())
                            {
                                self.local_hover.pending_hover = None;
                            }
                        }
                    }
                    league::Command::LockIn { .. } => {
                        if !result.ok {
                            self.local_hover.locking = false;
                            self.local_hover.action_error =
                                Some("Could not lock in champion in League client".into());
                        }
                    }
                }
            }
            Message::League(mut event) => {
                if self.prefs.disable_league_client_integration {
                    event = Event::Offline;
                }
                let previous_lcu_hover = self
                    .local_pick_info()
                    .and_then(|(_, _, hover)| hover.map(str::to_string));
                if !matches!(event, Event::Draft { .. }) {
                    self.pickable = None;
                    self.local_hover = LocalHover::default();
                } else if let Event::Draft { allies, live, .. } = &event {
                    let local_locked = live.local_slot().is_some_and(|s| allies[s].is_some());
                    if local_locked || live.local_pick_action.is_none() {
                        self.local_hover = LocalHover::default();
                    } else if let Some(pending) = &self.local_hover.pending_hover {
                        if live.local_hover.as_deref() == Some(pending.as_str()) {
                            self.local_hover.pending_hover = None;
                        } else if live.local_hover.is_some()
                            && live.local_hover != previous_lcu_hover
                        {
                            self.local_hover.pending_hover = None;
                            self.local_hover.preferred_role = None;
                            if self.local_hover.clicked_key.is_some() {
                                self.local_hover.clicked_key = live.local_hover.clone();
                            }
                        }
                    } else if live.local_hover.is_none() {
                        self.local_hover.clicked_key = None;
                        self.local_hover.preferred_role = None;
                        self.local_hover.synced_hover = None;
                        self.local_hover.locking = false;
                    } else {
                        if live.local_hover != previous_lcu_hover {
                            self.local_hover.preferred_role = None;
                        }
                        if self.local_hover.clicked_key.is_some() {
                            self.local_hover.clicked_key = live.local_hover.clone();
                        }
                    }
                }
                self.track_match(w, &event);
                #[cfg(windows)]
                desktop::sync_game(w, self.event.as_ref(), &event);
                let entering_or_leaving = w.get_live() != matches!(event, Event::Draft { .. });
                if entering_or_leaving {
                    self.overrides = Default::default();
                    clear_filters(w);
                    if w.get_live() {
                        w.set_opponent(w.get_manual_opponent());
                    }
                }
                self.sync_live_selection(w, &event);
                let old_teams = self.teams.clone();
                let old_order = self.live_order.each_ref().map(|o| o.0);
                self.event = Some(event);
                self.render(w);
                if entering_or_leaving
                    || old_order != self.live_order.each_ref().map(|o| o.0)
                    || old_teams != self.teams
                {
                    w.set_card_menu(false);
                }
                if entering_or_leaving {
                    w.invoke_close_reports();
                } else if old_teams != self.teams {
                    self.refresh_live_report(w);
                }
                return;
            }
            Message::GridFavorites(mut favorites) => {
                if !w.get_live() || self.prefs.disable_league_client_integration {
                    return;
                }
                favorites.retain(|(_, role)| *role < self.prefs.pool.len());
                favorites.sort_unstable();
                favorites.dedup();
                self.grid_favorites = favorites;
                self.refresh_import_count(w);
                return;
            }
            Message::Loaded(Ok(data)) => {
                w.set_patch(header::patch_label(&data.current.version, data.cached).into());
                header::refresh(w, &data, chrono::Local::now());
                self.scores = None;
                // Spaces prevent a normalized query from matching across aliases.
                self.search_names = data
                    .current
                    .champions
                    .iter()
                    .map(|(key, c)| {
                        let mut terms = format!("{} {}", normalize(&c.name), normalize(&c.id));
                        if let Some(name) = c.chinese_name() {
                            terms.push(' ');
                            terms.push_str(&normalize(name));
                        }
                        (key.clone(), terms)
                    })
                    .collect();
                self.data = Some(data);
            }
            Message::Loaded(Err(err)) => {
                w.set_failed(true);
                w.set_notice(format!("Could not load draft data: {err}").into());
            }
            Message::Splash(id, hovering, img) => {
                // A hover can lock while its grayscale thumbnail is still in flight.
                if let (Some(slot), Some(img)) = (
                    self.art.get_mut(&id).filter(|s| s.hovering == hovering),
                    img,
                ) {
                    let pixels = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(
                        img.as_raw(),
                        img.width(),
                        img.height(),
                    );
                    slot.image = Some(slint::Image::from_rgb8(pixels));
                    self.sidebars(w);
                }
                return;
            }
            Message::Icons(icons) => {
                for atlas in icons {
                    let sheet = slint::Image::from_rgba8(atlas.pixels);
                    for (id, s) in atlas.entries {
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
    w.set_pool_only(false);
    w.set_category(-1);
    w.set_analysis(false);
    w.set_filter(-1);
    w.set_query(SharedString::new());
    w.set_opponent(false);
}
fn setup_reports(w: &DraftWindow, board: &Rc<RefCell<Board>>) {
    let state = board.clone();
    let weak = w.as_weak();
    w.on_sort_overview(move |table, column| {
        use slint::Model;
        let Some(w) = weak.upgrade() else { return };
        let mut cols: Vec<_> = w.get_overview_sort_col().iter().collect();
        let mut desc: Vec<_> = w.get_overview_sort_desc().iter().collect();
        let i = table as usize;
        let initial = match table {
            4 => matches!(column, 2..=4 | 7),
            5 | 6 => column >= 4,
            _ => column >= 2,
        };
        if cols[i] != column {
            cols[i] = column;
            desc[i] = initial;
        } else if desc[i] == initial {
            desc[i] = !initial;
        } else {
            cols[i] = -1;
            desc[i] = false;
        }
        w.set_overview_sort_col(model(cols));
        w.set_overview_sort_desc(model(desc));
        let b = state.borrow();
        if let Some(data) = &b.data {
            b.analysis_overview(&w, data, &b.teams[0], &b.teams[1]);
        }
    });
    let state = board.clone();
    w.on_load_report(move |enemy, pick, preview_enemy, preview| {
        state.borrow().report(enemy, &pick, preview_enemy, &preview)
    });
    let state = board.clone();
    w.on_load_hints(move |enemy, row| state.borrow().hints(enemy, &row));
}
fn setup_header(w: &DraftWindow) {
    w.set_app_version(concat!("v", env!("CARGO_PKG_VERSION")).into());
    w.set_sites(model(SITES.into_iter().map(SharedString::from).collect()));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    let Some(activation) = desktop::acquire()?
    else {
        return Ok(());
    };
    let window = DraftWindow::new()?;
    setup_header(&window);
    let (tx, rx) = mpsc::channel();
    let sender = Sender(tx, window.as_weak());
    let art_sender = sender.clone();
    let requests = data::splash_worker(move |id, hovering, img| {
        art_sender.send(Message::Splash(id, hovering, img))
    });
    let board = Rc::new(RefCell::new(Board {
        requests: Some(requests),
        ..Board::default()
    }));
    let w = &window;
    let mut path = settings::path();
    let preferences = match path.as_deref().map(settings::Settings::load).transpose() {
        Ok(prefs) => prefs.unwrap_or_default(),
        Err(_) => {
            w.set_save_error(
                "Cannot read settings.json. Using defaults without overwriting it.".into(),
            );
            path = None;
            settings::Settings::default()
        }
    };
    w.set_analyze_hovers(preferences.analyze_hovers);
    w.set_auto_minimize(preferences.auto_minimize);
    w.set_auto_open_on_turn(preferences.auto_open_on_turn);
    w.set_disable_lcu(preferences.disable_league_client_integration);
    w.set_site_index(preferences.site_index() as i32);

    w.set_unavailable_mode(preferences.unavailable as i32);
    w.set_ban_placement(preferences.ban_placement as i32);
    w.set_favorites_first(preferences.favorites_first);
    w.set_show_advanced_winrates(preferences.show_advanced_winrates);
    w.set_risk(preferences.scoring.risk as i32);
    w.set_min_games(preferences.scoring.min_games as i32);
    w.set_ignore_winrates(preferences.scoring.ignore_champion_winrates);
    let lcu_enabled = Arc::new(AtomicBool::new(
        !preferences.disable_league_client_integration,
    ));
    board.borrow_mut().prefs = preferences;
    board.borrow_mut().render(w);
    let header_timer = slint::Timer::default();
    let state = board.clone();
    let weak = window.as_weak();
    header_timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(30),
        move || {
            if let (Some(w), Some(data)) = (weak.upgrade(), state.borrow().data.as_ref()) {
                header::refresh(&w, data, chrono::Local::now());
            }
        },
    );
    let weak = window.as_weak();
    let (saves, writer) = path
        .map(|path| {
            settings::save_worker(path, move |saved| {
                let _ = weak.upgrade_in_event_loop(move |w| {
                    w.set_save_error(if saved {
                        SharedString::new()
                    } else {
                        "Cannot save settings. Changes are temporary.".into()
                    });
                });
            })
        })
        .unzip();
    let state = board.clone();
    let weak = window.as_weak();
    let lcu_enabled_save = lcu_enabled.clone();
    window.on_save_settings(move || {
        let w = weak.unwrap();
        let mut board = state.borrow_mut();
        let prefs = &mut board.prefs;
        let was_disabled = prefs.disable_league_client_integration;
        prefs.analyze_hovers = w.get_analyze_hovers();
        prefs.auto_minimize = w.get_auto_minimize();
        prefs.auto_open_on_turn = w.get_auto_open_on_turn();
        prefs.disable_league_client_integration = w.get_disable_lcu();
        prefs.site = SITES
            .get(w.get_site_index() as usize)
            .unwrap_or(&SITES[0])
            .to_string();
        prefs.unavailable = settings::Unavailable::from_index(w.get_unavailable_mode());
        prefs.ban_placement = settings::Unavailable::from_index(w.get_ban_placement());
        prefs.favorites_first = w.get_favorites_first();
        prefs.show_advanced_winrates = w.get_show_advanced_winrates();
        prefs.scoring.risk = w.get_risk() as usize;
        prefs.scoring.min_games = w.get_min_games() as u32;
        prefs.scoring.ignore_champion_winrates = w.get_ignore_winrates();
        let disabled = prefs.disable_league_client_integration;
        lcu_enabled_save.store(!disabled, Ordering::Relaxed);
        if let Some(tx) = &saves {
            if tx.send(prefs.clone()).is_err() {
                w.set_save_error("Cannot save settings. Changes are temporary.".into());
            }
        } else if w.get_save_error().is_empty() {
            w.set_save_error("No local settings folder. Changes are temporary.".into());
        }
        if disabled && !was_disabled {
            board.event = Some(Event::Offline);
            board.local_hover = LocalHover::default();
            board.last_select = None;
            board.pickable = None;
            board.overrides = Default::default();
            clear_filters(&w);
            w.set_opponent(w.get_manual_opponent());
        }
        board.refresh_import_count(&w);
        board.render(&w);
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_import_favorites(move || {
        let w = weak.unwrap();
        state.borrow_mut().import_favorites(&w);
        w.invoke_save_settings();
    });
    let weak = window.as_weak();
    window.on_open_link(move |url| {
        let url = url.to_string();
        let weak = weak.clone();
        thread::spawn(move || {
            if webbrowser::open(&url).is_err() {
                let _ = weak.upgrade_in_event_loop(|w| {
                    w.set_notice("Couldn't open your default browser.".into());
                });
            }
        });
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_favorite(move |key, slot| {
        state.borrow_mut().prefs.toggle(&key, slot as usize);
        weak.unwrap().invoke_save_settings();
    });
    let state = board.clone();
    let weak = window.as_weak();
    let (recorder, recording) = recorder::start().unzip();
    window.on_received(move || {
        let w = weak.unwrap();
        let mut received_grid = false;
        for msg in rx.try_iter() {
            received_grid |= matches!(msg, Message::GridFavorites(_));
            let mut board = state.borrow_mut();
            let transition = match (&recorder, &msg) {
                (Some(_), Message::League(next))
                    if !board.prefs.disable_league_client_integration =>
                {
                    Some(recorder::Transition::new(board.event.as_ref(), next))
                }
                _ => None,
            };
            board.receive(&w, msg);
            if let (Some(recorder), Some(transition)) = (&recorder, transition) {
                recorder.record(transition, &w, &board);
            }
        }
        // Persist the offer, not just acceptance, after processing any queued dodge.
        if received_grid
            && state
                .borrow_mut()
                .offer_import(&w, chrono::Utc::now().timestamp())
        {
            w.invoke_save_settings();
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
    setup_reports(&window, &board);
    let state = board.clone();
    let weak = window.as_weak();
    window.on_refresh(move || state.borrow_mut().render(&weak.unwrap()));
    let state = board.clone();
    let weak = window.as_weak();
    window.on_hint_role(move |enemy, position, role| {
        state.borrow_mut().toggle_hint(
            &weak.unwrap(),
            enemy as usize,
            position as usize,
            role as usize,
        );
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_lock_role(move |enemy, slot, target| {
        state.borrow_mut().move_slot(
            &weak.unwrap(),
            enemy as usize,
            slot as usize,
            target as usize,
        );
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_assign(move |key, slot| {
        let w = weak.unwrap();
        state.borrow_mut().assign(&w, &key, slot);
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_hover_live(move |key, slot| {
        let w = weak.unwrap();
        state.borrow_mut().hover_live(&w, &key, slot);
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_lock_in(move || {
        let w = weak.unwrap();
        state.borrow_mut().lock_in(&w);
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_remove(move |enemy, role| {
        state
            .borrow_mut()
            .remove(&weak.unwrap(), enemy, role as usize);
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_reset(move || state.borrow_mut().reset(&weak.unwrap(), None));
    let state = board.clone();
    let weak = window.as_weak();
    window.on_reset_team(move |enemy| {
        state
            .borrow_mut()
            .reset(&weak.unwrap(), Some(enemy as usize))
    });
    let state = board.clone();
    let weak = window.as_weak();
    window.on_stats(move |enemy, role| {
        let w = weak.unwrap();
        if let Some(url) = state
            .borrow()
            .pick_build(enemy, role as usize, &w.get_provider())
        {
            let weak = w.as_weak();
            thread::spawn(move || {
                if webbrowser::open(&url).is_err() {
                    let _ = weak.upgrade_in_event_loop(|w| {
                        w.set_notice("Couldn't open your default browser.".into());
                    });
                }
            });
        }
    });
    sender.load();
    let pickable_sender = sender.clone();
    let favorites_sender = sender.clone();
    let action_sender = sender.clone();
    let commands = league::watch(
        lcu_enabled,
        move |event| sender.send(Message::League(event)),
        move |ids| pickable_sender.send(Message::Pickable(ids)),
        move |favorites| favorites_sender.send(Message::GridFavorites(favorites)),
        move |result| action_sender.send(Message::LeagueAction(result)),
    );
    board.borrow_mut().lcu_commands = Some(commands);
    #[cfg(all(windows, target_arch = "x86_64"))]
    let update = updater::start(&window);
    #[cfg(windows)]
    let result = desktop::run(&window, activation);
    #[cfg(not(windows))]
    let result = window.run();
    window.on_received(|| {});
    if let Some(recording) = recording {
        let _ = recording.join();
    }
    // Release the callback's sender before waiting for the final save.
    window.on_save_settings(|| {});
    if let Some(writer) = writer {
        writer
            .join()
            .map_err(|_| "Settings writer stopped unexpectedly")?;
    }
    result?;
    #[cfg(all(windows, target_arch = "x86_64"))]
    if let Ok(staged) = update.try_recv() {
        staged.finish();
    }
    Ok(())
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

    thread_local! {
        static CLOCK_MS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }

    fn advance(ms: u64) {
        CLOCK_MS.with(|clock| clock.set(clock.get() + ms));
        platform::update_timers_and_animations();
    }

    struct Headless(Rc<MinimalSoftwareWindow>);
    impl platform::Platform for Headless {
        fn duration_since_start(&self) -> std::time::Duration {
            std::time::Duration::from_millis(CLOCK_MS.with(std::cell::Cell::get))
        }
        fn create_window_adapter(
            &self,
        ) -> Result<Rc<dyn platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }

    fn click_at(w: &DraftWindow, screen: &MinimalSoftwareWindow, x: f32, y: f32) {
        click_button(w, screen, x, y, platform::PointerEventButton::Left);
    }

    fn click_button(
        w: &DraftWindow,
        screen: &MinimalSoftwareWindow,
        x: f32,
        y: f32,
        button: platform::PointerEventButton,
    ) {
        use slint::platform::WindowEvent;
        let position = point_at(w, screen, x, y);
        w.window()
            .dispatch_event(WindowEvent::PointerPressed { position, button });
        w.window()
            .dispatch_event(WindowEvent::PointerReleased { position, button });
    }

    fn point_at(
        w: &DraftWindow,
        screen: &MinimalSoftwareWindow,
        x: f32,
        y: f32,
    ) -> slint::LogicalPosition {
        use slint::platform::WindowEvent;
        let position = slint::LogicalPosition::new(x, y);
        let draw = || {
            platform::update_timers_and_animations();
            screen.draw_if_needed(|renderer| {
                renderer.render(&mut vec![Rgb8Pixel::default(); 980 * 635], 980);
            });
        };
        draw();
        w.window()
            .dispatch_event(WindowEvent::PointerMoved { position });
        draw();
        position
    }

    #[test]
    fn draft_feedback_animates_then_stops_redrawing() {
        use slint::platform::{Key, WindowEvent};
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.set_ready(true);
        // The five empty slots on each side establish the production list viewport.
        Board::default().sidebars(&w);
        w.set_rows(model(vec![Row::default(); 12]));
        w.set_notice(SharedString::new());
        w.set_ally_rate("50.00".into());
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let mut pixels = vec![Rgb8Pixel::default(); 980 * 635];
        let mut frame = |ms| {
            advance(ms);
            let drawn = screen.draw_if_needed(|renderer| {
                renderer.render(&mut pixels, 980);
            });
            drawn.then(|| pixels.clone())
        };
        frame(0).unwrap();
        screen.request_redraw();
        let initial = frame(500).unwrap();
        assert!(frame(500).is_none());

        w.window().dispatch_event(WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(350., 260.),
        });
        frame(0).unwrap();
        let hover = frame(60).unwrap();
        let settled = frame(200).unwrap();
        let row = 260 * 980 + 375;
        assert_ne!(initial[row], hover[row]);
        assert_ne!(hover[row], settled[row]);
        // Slint can queue a final repaint while resolving the last animation frame.
        frame(16);
        assert!(!w.window().has_active_animations());
        assert!(frame(500).is_none());

        for key in [Key::DownArrow, Key::DownArrow] {
            w.window()
                .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
            w.window()
                .dispatch_event(WindowEvent::KeyReleased { text: key.into() });
        }
        assert_eq!(w.get_selected_row(), 1);
        frame(0).unwrap();
        let selected = frame(200).unwrap();
        // Check the selection stripe, independent of champion artwork and text.
        let stripe = 321 * 980 + 180;

        assert_ne!(selected[stripe], initial[stripe]);
        frame(16);
        assert!(!w.window().has_active_animations());
        assert!(frame(500).is_none());

        w.set_ally_winrate(0.5612);
        w.set_ally_rate("56.12".into());
        frame(0).unwrap();
        let midway = frame(100).unwrap();
        let header = 115 * 980..165 * 980;
        assert!(midway[header.clone()] != initial[header.clone()]);
        w.set_ally_winrate(0.5);
        w.set_ally_rate("50.00".into());
        frame(0).unwrap();
        let restored = frame(2500).unwrap();
        assert!(restored[header.clone()] == initial[header]);
        let repaints = [16, 16, 16, 16, 500, 1_000, 5_000].map(|ms| frame(ms).is_some());
        assert!(!w.window().has_active_animations());
        assert_eq!(&repaints[3..], &[false; 4], "{repaints:?}");
    }

    #[test]
    fn empty_menu_hints_follow_positions_and_removal_selects_first_vacancy() {
        use slint::platform::WindowEvent;
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.set_ready(true);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let board = Rc::new(RefCell::new(Board::default()));
        let state = board.clone();
        let weak = w.as_weak();
        w.on_hint_role(move |enemy, position, role| {
            state.borrow_mut().toggle_hint(
                &weak.unwrap(),
                enemy as usize,
                position as usize,
                role as usize,
            )
        });
        let state = board.clone();
        let weak = w.as_weak();
        w.on_remove(move |enemy, role| {
            state
                .borrow_mut()
                .remove(&weak.unwrap(), enemy, role as usize)
        });
        let click = |x, y| click_at(&w, &screen, x, y);
        let key = |text: &str| {
            w.window()
                .dispatch_event(WindowEvent::KeyPressed { text: text.into() });
            w.window()
                .dispatch_event(WindowEvent::KeyReleased { text: text.into() });
        };
        for side in 0..2 {
            let enemy = side == 1;
            let offset = if enemy { 817. } else { 0. };
            let menu_x = if enemy { 700. } else { 280. };
            board.borrow_mut().reset(&w, None);
            w.set_manual_opponent(enemy);
            w.set_opponent(enemy);
            board.borrow_mut().assign(&w, "103", 2);
            // Position 3 now points at Top, not the third role.
            click(offset + 145., 384.);
            assert!(w.get_card_menu());
            for y in [418., 456., 494.] {
                click(menu_x, y);
                assert!(w.get_card_menu());
            }
            for shortcut in ["b", "f", "r"] {
                key(shortcut);
                assert!(w.get_card_menu());
            }
            assert!(!w.get_report_open());
            click(menu_x, 551.);
            assert!(!w.get_card_menu());
            assert_eq!(board.borrow().manual_hints[side][2], Some(2));
            assert_eq!(w.get_manual_position(), 1);
            assert_eq!(w.get_filter(), -1);
            assert!(board.borrow().unlocked.is_empty());
            board.borrow_mut().toggle_hint(&w, side, 2, 2);
            assert_eq!(board.borrow().manual_hints[side][2], None);
            board.borrow_mut().toggle_hint(&w, side, 2, 4);
            w.set_manual_position(2);
            board.borrow_mut().assign(&w, "86", 0);
            assert_eq!(board.borrow().manual_hints[side][2], None);
            w.set_manual_position(4);
            board.borrow_mut().assign(&w, "64", 1);
            board.borrow_mut().move_slot(&w, side, 2, 1);
            for action in ["menu", "cross", "r"] {
                w.set_manual_position(3);
                w.set_filter(3);
                w.set_pool_only(true);
                if action == "cross" {
                    click(offset + 116., 570.);
                } else {
                    click(offset + 145., 570.);
                    assert!(w.get_card_menu());
                    if action == "menu" {
                        click(menu_x, 466.);
                    } else {
                        key("r");
                    }
                }
                assert!(!w.get_card_menu());
                assert_eq!(w.get_manual_position(), 1, "side {side}, {action}");
                assert_eq!(w.get_manual_opponent(), enemy);
                assert!(!w.get_pool_only() && w.get_filter() == -1);
                assert_eq!(board.borrow().manual[side][2], None);
                assert_eq!(board.borrow().manual[side][1].as_deref(), Some("103"));
                w.set_manual_position(4);
                board.borrow_mut().assign(&w, "64", 2);
            }
            board.borrow_mut().toggle_hint(&w, side, 1, 4);
            board.borrow_mut().reset(&w, Some(side));
            assert_eq!(board.borrow().manual_hints[side], [None; 5]);
        }
    }

    #[test]
    fn card_shortcuts_follow_pointer_and_current_scoring_role_without_menu_focus() {
        use slint::platform::{Key, WindowEvent};
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let mut board = Board::default();
        board.receive(&w, Message::Loaded(Ok(report_data())));
        for id in ["Annie", "Olaf"] {
            board.art.insert(
                id.into(),
                Splash {
                    hovering: false,
                    image: Some(slint::Image::from_rgb8(slint::SharedPixelBuffer::new(2, 2))),
                },
            );
        }
        let actions = Rc::new(RefCell::new(Vec::new()));
        let builds = actions.clone();
        w.on_stats(move |enemy, role| builds.borrow_mut().push(("build", enemy, role)));
        let removes = actions.clone();
        w.on_remove(move |enemy, role| removes.borrow_mut().push(("remove", enemy, role)));
        let point = |x, y| point_at(&w, &screen, x, y);
        let press = |text: SharedString| {
            w.window()
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            w.window().dispatch_event(WindowEvent::KeyReleased { text });
            platform::update_timers_and_animations();
        };
        for (enemy, key, x) in [(false, "1", 75.), (true, "2", 892.)] {
            w.set_manual_opponent(enemy);
            w.set_opponent(enemy);
            w.set_manual_position(0);
            if enemy {
                w.invoke_focus_search();
                press("o".into());
                assert_eq!(w.get_query(), "o");
            }
            board.assign(&w, key, 2);
            platform::update_timers_and_animations();
            assert!(!w.get_draft_search_focused());
            let query = w.get_query();
            point(x, 222.);
            assert!(!w.get_card_menu());
            w.window()
                .dispatch_event(WindowEvent::KeyPressed { text: "b".into() });
            w.window()
                .dispatch_event(WindowEvent::KeyPressRepeated { text: "b".into() });
            w.window()
                .dispatch_event(WindowEvent::KeyReleased { text: "b".into() });
            assert_eq!(actions.take(), [("build", enemy, 2)]);
            assert_eq!(w.get_query(), query);
            point(x - 40., 200.);
            press("f".into());
            assert!(w.get_report_open() && !w.get_analysis());
            assert_eq!(w.get_report_enemy(), enemy);
            assert_eq!(w.get_report_pick().key, key);
            assert!(w.get_trial_pick().key.is_empty());
            press("b".into());
            press("r".into());
            assert!(actions.take().is_empty());
            press(Key::Escape.into());
            assert!(!w.get_report_open());
            point(x, 222.);
            for text in ["r".into(), Key::Delete.into(), Key::Backspace.into()] {
                press(text);
                assert_eq!(actions.take(), [("remove", enemy, 2)]);
            }
            point(x, 315.);
            press("b".into());
            press("f".into());
            press("r".into());
            assert!(!w.get_report_open() && actions.take().is_empty());
        }

        point(75., 222.);
        for modifier in [Key::Control, Key::Alt] {
            w.window().dispatch_event(WindowEvent::KeyPressed {
                text: modifier.into(),
            });
            press("b".into());
            w.window().dispatch_event(WindowEvent::KeyReleased {
                text: modifier.into(),
            });
        }
        w.window().dispatch_event(WindowEvent::PointerExited);
        press("b".into());
        assert!(actions.take().is_empty());
        w.set_query(SharedString::new());
        w.invoke_focus_search();
        point(75., 222.);
        for text in ["b", "f", "r"] {
            press(text.into());
        }
        assert!(w.get_draft_search_focused() && !w.get_report_open());
        assert_eq!(w.get_query(), "bfr");
        press(Key::Backspace.into());
        assert_eq!(w.get_query(), "bf");
        assert!(actions.take().is_empty());
        press(Key::Escape.into());

        let mut event = select_event(None);
        if let Event::Draft {
            allies, enemies, ..
        } = &mut event
        {
            allies[2] = Some("1".into());
            enemies[2] = Some("2".into());
        }
        board.receive(&w, Message::League(event.clone()));
        assert!(w.get_live());
        for (enemy, x) in [(false, 75.), (true, 892.)] {
            point(x, 410.);
            press("b".into());
            assert_eq!(actions.take(), [("build", enemy, 2)]);
            board.move_slot(&w, enemy as usize, 2, 0);
            // The display position stays put while its scoring role changes.
            point(x + 1., 410.);
            press("b".into());
            assert_eq!(actions.take(), [("build", enemy, 0)]);
            press("f".into());
            assert!(w.get_report_open());
            assert_eq!(w.get_report_pick().slot, 0);
            assert_eq!(w.get_report_pick().key, if enemy { "2" } else { "1" });
            press(Key::Escape.into());
            point(x, 410.);
            for text in ["r".into(), Key::Delete.into(), Key::Backspace.into()] {
                press(text);
            }
            assert!(actions.take().is_empty());
        }
        // Replace the occupant under the stationary pointer, invalidating its old pin.
        if let Event::Draft {
            allies, enemies, ..
        } = &mut event
        {
            std::mem::swap(&mut allies[2], &mut enemies[2]);
        }
        board.receive(&w, Message::League(event));
        platform::update_timers_and_animations();
        press("b".into());
        assert_eq!(actions.take(), [("build", true, 2)]);
        press("f".into());
        assert!(w.get_report_open() && w.get_report_enemy());
        assert_eq!(w.get_report_pick().key, "1");
    }

    #[test]
    fn sidebar_actions_respect_live_locks() {
        use std::cell::Cell;
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.set_ready(true);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        w.set_rows(model(vec![Row::default(); 12]));
        w.set_enemies(model(vec![Pick::default(); 5]));
        let mut picks = vec![Pick::default(); 5];
        picks[2] = Pick {
            name: "Ahri".into(),
            key: "103".into(),
            role: "Mid".into(),
            ..Default::default()
        };
        w.set_allies(model(picks));
        let action = Rc::new(Cell::new(None));
        let build = action.clone();
        w.on_stats(move |enemy, slot| build.set(Some(("build", enemy, slot))));
        let remove = action.clone();
        w.on_remove(move |enemy, slot| remove.set(Some(("remove", enemy, slot))));
        let click = |x, y| click_at(&w, &screen, x, y);
        click(40., 222.);
        assert_eq!(w.get_filter(), -1);
        assert_eq!(w.get_manual_position(), 0);
        click(75., 410.);
        assert_eq!(w.get_report_pick().key, "103");
        assert!(w.get_report_open() && !w.get_analysis());
        w.invoke_close_reports();
        click(30., 437.);
        assert_eq!(action.take(), Some(("build", false, 2)));
        click(145., 384.);
        assert!(w.get_card_menu());
        click(250., 426.);
        assert!(!w.get_card_menu());
        assert_eq!(action.take(), Some(("remove", false, 2)));
        click(116., 384.);
        assert_eq!(action.take(), Some(("remove", false, 2)));
        assert!(!w.get_analysis());
        platform::update_timers_and_animations();
        w.window()
            .dispatch_event(platform::WindowEvent::KeyPressed { text: "b".into() });
        w.window()
            .dispatch_event(platform::WindowEvent::KeyReleased { text: "b".into() });
        assert_eq!(action.take(), Some(("build", false, 2)));
        let reset = action.clone();
        w.on_reset_team(move |enemy| reset.set(Some(("reset", enemy, -1))));
        click(148., 79.);
        assert!(w.get_card_menu());
        click(245., 125.);
        assert_eq!(action.take(), Some(("reset", false, -1)));
        w.set_live(true);
        click(116., 384.);
        assert_eq!(action.get(), None);
        assert!(w.get_report_open());
        assert_eq!(w.get_report_pick().key, "103");
    }

    #[test]
    fn header_controls_at_minimum_size() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        setup_header(&w);
        w.set_ready(true);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let click = |x, y| click_at(&w, &screen, x, y);
        click(916., 30.);
        assert!(w.get_settings_open());
        click(745., 158.);
        assert_eq!(w.get_risk(), 4);
        assert!(w.get_settings_open() && !w.get_analysis());
        click(766., 50.);
        assert!(!w.get_settings_open());
        click(310., 86.);
        assert!(w.get_analysis() && !w.get_settings_open());
        click(916., 30.);
        click(45., 220.);
        assert!(w.get_analysis() && !w.get_settings_open());
        assert_eq!(w.get_filter(), -1);
        click(210., 86.);
        assert!(!w.get_analysis());
        click(958., 30.);
        assert!(w.get_options_open());
        click(860., 143.);
        assert!(!w.get_options_open());
        assert_eq!(w.get_provider(), SITES[1]);
        click(958., 30.);
        click(310., 86.);
        assert!(!w.get_options_open() && !w.get_analysis());
    }

    #[test]
    fn update_menu_and_consent_are_separate_at_minimum_size() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        setup_header(&w);
        w.set_windows_desktop(true);
        w.set_ready(true);
        w.set_update_blocked(false);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let actions = Rc::new(RefCell::new(Vec::new()));
        let check = actions.clone();
        w.on_check_update(move || check.borrow_mut().push("check"));
        let later = actions.clone();
        w.on_dismiss_update(move || later.borrow_mut().push("later"));
        let install = actions.clone();
        w.on_install_update(move || install.borrow_mut().push("install"));
        let click = |x, y| click_at(&w, &screen, x, y);
        click(958., 30.);
        click(860., 443.);
        assert_eq!(*actions.borrow(), ["check"]);
        w.set_update_status(
            "OxideDraft 1.0.0-dev.2 available. Close League before updating.".into(),
        );
        w.set_update_offered(true);
        click(925., 82.);
        assert_eq!(*actions.borrow(), ["check", "later"]);
        click(770., 82.);
        assert_eq!(*actions.borrow(), ["check", "later", "install"]);
    }

    #[test]
    fn analysis_controls_at_minimum_width() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.set_metrics(model(vec![Metric::default(); 4]));
        w.set_analysis(true);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let click = |x, y| click_at(&w, &screen, x, y);
        assert_eq!(w.get_category(), -1);
        assert!(!w.get_expanded_insights() && !w.get_expanded_duos());
        click(315., 136.);
        assert_eq!(w.get_category(), 4);
        click(658., 136.);
        assert!(!w.get_opponent());
        click(753., 136.);
        assert!(w.get_opponent());
    }

    #[test]
    fn draft_table_targets_at_minimum_width() {
        use std::cell::Cell;
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.set_ready(true);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        w.set_rows(model(vec![Row {
            key: "103".into(),
            pick: Board::default().pick(Some("103"), 2),
            slot: 2,
            ..Default::default()
        }]));
        let action = Rc::new(Cell::new(None));
        let star = action.clone();
        w.on_favorite(move |key, slot| star.set(Some(("star", key, slot))));
        let pick = action.clone();
        w.on_assign(move |key, slot| pick.set(Some(("pick", key, slot))));
        let click = |x, y| click_at(&w, &screen, x, y);
        w.set_query("Ahri".into());
        click(334., 150.);
        assert!(w.get_query().is_empty());
        click(470., 150.);
        assert!(w.get_opponent());
        click(382., 150.);
        assert!(!w.get_opponent());
        for slot in 0..5 {
            click(545. + 39. * slot as f32, 150.);
            assert_eq!(w.get_filter(), slot);
        }
        click(701., 150.);
        assert_eq!(w.get_filter(), -1);
        let mut picks = vec![Pick::default(); 5];
        picks[2].key = "238".into();
        w.set_allies(model(picks));
        click(623., 150.);
        assert_eq!(w.get_filter(), -1);
        click(785., 150.);
        assert!(w.get_analyze_hovers());
        click(745., 150.);
        assert!(w.get_filters_open());
        click(568., 270.);
        assert_eq!(w.get_min_games(), 2500);
        assert!(!w.get_filters_open());
        click(745., 150.);
        click(196., 210.);
        assert!(!w.get_filters_open() && !w.get_pool_only());
        click(196., 210.);
        assert!(w.get_pool_only());
        for (x, column, first_descending) in [(235., 1, false), (350., 2, false), (770., 8, true)] {
            for descending in [first_descending, !first_descending] {
                click(x, 210.);
                assert_eq!(w.get_sort_column(), column);
                assert_eq!(w.get_sort_descending(), descending);
            }
            click(x, 210.);
            assert_eq!(w.get_sort_column(), -1);
        }
        click(235., 210.);
        click(770., 210.);
        assert_eq!(w.get_sort_column(), 8);
        assert!(w.get_sort_descending());
        click(235., 210.);
        assert_eq!(w.get_sort_column(), 1);
        assert!(!w.get_sort_descending());
        // The former tier target belongs to the Champion header.
        click(440., 210.);
        assert_eq!(w.get_sort_column(), 2);
        assert!(!w.get_sort_descending());
        click(440., 210.);
        assert!(w.get_sort_descending());
        click(196., 260.);
        assert_eq!(action.take(), Some(("star", "103".into(), 2)));
        click(350., 260.);
        assert_eq!(action.take(), Some(("pick", "103".into(), 2)));
        assert_eq!(w.get_hint_index(), 0);
        let note = w.get_hover_note();
        assert!(!note.is_empty());
        w.invoke_suppress_hints();
        let point = |x| {
            w.window()
                .dispatch_event(platform::WindowEvent::PointerMoved {
                    position: slint::LogicalPosition::new(x, 260.),
                });
            platform::update_timers_and_animations();
        };
        let mut replacement = w.get_rows().row_data(0).unwrap();
        replacement.key = "238".into();
        replacement.pick = Board::default().pick(Some("238"), 2);
        replacement.delta = "+1.23".into();
        w.set_rows(model(vec![replacement]));
        point(350.);
        assert!(w.get_waiting_for_movement());
        assert_eq!(w.get_hint_index(), -1);
        assert!(w.get_hover_note().is_empty());
        point(351.);
        assert_eq!(w.get_hint_index(), 0);
        assert_ne!(w.get_hover_note(), note);
        assert!(w.get_hover_note().contains("+1.23"));
        assert!(!w.get_hover_note().contains("games"));
        point(196.);
        assert_eq!(w.get_hint_index(), -1);
        assert!(w.get_hover_note().is_empty());
        click(770., 260.);
        assert_eq!(action.take(), Some(("pick", "238".into(), 2)));
        assert!(!w.get_report_open());
        click_button(&w, &screen, 350., 260., platform::PointerEventButton::Right);
        assert_eq!(action.take(), None);
        assert!(w.get_report_open() && !w.get_analysis());
        assert_eq!(w.get_report_pick().key, "238");
        assert_eq!(w.get_trial_pick().key, "238");
        w.invoke_close_reports();
        w.set_live(true);
        click(350., 260.);
        assert_eq!(action.take(), None);
        assert!(w.get_report_open() && !w.get_analysis());
        assert_eq!(w.get_trial_pick().key, "238");
        w.invoke_close_reports();
        assert!(w.get_pool_only() && w.get_sort_descending());
    }

    #[test]
    fn manual_assign_switches_sides_when_full() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let mut board = Board::default();
        for (slot, key) in ["1", "2", "3", "4", "5"].iter().enumerate() {
            board.assign(&w, key, slot as i32);
        }
        assert!(w.get_opponent());
        board.assign(&w, "6", 0);
        assert!(w.get_opponent());
        for (slot, key) in ["7", "8", "9", "10"].iter().enumerate() {
            board.assign(&w, key, slot as i32 + 1);
        }
        assert!(w.get_opponent());
        assert_eq!(board.manual[1][4].as_deref(), Some("10"));
        assert_eq!(w.get_manual_position(), -1);
        assert!(w.get_analysis());
        board.move_slot(&w, 1, 4, 4);
        w.set_pool_only(true);
        board.reset(&w, Some(1));
        assert!(board.manual[0].iter().all(Option::is_some));
        assert!(board.manual[1].iter().all(Option::is_none));
        assert!(board.unlocked.is_empty());
        assert!(w.get_manual_opponent() && !w.get_analysis() && !w.get_pool_only());
        assert_eq!(w.get_manual_position(), 0);
        board.reset(&w, None);
        assert!(!w.get_manual_opponent());
        assert!(board.manual.iter().flatten().all(Option::is_none));
    }

    #[test]
    fn draft_shortcuts_respect_search_and_live_select() {
        use slint::platform::{Key, WindowEvent};
        use std::cell::Cell;

        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.set_ready(true);
        w.set_rows(model(vec![
            Row {
                key: "103".into(),
                pick: Board::default().pick(Some("103"), 2),
                slot: 2,
                ..Default::default()
            },
            Row {
                key: "238".into(),
                pick: Board::default().pick(Some("238"), 2),
                slot: 2,
                ..Default::default()
            },
        ]));
        let assignments = Rc::new(Cell::new(0));
        let count = assignments.clone();
        w.on_assign(move |key, role| {
            assert_eq!(key, "103");
            assert_eq!(role, 2);
            count.set(count.get() + 1);
        });
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(1220, 790));
        let press = |text: SharedString| {
            w.window()
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            w.window().dispatch_event(WindowEvent::KeyReleased { text });
            platform::update_timers_and_animations();
        };
        let ctrl = |text: SharedString| {
            w.window().dispatch_event(WindowEvent::KeyPressed {
                text: Key::Control.into(),
            });
            press(text);
            w.window().dispatch_event(WindowEvent::KeyReleased {
                text: Key::Control.into(),
            });
        };
        platform::update_timers_and_animations();
        setup_header(&w);
        w.set_filters_open(true);
        press(Key::LeftArrow.into());
        press(Key::Return.into());
        assert!(!w.get_filters_open());
        assert_eq!(w.get_min_games(), 5000);
        assert_eq!(assignments.get(), 0);
        w.set_filters_open(true);
        press(Key::Escape.into());
        assert!(!w.get_filters_open());
        press(Key::F10.into());
        press(Key::DownArrow.into());
        press(Key::Return.into());
        assert_eq!(w.get_provider(), SITES[1]);
        assert!(!w.get_options_open());
        w.set_options_open(true);
        press(Key::DownArrow.into());
        assert_eq!(w.get_selected_row(), -1);
        press(Key::Escape.into());
        assert!(!w.get_options_open());
        w.set_options_open(true);
        press(Key::F1.into());
        assert!(!w.get_options_open());
        assert!(w.get_shortcuts_open());
        press(Key::DownArrow.into());
        assert_eq!(w.get_selected_row(), -1);
        press(Key::Escape.into());
        assert!(!w.get_shortcuts_open());
        ctrl("3".into());
        assert_eq!(w.get_filter(), 2);
        ctrl("f".into());
        press("j".into());
        assert_eq!(w.get_query(), "j");
        ctrl(",".into());
        assert!(w.get_settings_open());
        ctrl("1".into());
        assert_eq!(w.get_filter(), 2);
        press(Key::Tab.into());
        press(Key::Tab.into());
        press(Key::Tab.into());
        press(Key::Return.into());
        assert_eq!(w.get_risk(), 0);
        assert_eq!(assignments.get(), 0);
        assert_eq!(w.get_query(), "j");
        press(Key::F1.into());
        press(Key::Escape.into());
        assert!(w.get_settings_open() && !w.get_shortcuts_open());
        press(Key::Escape.into());
        assert!(!w.get_settings_open());
        press("k".into());
        assert_eq!(w.get_query(), "k");
        press(Key::UpArrow.into());
        assert_eq!(w.get_selected_row(), 0);
        press("j".into());
        press(Key::DownArrow.into());
        assert_eq!(w.get_selected_row(), 1);
        press("k".into());
        assert_eq!(w.get_selected_row(), 0);
        for entry in [Key::DownArrow, Key::UpArrow, Key::Return] {
            press(Key::DownArrow.into());
            assert_eq!(w.get_selected_row(), 1);
            ctrl("f".into());
            assert!(w.get_draft_search_focused());
            press(entry.into());
            assert_eq!(w.get_selected_row(), 0);
            assert_eq!(assignments.get(), 0);
        }
        press(Key::Return.into());
        assert_eq!(assignments.get(), 1);
        let starred = Rc::new(Cell::new(None));
        let favorite = starred.clone();
        w.on_favorite(move |key, slot| favorite.set(Some((key, slot))));
        ctrl("d".into());
        assert_eq!(starred.take(), Some(("103".into(), 2)));
        ctrl(Key::Return.into());
        assert!(w.get_report_open() && !w.get_analysis());
        assert_eq!(w.get_report_pick().key, "103");
        assert_eq!(w.get_trial_pick().key, "103");
        assert_eq!(w.get_trial_pick().slot, 2);
        assert!(!w.get_trial_enemy());
        assert_eq!(assignments.get(), 1);
        press(Key::Escape.into());
        assert!(!w.get_report_open() && !w.get_analysis());
        assert_eq!(w.get_selected_row(), 0);
        let resets = Rc::new(Cell::new(0));
        let count = resets.clone();
        w.on_reset(move || count.set(count.get() + 1));
        let reset = || {
            w.window().dispatch_event(WindowEvent::KeyPressed {
                text: Key::Shift.into(),
            });
            ctrl("R".into());
            w.window().dispatch_event(WindowEvent::KeyReleased {
                text: Key::Shift.into(),
            });
        };
        reset();
        assert_eq!(resets.get(), 1);
        w.set_live(true);
        reset();
        assert_eq!(resets.get(), 1);
        press(Key::Return.into());
        assert!(w.get_report_open() && !w.get_analysis());
        assert_eq!(w.get_report_pick().key, "103");
        assert_eq!(w.get_trial_pick().key, "103");
        assert_eq!(w.get_trial_pick().slot, 2);
        assert!(!w.get_trial_enemy());
        assert_eq!(assignments.get(), 1);
        press(Key::Escape.into());
        assert!(!w.get_report_open() && !w.get_analysis());
        assert_eq!(w.get_selected_row(), 0);
    }

    fn select_event(next_ally_role: Option<usize>) -> Event {
        Event::Draft {
            allies: Team::default(),
            enemies: Team::default(),
            hovers: Default::default(),
            assigned: [std::array::from_fn(Some); 2],
            bans: vec![],
            live: league::Live {
                cells: [std::array::from_fn(|i| Some(i as i64)); 2],
                next: next_ally_role.map(|r| r as i64),
                ..Default::default()
            },
        }
    }

    #[test]
    fn defer_updates_until_initial_sync_and_outside_live_sessions() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let mut board = Board::default();
        board.render(&w);
        assert!(w.get_update_blocked());
        for (event, blocked) in [
            (Event::Lobby, false),
            (select_event(None), true),
            (Event::InGame, true),
            (Event::Offline, false),
        ] {
            board.receive(&w, Message::League(event));
            assert_eq!(w.get_update_blocked(), blocked);
        }
    }

    #[test]
    fn later_occupied_assignment_wins_in_session_not_cell_order() {
        let assigned = [Some(1), Some(1), None, None, None];
        let mut order = PickOrder([2, 1, 0, 3, 4]);
        let mut team = [Some("8".into()), Some("7".into()), None, None, None];
        let mask = order.apply_assignments(&mut team, assigned);
        assert_eq!(mask, [false, true, false, false, false]);
        assert_eq!(team[1].as_deref(), Some("8"));
        assert_eq!(team[order.0[1]].as_deref(), Some("7"));
        let mut order = PickOrder([2, 1, 0, 3, 4]);
        let mut team = [None, Some("7".into()), None, None, None];
        assert_eq!(order.apply_assignments(&mut team, assigned), mask);
        assert_eq!(team[1].as_deref(), Some("7"));
        assert_eq!(
            order.apply_assignments(&mut Team::default(), assigned),
            [false; 5]
        );
    }

    #[test]
    fn role_labels_use_unrounded_cutoff_and_distinguish_unknown_confidence() {
        let labels = role_labels(2, Some(&[(2, 0.898), (0, 0.051), (1, 0.05), (3, 0.001)]));
        assert_eq!(labels.len(), 2);
        assert_eq!(labels[0].label, "89.8");
        assert_eq!(labels[1].label, "5.1");
        assert_eq!(role_labels(2, Some(&[(2, 1.0)]))[0].label, "100");
        assert_eq!(role_labels(2, Some(&[(2, 0.9999)]))[0].label, "100");
        let unknown = role_labels(2, Some(&[]));
        assert_eq!(unknown[0].slot, 2);
        assert_eq!(unknown[0].label, "—");
    }

    fn shuffled_event() -> Event {
        Event::Draft {
            allies: Team::default(),
            enemies: [Some("254".into()), Some("122".into()), None, None, None],
            hovers: Default::default(),
            assigned: [
                std::array::from_fn(Some),
                [None, None, Some(2), Some(3), Some(4)],
            ],
            bans: vec![],
            live: league::Live {
                slots: [[2, 4, 0, 1, 3], [1, 4, 0, 3, 2]],
                cells: [[4, 0, 3, 1, 2], [9, 5, 7, 6, 8]].map(|team| team.map(Some)),
                local: Some(4),
                next: Some(4),
                ..Default::default()
            },
        }
    }

    #[test]
    fn live_turns_follow_cells_without_resetting_unrelated_browsing() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.set_ready(true);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let mut board = Board::default();
        let mut event = shuffled_event();
        let update =
            |board: &mut Board, event: &Event| board.receive(&w, Message::League(event.clone()));
        w.set_analyze_hovers(false);
        update(&mut board, &event);
        assert_eq!((w.get_live_position(), w.get_filter()), (0, 2));
        assert_eq!(
            w.get_ally_order().iter().collect::<Vec<_>>(),
            [2, 4, 0, 1, 3]
        );
        click_at(&w, &screen, 40., 410.);
        assert_eq!((w.get_live_position(), w.get_filter()), (2, 0));
        w.set_query("ah".into());
        w.set_pool_only(true);
        if let Event::Draft { hovers, .. } = &mut event {
            hovers[0][4] = Some("412".into());
        }
        update(&mut board, &event);
        assert!(board.teams[0][4].is_none());
        assert_eq!(
            board.displayed[0][board.live_order[0].0[1]].as_deref(),
            Some("412")
        );
        w.set_analyze_hovers(true);
        board.render(&w);
        assert_eq!(board.teams[0][4].as_deref(), Some("412"));
        if let Event::Draft { allies, .. } = &mut event {
            allies[3] = Some("22".into());
        }
        update(&mut board, &event);
        assert!(w.get_pool_only() && w.get_query() == "ah");
        if let Event::Draft { allies, live, .. } = &mut event {
            allies[2] = Some("103".into());
            live.next = Some(3);
        }
        update(&mut board, &event);
        assert!(!w.get_pool_only() && w.get_query().is_empty());
        assert_eq!((w.get_live_position(), w.get_filter()), (2, 0));
        click_at(&w, &screen, 75., 222.);
        assert_eq!(w.get_report_pick().key, "103");
        assert_eq!(w.get_report_pick().slot, 2);
        w.set_query("jin".into());
        w.set_filter(1);
        w.set_pool_only(true);
        if let Event::Draft { bans, .. } = &mut event {
            bans.push("157".into());
        }
        update(&mut board, &event);
        assert!(w.get_report_open());
        assert_eq!((w.get_live_position(), w.get_filter()), (2, 1));
        w.invoke_close_reports();
        let target = Rc::new(std::cell::Cell::new(None));
        let action = target.clone();
        w.on_stats(move |side, role| action.set(Some((side, role))));
        click_at(&w, &screen, 30., 249.);
        assert_eq!(target.get(), Some((false, 2)));
        if let Event::Draft { live, .. } = &mut event {
            live.next = Some(1);
        }
        w.set_filter(0);
        update(&mut board, &event);
        assert_eq!((w.get_live_position(), w.get_filter()), (3, 1));
        assert!(w.get_pool_only() && w.get_query() == "jin");
        if let Event::Draft { live, .. } = &mut event {
            live.cells[0].swap(0, 3);
            live.slots[0].swap(0, 3);
        }
        update(&mut board, &event);
        assert_eq!((w.get_live_position(), w.get_filter()), (0, 1));
        if let Event::Draft { live, assigned, .. } = &mut event {
            live.next = Some(3);
            assigned[0][0] = None;
        }
        update(&mut board, &event);
        assert_eq!((w.get_live_position(), w.get_filter()), (2, -1));
        assert_eq!(w.get_allies().row_data(0).unwrap().hint_role, -1);
        board.receive(&w, Message::League(Event::Lobby));
        assert_eq!(w.get_live_position(), -1);
        assert!(w.get_analyze_hovers() && !w.get_pool_only() && w.get_query().is_empty());
    }

    #[test]
    fn live_click_hovers_and_locks_in_without_affecting_draft_calculation() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let board = Rc::new(RefCell::new(Board {
            lcu_commands: Some(cmd_tx),
            ..Board::default()
        }));
        setup_reports(&w, &board);
        let state = board.clone();
        let weak = w.as_weak();
        w.on_hover_live(move |key, slot| state.borrow_mut().hover_live(&weak.unwrap(), &key, slot));
        let state = board.clone();
        let weak = w.as_weak();
        w.on_lock_in(move || state.borrow_mut().lock_in(&weak.unwrap()));
        board
            .borrow_mut()
            .receive(&w, Message::Loaded(Ok(report_data())));
        w.set_analyze_hovers(true);

        let mut draft = Event::Draft {
            allies: Team::default(),
            enemies: [None, None, Some("2".into()), None, None],
            hovers: Default::default(),
            assigned: [std::array::from_fn(Some); 2],
            bans: vec![],
            live: league::Live {
                cells: [std::array::from_fn(|i| Some(i as i64)); 2],
                local: Some(2),
                next: Some(1),
                local_hover: Some("2".into()),
                local_pick_action: Some(14),
                local_picking: false,
                ..Default::default()
            },
        };
        if let Event::Draft { live, .. } = &mut draft {
            live.local_hover = Some("1".into());
        }
        board.borrow_mut().receive(&w, Message::League(draft.clone()));
        // Hovering directly in League shows on the local card without affecting scoring or showing Lock in.
        assert!(w.get_can_hover());
        assert!(!w.get_lock_in_visible());
        assert!(board.borrow().teams[0][2].is_none());
        let local_card = w.get_allies().row_data(2).unwrap();
        assert_eq!(local_card.key, "1");
        assert!(local_card.hovering && local_card.local_hover);

        if let Event::Draft { live, .. } = &mut draft {
            live.local_hover = None;
        }
        board.borrow_mut().receive(&w, Message::League(draft.clone()));
        w.set_filter(2);
        board.borrow_mut().render(&w);
        let baseline_teams = board.borrow().teams.clone();
        let baseline_rate = w.get_ally_rate();
        let baseline_winrate = w.get_ally_winrate();
        let baseline_rows: Vec<_> = w
            .get_rows()
            .iter()
            .map(|r| (r.key, r.slot, r.rate))
            .collect();
        assert!(!baseline_rows.is_empty());
        assert_eq!(baseline_rows[0].0, "1");

        // Right-click in live mode opens the preview report without sending a hover command.
        click_button(&w, &screen, 350., 260., platform::PointerEventButton::Right);
        assert!(w.get_report_open());
        assert_eq!(w.get_trial_pick().key, "1");
        assert!(cmd_rx.try_recv().is_err());
        w.invoke_close_reports();

        // Left-click on Opponent tab opens preview instead of hovering locally.
        if let Event::Draft { enemies, .. } = &mut draft {
            enemies[2] = None;
        }
        board.borrow_mut().receive(&w, Message::League(draft.clone()));
        w.set_opponent(true);
        w.set_filter(-1);
        board.borrow_mut().render(&w);
        assert!(w.get_rows().row_count() > 0);
        click_at(&w, &screen, 350., 260.);
        assert!(w.get_report_open());
        assert!(!w.get_lock_in_visible());
        assert!(cmd_rx.try_recv().is_err());
        w.invoke_close_reports();
        if let Event::Draft { enemies, .. } = &mut draft {
            enemies[2] = Some("2".into());
        }
        board.borrow_mut().receive(&w, Message::League(draft.clone()));
        w.set_opponent(false);
        w.set_filter(2);
        board.borrow_mut().render(&w);

        // Left-click hovers in both the app and League client and reveals the Lock in bar.
        click_at(&w, &screen, 350., 260.);
        assert!(!w.get_report_open());
        assert_eq!(
            cmd_rx.try_recv().unwrap(),
            league::Command::Hover {
                action_id: 14,
                champion_id: 1,
            }
        );
        assert!(w.get_lock_in_visible());
        assert!(!w.get_lock_in_enabled());
        let card = w.get_allies().row_data(2).unwrap();
        assert_eq!(card.key, "1");
        assert!(card.hovering && card.local_hover);
        assert_eq!(board.borrow().teams, baseline_teams);
        assert_eq!(w.get_ally_rate(), baseline_rate);
        assert_eq!(w.get_ally_winrate(), baseline_winrate);
        assert_eq!(
            w.get_rows()
                .iter()
                .map(|r| (r.key, r.slot, r.rate))
                .collect::<Vec<_>>(),
            baseline_rows
        );

        // When it becomes the local player's pick turn, Lock in becomes enabled on the hovered card.
        if let Event::Draft { live, .. } = &mut draft {
            live.local_hover = Some("1".into());
            live.local_picking = true;
            live.next = Some(2);
        }
        board.borrow_mut().receive(&w, Message::League(draft.clone()));
        assert!(w.get_lock_in_visible() && w.get_lock_in_enabled());
        click_at(&w, &screen, 81., 410.);
        assert_eq!(
            cmd_rx.try_recv().unwrap(),
            league::Command::LockIn {
                action_id: 14,
                champion_id: 1,
            }
        );
        assert!(w.get_lock_in_busy() && !w.get_lock_in_enabled());

        // A failed lock-in re-enables the button and reports the error.
        board.borrow_mut().receive(
            &w,
            Message::LeagueAction(league::ActionResult {
                command: league::Command::LockIn {
                    action_id: 14,
                    champion_id: 1,
                },
                ok: false,
            }),
        );
        assert!(!w.get_lock_in_busy() && w.get_lock_in_enabled());
        assert!(w.get_notice().contains("Could not lock in"));

        // Confirming the lock in LCU hides Lock in and includes the pick in draft calculations.
        if let Event::Draft { allies, live, .. } = &mut draft {
            allies[2] = Some("1".into());
            live.local_hover = None;
            live.local_pick_action = None;
            live.local_picking = false;
        }
        board.borrow_mut().receive(&w, Message::League(draft));
        assert!(!w.get_can_hover());
        assert!(!w.get_lock_in_visible());
        assert_eq!(w.get_selected_row(), -1);
        assert_eq!(board.borrow().teams[0][2].as_deref(), Some("1"));
        assert!(!w.get_allies().row_data(2).unwrap().hovering);
        assert_ne!(w.get_ally_rate(), baseline_rate);
    }

    #[test]
    fn live_hover_syncs_draft_table_highlight_and_scrolls_to_bottom_pick() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let mut champs = serde_json::Map::new();
        for i in 1..=30 {
            let wins = 55000 - i * 300;
            champs.insert(
                i.to_string(),
                serde_json::json!({
                    "id": format!("Champ{i}"),
                    "name": format!("Champ {i}"),
                    "statsByRole": {
                        "2": { "games": 100000, "wins": wins }
                    }
                }),
            );
        }
        let raw = serde_json::to_vec(&serde_json::json!({
            "version": "16.1",
            "championData": champs
        }))
        .unwrap();
        let dataset = || draft::Dataset::parse(&raw).unwrap();
        let data = Data {
            current: dataset(),
            history: dataset(),
            cached: false,
        };
        let mut board = Board::default();
        board.receive(&w, Message::Loaded(Ok(data)));
        let draw = || {
            platform::update_timers_and_animations();
            screen.draw_if_needed(|renderer| {
                renderer.render(&mut vec![Rgb8Pixel::default(); 980 * 635], 980);
            });
        };
        let mut draft = Event::Draft {
            allies: Team::default(),
            enemies: Team::default(),
            hovers: Default::default(),
            assigned: [std::array::from_fn(Some); 2],
            bans: vec![],
            live: league::Live {
                cells: [std::array::from_fn(|i| Some(i as i64)); 2],
                local: Some(2),
                next: Some(2),
                local_pick_action: Some(14),
                local_picking: true,
                ..Default::default()
            },
        };
        board.receive(&w, Message::League(draft.clone()));
        draw();
        assert_eq!(w.get_rows().row_count(), 30);
        assert_eq!(w.get_selected_row(), -1);

        // Hovering a middle-table champion centers it vertically in the viewport.
        if let Event::Draft { live, .. } = &mut draft {
            live.local_hover = Some("16".into());
        }
        board.receive(&w, Message::League(draft.clone()));
        draw();
        let mid_idx = w
            .get_rows()
            .iter()
            .position(|r| r.key == "16")
            .unwrap() as i32;
        assert_eq!(w.get_selected_row(), mid_idx);
        let row_center_in_view = mid_idx as f32 * 68.0 + 34.0 + w.get_draft_scroll_y();
        let view_mid = w.get_draft_viewport_height() / 2.0;
        assert!(
            (row_center_in_view - view_mid).abs() <= 1.0,
            "expected row {mid_idx} centered at {view_mid}, got {row_center_in_view}"
        );

        // Hovering a champion way down at the bottom of the draft table in League scrolls & highlights it.
        if let Event::Draft { live, .. } = &mut draft {
            live.local_hover = Some("28".into());
        }
        board.receive(&w, Message::League(draft.clone()));
        draw();
        let bottom_idx = w
            .get_rows()
            .iter()
            .position(|r| r.key == "28")
            .unwrap() as i32;
        assert!(bottom_idx >= 25);
        assert_eq!(w.get_selected_row(), bottom_idx);
        assert!(
            w.get_draft_scroll_y() < -500.0,
            "expected list to scroll down to row {bottom_idx}, got content-y = {}",
            w.get_draft_scroll_y()
        );

        // Switching hover to the top champion scrolls back up and highlights row 0.
        if let Event::Draft { live, .. } = &mut draft {
            live.local_hover = Some("1".into());
        }
        board.receive(&w, Message::League(draft));
        draw();
        assert_eq!(w.get_selected_row(), 0);
        assert_eq!(w.get_draft_scroll_y(), 0.0);
    }

    #[test]
    #[ignore = "requires published datasets in native/target"]
    fn live_prediction_swaps_and_overrides_keep_session_owners() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let mut board = Board::default();
        board.receive(&w, Message::Loaded(Ok(fixture_data())));
        // The empty Mid player keeps their icon even when an unassigned Zed
        // scores as Mid. Neither card may move to the other's session position.
        let mut partial = shuffled_event();
        if let Event::Draft { enemies, .. } = &mut partial {
            enemies[0] = Some("238".into());
            enemies[1] = None;
        }
        board.receive(&w, Message::League(partial));
        assert_eq!(board.teams[1][2].as_deref(), Some("238"));
        assert_eq!(board.live_order[1].0[2], 2);
        let empty = w.get_enemies().row_data(board.live_order[1].0[4]).unwrap();
        assert!(empty.key.is_empty());
        assert_eq!(empty.hint_role, 2);
        let mut event = shuffled_event();
        let owners = || {
            w.get_enemy_order()
                .iter()
                .map(|r| {
                    w.get_enemies()
                        .row_data(r as usize)
                        .unwrap()
                        .key
                        .to_string()
                })
                .collect::<Vec<_>>()
        };
        let rows = || {
            w.get_rows()
                .iter()
                .map(|r| (r.key, r.slot, r.tier, r.rate))
                .collect::<Vec<_>>()
        };
        board.receive(&w, Message::League(event.clone()));
        let before = (board.teams.clone(), w.get_ally_winrate(), rows());
        assert!(!before.2.is_empty());
        assert_eq!(owners(), ["122", "", "254", "", ""]);
        if let Event::Draft { live, .. } = &mut event {
            live.cells[1].swap(0, 2);
            live.slots[1].swap(0, 2);
        }
        board.receive(&w, Message::League(event.clone()));
        assert_eq!(owners(), ["254", "", "122", "", ""]);
        assert_eq!((board.teams.clone(), w.get_ally_winrate(), rows()), before);
        if let Event::Draft { enemies, .. } = &mut event {
            enemies.swap(0, 1);
        }
        board.receive(&w, Message::League(event));
        assert_eq!(owners(), ["122", "", "254", "", ""]);
        let [a, _, b, _, _] = board.live_order[1].0;
        board.move_slot(&w, 1, a, b);
        assert_eq!(owners(), ["122", "", "254", "", ""]);
        assert_eq!(board.teams[1][b].as_deref(), Some("122"));
        assert_eq!(board.teams[1][a].as_deref(), Some("254"));
        for role in 0..5 {
            assert_eq!(
                board.live_order[1].0[board.live_order[1].position(role)],
                role
            );
        }
    }

    #[test]
    fn weekly_offer_imports_only_confirmed_new_role_pairs() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let mut board = Board::default();
        board.prefs.toggle("103", 2);
        board.receive(&w, Message::League(select_event(Some(2))));
        let grid = || {
            Message::GridFavorites(vec![
                ("103".into(), 2),
                ("103".into(), 0),
                ("111".into(), 4),
                ("111".into(), 4),
                ("111".into(), 5),
            ])
        };
        board.receive(&w, Message::GridFavorites(vec![("103".into(), 2)]));
        assert!(!board.offer_import(&w, 100));
        assert_eq!(board.prefs.last_favorites_offer_utc, None);
        board.receive(&w, grid());
        assert_eq!(w.get_import_count(), 2);
        assert!(board.offer_import(&w, 100));
        click_at(&w, &screen, 750., 610.);
        assert!(!w.get_offer_import());
        assert!(!board.prefs.pool[0].contains("103"));
        assert_eq!(w.get_import_count(), 2);
        board.receive(&w, Message::League(Event::Lobby));
        board.receive(&w, grid());
        assert_eq!(w.get_import_count(), 0);
        board.receive(&w, Message::League(select_event(None)));
        board.receive(&w, grid());
        assert!(!board.offer_import(&w, 101));
        assert_eq!(w.get_import_count(), 2);
        assert!(board.offer_import(&w, 604900));
        let board = Rc::new(RefCell::new(board));
        let state = board.clone();
        let weak = w.as_weak();
        w.on_import_favorites(move || state.borrow_mut().import_favorites(&weak.unwrap()));
        click_at(&w, &screen, 650., 610.);
        assert_eq!(w.get_imported_count(), 2);
        assert_eq!(w.get_import_count(), 0);
        assert!(!w.get_offer_import());
        let mut board = board.borrow_mut();
        assert!(board.prefs.pool[0].contains("103") && board.prefs.pool[2].contains("103"));
        assert!(board.prefs.pool[4].contains("111"));
        board.prefs.disable_league_client_integration = true;
        board.receive(&w, Message::League(select_event(None)));
        board.receive(&w, Message::GridFavorites(vec![("238".into(), 2)]));
        assert_eq!(w.get_imported_count(), 0);
        assert_eq!(w.get_import_count(), 0);
        assert!(!w.get_live());
    }

    #[test]
    fn turns_swaps_dodges_and_reconnects_preserve_manual_positions() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let mut board = Board::default();
        w.set_manual_opponent(true);
        w.set_opponent(true);
        board.assign(&w, "103", 2);
        let manual = board.manual.clone();
        board.receive(&w, Message::League(select_event(None)));
        w.set_opponent(true);
        board.receive(&w, Message::League(select_event(Some(2))));
        assert!(!w.get_opponent());
        assert_eq!(w.get_filter(), 2);
        w.set_filter(4);
        let mut live = select_event(Some(2));
        if let Event::Draft { hovers, .. } = &mut live {
            hovers[0][0] = Some("86".into());
        }
        board.receive(&w, Message::League(live));
        assert_eq!(w.get_filter(), 4);
        let mut locked = select_event(None);
        if let Event::Draft { allies, .. } = &mut locked {
            allies[2] = Some("238".into());
            allies[4] = Some("111".into());
        }
        board.receive(&w, Message::League(locked.clone()));
        assert_eq!(w.get_filter(), -1);
        board.move_slot(&w, 0, 2, 4);
        assert_eq!(board.teams[0][4].as_deref(), Some("238"));
        assert_eq!(board.teams[0][2].as_deref(), Some("111"));
        if let Event::Draft { allies, .. } = &mut locked {
            allies.swap(2, 4);
        }
        board.receive(&w, Message::League(locked.clone()));
        assert_eq!(board.teams[0][4].as_deref(), Some("238"));
        for exit in [Event::Offline, Event::Lobby] {
            board.receive(&w, Message::League(exit));
            assert_eq!(board.teams, manual);
            assert_eq!(board.order[1].position(2), 0);
            assert!(w.get_opponent() && w.get_manual_opponent());
            assert_eq!(w.get_manual_position(), 1);
            assert_eq!(board.overrides, [Team::default(), Team::default()]);
            board.receive(&w, Message::League(locked.clone()));
            assert!(w.get_live());
            assert_eq!(board.teams[0][2].as_deref(), Some("111"));
        }
    }

    #[test]
    fn match_end_keeps_final_locks_in_display_order_without_hovers() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let mut board = Board::default();
        board.assign(&w, "103", 2);
        let manual = board.manual.clone();
        w.set_analyze_hovers(true);
        let mut draft = shuffled_event();
        if let Event::Draft { allies, hovers, .. } = &mut draft {
            allies[2] = Some("235".into());
            hovers[0][4] = Some("412".into());
        }
        board.receive(&w, Message::League(draft));
        board.move_slot(&w, 0, 2, 3);
        assert_eq!(board.teams[0][4].as_deref(), Some("412"));
        let order = board.live_order.each_ref().map(|o| o.0);
        board.receive(&w, Message::League(Event::Lobby));
        assert_eq!(board.manual, manual);
        board.receive(&w, Message::League(Event::InGame));
        assert_eq!(board.order.each_ref().map(|o| o.0), order);
        assert_eq!(board.manual[0][3].as_deref(), Some("235"));
        assert_eq!(board.manual[0].iter().flatten().count(), 1);
        assert_eq!(board.manual[1].iter().flatten().count(), 2);
        assert_eq!(board.displayed, board.manual);
        board.receive(&w, Message::League(Event::Offline));
        board.receive(&w, Message::League(Event::Lobby));
        assert_eq!(board.order.each_ref().map(|o| o.0), order);
        assert_eq!(board.manual[0][3].as_deref(), Some("235"));
        assert_eq!(board.manual[0].iter().flatten().count(), 1);
        assert_eq!(board.manual[1].iter().flatten().count(), 2);
        assert_eq!(board.displayed, board.manual);
        assert_eq!(w.get_manual_position(), 1);
        board.remove(&w, false, 3);
        board.receive(&w, Message::League(Event::Lobby));
        assert_eq!(board.manual[0], Team::default());
        board.reset(&w, None);
        assert_eq!(board.manual, [Team::default(), Team::default()]);
    }

    #[test]
    fn full_game_survives_a_later_dodge_and_stale_select_is_not_replayed() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let mut board = Board::default();
        let mut draft = shuffled_event();
        if let Event::Draft {
            allies, enemies, ..
        } = &mut draft
        {
            *allies = ["86", "64", "103", "22", "412"].map(|s| Some(s.into()));
            *enemies = ["122", "254", "238", "222", "89"].map(|s| Some(s.into()));
        }
        board.receive(&w, Message::League(draft));
        let final_teams = board.teams.clone();
        board.receive(&w, Message::League(Event::InGame));
        assert_eq!(board.teams, final_teams);
        assert_eq!(board.manual, final_teams);
        assert_eq!(w.get_manual_position(), -1);
        board.receive(&w, Message::League(Event::Lobby));
        assert_eq!(board.teams, final_teams);
        assert_eq!(w.get_manual_position(), -1);
        board.receive(&w, Message::League(shuffled_event()));
        board.receive(&w, Message::League(Event::Lobby));
        assert_eq!(board.teams, final_teams);
        board.last_select.as_mut().unwrap().ended -= std::time::Duration::from_secs(60);
        board.receive(&w, Message::League(Event::InGame));
        board.receive(&w, Message::League(Event::Lobby));
        assert_eq!(board.teams, final_teams);
    }

    fn fixture_data() -> Data {
        let load = |name| {
            draft::Dataset::parse(&std::fs::read(format!("target/{name}.json")).unwrap()).unwrap()
        };
        Data {
            current: load("current-patch"),
            history: load("30-days"),
            cached: false,
        }
    }

    #[test]
    #[ignore = "requires published datasets in native/target"]
    fn manual_pick_positions_use_scoring_roles() {
        use std::cell::Cell;
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let mut board = Board::default();
        board.receive(&w, Message::Loaded(Ok(fixture_data())));
        let snapshot = || {
            (
                w.get_ally_winrate(),
                w.get_rows()
                    .iter()
                    .map(|r| (r.key, r.slot, r.tier, r.winrate))
                    .collect::<Vec<_>>(),
            )
        };
        let initial = snapshot();
        board.toggle_hint(&w, 0, 2, 4);
        board.render(&w);
        assert_eq!(w.get_allies().row_data(2).unwrap().hint_role, 4);
        assert_eq!(snapshot(), initial);
        let click = |x, y| click_at(&w, &screen, x, y);
        click(40., 315.);
        assert_eq!(w.get_manual_position(), 1);
        assert_eq!(w.get_filter(), -1);
        click(40., 222.);
        for (position, key, role) in [(0, "103", 2), (1, "111", 4)] {
            assert_eq!(w.get_manual_position(), position);
            let row = w
                .get_rows()
                .iter()
                .find(|r| r.key == key && r.slot == role)
                .unwrap();
            w.set_pool_only(true);
            board.assign(&w, key, role);
            platform::update_timers_and_animations();
            assert!(!w.get_draft_search_focused());
            assert!(!w.get_pool_only());
            assert_eq!(w.get_ally_rate(), row.rate);
        }
        assert_eq!(board.manual_hints[0][2], None);
        assert_eq!(w.get_manual_position(), 2);
        assert!(w.get_rows().iter().all(|r| !matches!(r.slot, 2 | 4)));
        let action = Rc::new(Cell::new(None));
        let build = action.clone();
        w.on_stats(move |enemy, role| build.set(Some((enemy, role))));
        for (y, suffix) in [
            (249., "ahri/build-runes/middle"),
            (343., "nautilus/build-runes/support"),
        ] {
            click(30., y);
            let (enemy, role) = action.take().unwrap();
            assert!(board
                .pick_build(enemy, role as usize, "LoLTheory")
                .unwrap()
                .ends_with(suffix));
        }
        board.move_slot(&w, 0, 2, 4);
        assert_eq!(board.manual[0][4].as_deref(), Some("103"));
        assert_eq!(board.order[0].position(4), 0);
        assert!(board.unlocked.contains("111"));
        assert_eq!(board.manual[0][board.order[0].0[1]].as_deref(), Some("111"));
        board.move_slot(&w, 0, 4, 4);
        assert!(board.unlocked.contains("103"));
        assert_eq!(board.manual[0][2].as_deref(), Some("103"));
        assert_eq!(board.manual[0][4].as_deref(), Some("111"));
        assert!(!w.get_allies().row_data(2).unwrap().pinned);
        board.move_slot(&w, 0, 2, 2);
        assert!(w.get_allies().row_data(2).unwrap().pinned);
        let remove = action.clone();
        w.on_remove(move |enemy, role| remove.set(Some((enemy, role))));
        click(116., 196.);
        let (enemy, role) = action.take().unwrap();
        board.remove(&w, enemy, role as usize);
        assert_eq!(w.get_manual_position(), 0);
        assert_eq!(board.order[0].position(4), 1);
        assert!(w.get_rows().iter().any(|r| r.slot == 2 && r.key == "103"));
        assert!(w.get_rows().iter().all(|r| r.slot != 4 && r.key != "111"));
    }

    fn report_data() -> Data {
        let dataset = || {
            draft::Dataset::parse(
                br#"{"version":"16.1","championData":{
            "1":{"id":"Annie","name":"Annie","statsByRole":{"2":{"games":75000,"wins":37500,
                "matchup":{"2":{"2":{"games":2000,"wins":1200}}}}}},
            "2":{"id":"Olaf","name":"Olaf","statsByRole":{"2":{"games":10000,"wins":5000}}},
            "3":{"id":"Galio","name":"Galio","statsByRole":{}}
        }}"#,
            )
            .unwrap()
        };
        Data {
            current: dataset(),
            history: dataset(),
            cached: false,
        }
    }

    #[test]
    fn report_samples_and_links_follow_the_preview_perspective() {
        let mut board = Board::default();
        board.data = Some(report_data());
        board.teams[1][2] = Some("2".into());
        board.teams[0][4] = Some("3".into());
        let trial = board.pick(Some("1"), 2);
        let report = board.report(false, &trial, false, &trial);
        assert_eq!(report.base.kind, "Base");
        assert!(report.base.has_observed);
        let popular = report.insights.row_data(0).unwrap();
        assert_eq!(popular.title, "Popular pick");
        assert_eq!(popular.message, "75,000 games");
        assert_eq!(report.insights_good.row_count(), 2);
        assert_eq!(report.insights_bad.row_count(), 0);
        let pair = report
            .insights
            .iter()
            .find(|hint| hint.relation == "vs")
            .unwrap();
        let opponent = pair.pairs.row_data(0).unwrap().pick;
        assert_eq!(opponent.name, "Olaf");
        let sample = report.lines.row_data(0).unwrap().reading;
        assert_eq!(sample.kind, "Matchup");
        assert!(sample.has_observed);
        assert_eq!(sample.observed, "60.00%");
        assert_eq!(sample.adjusted, "55.00%");
        assert!(sample.risk_label.contains("Medium"));
        assert!(!sample.risk_label.contains("1000"));
        let missing = report.lines.row_data(1).unwrap().reading;
        assert_eq!(missing.kind, "Duo");
        assert!(!missing.has_observed);
        assert_eq!(missing.adjusted, "—");
        assert_eq!(missing.observed, "—");
        assert!(!report.metrics.row_data(2).unwrap().available);

        let linked = board.report(true, &opponent, false, &trial);
        let reverse = linked
            .lines
            .iter()
            .find(|line| line.second.key == "1")
            .unwrap()
            .reading;
        assert_eq!(reverse.observed, "40.00%");
        assert_eq!(reverse.adjusted, "45.00%");
        let data = board.data.as_ref().unwrap();
        let mut team = board.teams[0].clone();
        team[2] = Some("1".into());
        let scoring = board.prefs.scoring;
        scoring.analyze(
            &data.current,
            &data.history,
            &team,
            &board.teams[1],
            |row| {
                if matches!(row.factor, draft::Factor::Matchup(2, 2)) {
                    let flipped = reading(&row, "Olaf vs Annie", true, scoring);
                    assert_eq!(flipped.adjusted_wr, reverse.adjusted_wr);
                    assert_eq!(flipped.observed_wr, reverse.observed_wr);
                }
            },
        );
        board.prefs.scoring.ignore_champion_winrates = true;
        board.prefs.scoring.risk = 4;
        board.teams[0] = team;
        let actual = board.report(false, &trial, false, &Pick::default());
        assert!(actual.base.title.is_empty());
        assert_eq!(actual.metrics.row_count(), 3);
        assert_eq!(actual.insights.row_count(), 2);
        assert_eq!(actual.insights.row_data(0).unwrap().title, "Popular pick");
        assert_eq!(actual.insights.row_data(1).unwrap().relation, "vs");
        assert_eq!(actual.lines.row_data(0).unwrap().reading.adjusted, "58.00%");
        assert!(actual
            .lines
            .row_data(0)
            .unwrap()
            .reading
            .risk_label
            .contains("Very high"));
        assert_eq!(
            board
                .report(false, &trial, false, &trial)
                .metrics
                .row_count(),
            0
        );
    }

    #[test]
    fn live_reports_refresh_roles_and_dismiss_invalid_samples_and_trials() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let board = Rc::new(RefCell::new(Board::default()));
        setup_reports(&w, &board);
        board
            .borrow_mut()
            .receive(&w, Message::Loaded(Ok(report_data())));
        let mut event = select_event(None);
        if let Event::Draft { enemies, .. } = &mut event {
            enemies[2] = Some("2".into());
        }
        let update = |event: &Event| {
            board
                .borrow_mut()
                .receive(&w, Message::League(event.clone()))
        };
        update(&event);
        let opponent = board.borrow().pick(Some("2"), 2);
        w.invoke_inspect(true, opponent, false);
        w.invoke_decompose(w.get_report().base);
        if let Event::Draft { enemies, .. } = &mut event {
            enemies.swap(0, 2);
        }
        update(&event);
        assert!(!w.get_reading_open() && w.get_report_open());
        assert_eq!(w.get_report_pick().slot, 0);
        assert!(!w.get_report().base.has_observed);
        w.invoke_close_reports();
        let trial = board.borrow().pick(Some("1"), 2);
        w.invoke_inspect(false, trial, true);
        if let Event::Draft { allies, .. } = &mut event {
            allies[4] = Some("3".into());
        }
        update(&event);
        assert!(w.get_report_open());
        assert_eq!(w.get_report().lines.row_count(), 2);
        assert!(board.borrow().teams[0][2].is_none());
        if let Event::Draft { bans, .. } = &mut event {
            bans.push("1".into());
        }
        update(&event);
        assert!(!w.get_report_open());
    }

    #[test]
    fn hover_numbers_use_compact_precision_without_rounding_thresholds() {
        let mut board = Board::default();
        let hints = board.hover_hints(75_000., 0.5098, &[]);
        let popular = hints.row_data(0).unwrap();
        assert_eq!(popular.title, "Popular pick");
        assert_eq!(popular.message, "75,000 games");
        assert_eq!(hints.row_count(), 1);
        assert_eq!(metric("Base strength", 0.5098, true).rate, "50.98%");
        for rate in [0.509999999, 0.490000001] {
            assert_eq!(board.hover_hints(25_000., rate, &[]).row_count(), 0);
        }
        for (rate, label, msg) in [
            (0.51, "Strong overall", "51.0% winrate"),
            (0.49, "Weak overall", "49.0% winrate"),
        ] {
            let hint = board.hover_hints(25_000., rate, &[]).row_data(0).unwrap();
            assert_eq!(hint.title, label);
            assert_eq!(hint.message, msg);
        }
        let low = board.hover_hints(999., 0.5, &[]).row_data(0).unwrap();
        assert_eq!(low.title, "Unpopular pick");
        assert_eq!(low.message, "999 games");
        assert_eq!(low.direction, -1);
        assert_eq!(board.hover_hints(0., 0.5, &[]).row_count(), 0);
        board.prefs.scoring.ignore_champion_winrates = true;
        assert_eq!(board.hover_hints(10_000., 0.52, &[]).row_count(), 0);
        assert_eq!(board.hover_hints(25_000., 0.52, &[]).row_count(), 0);
        assert_eq!(
            board
                .hover_hints(1_234_567., 0.52, &[])
                .row_data(0)
                .unwrap()
                .message,
            "1,234,567 games"
        );
    }

    #[test]
    fn hover_pairs_keep_portraits_and_signed_effects_together() {
        let line = |name: &str, relation: &str, rate, width| {
            (
                rate,
                Detail {
                    second: Pick {
                        key: name.into(),
                        name: name.into(),
                        icon: ui::Portrait {
                            w: width,
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                    relation: relation.into(),
                    reading: ui::Reading {
                        has_observed: true,
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )
        };
        let lines = [
            line("Ahri", "vs", 0.509999999, 48),
            line("Zed", "vs", 0.49, 48),
            line("Vi", "vs", 0.48, 48),
            line("Lee Sin", "vs", 0.48, 0),
            line("Leona", "vs", 0.46, 48),
            line("Miss Fortune", "+", 0.51, 0),
            line("Ashe", "+", 0.490000001, 0),
        ];
        let mut board = Board::default();
        board.prefs.scoring.ignore_champion_winrates = true;
        let hints = board.hover_hints(25_000., 0.5, &lines);
        assert_eq!(hints.row_count(), 2);
        let strong = hints.row_data(0).unwrap();
        assert_eq!(strong.title, "Strong with");
        let ally = strong.pairs.row_data(0).unwrap();
        assert_eq!(ally.name, "Miss Fortune");
        assert_eq!(strong.relation, "+");
        assert_eq!(ally.pick.key, "Miss Fortune");
        assert_eq!(ally.effect, "+1.0%");
        let weak = hints.row_data(1).unwrap();
        assert_eq!(weak.title, "Weak against");
        let pairs: Vec<_> = weak.pairs.iter().collect();
        assert_eq!(pairs.len(), 3);
        assert_eq!(pairs[0].name, "Leona");
        assert_eq!(weak.relation, "vs");
        assert_eq!(pairs[0].effect, "-4.0%");
        assert_eq!(pairs[1].name, "Vi");
        assert_eq!(pairs[1].icon.w, 48);
        assert_eq!(pairs[2].name, "Lee Sin");
        assert_eq!(pairs[2].icon.w, 0);
    }

    #[test]
    fn analysis_insights_show_good_and_bad_solo_lane_matchups_in_plain_language() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let dataset = draft::Dataset::parse(
            br#"{"version":"16.1","championData":{
            "1":{"id":"Shen","name":"Shen","statsByRole":{"0":{"games":10000,"wins":5000,
                "matchup":{"0":{"2":{"games":2000,"wins":1200}}}}}},
            "2":{"id":"Chogath","name":"Cho'Gath","statsByRole":{"0":{"games":10000,"wins":5000}}},
            "3":{"id":"Annie","name":"Annie","statsByRole":{"2":{"games":10000,"wins":5000,
                "matchup":{"2":{"4":{"games":2000,"wins":800}}}}}},
            "4":{"id":"Syndra","name":"Syndra","statsByRole":{"2":{"games":10000,"wins":5000}}},
            "5":{"id":"Kalista","name":"Kalista","statsByRole":{"3":{"games":152783,"wins":76391,
                "synergy":{"4":{"6":{"games":2000,"wins":1200}}}}}},
            "6":{"id":"Sona","name":"Sona","statsByRole":{"4":{"games":10000,"wins":5000}}}
        }}"#,
        )
        .unwrap();
        let history = draft::Dataset::parse(
            br#"{"version":"16.1","championData":{
            "1":{"id":"Shen","name":"Shen","statsByRole":{"0":{"games":10000,"wins":5000,
                "matchup":{"0":{"2":{"games":2000,"wins":1200}}}}}},
            "2":{"id":"Chogath","name":"Cho'Gath","statsByRole":{"0":{"games":10000,"wins":5000}}},
            "3":{"id":"Annie","name":"Annie","statsByRole":{"2":{"games":10000,"wins":5000,
                "matchup":{"2":{"4":{"games":2000,"wins":800}}}}}},
            "4":{"id":"Syndra","name":"Syndra","statsByRole":{"2":{"games":10000,"wins":5000}}},
            "5":{"id":"Kalista","name":"Kalista","statsByRole":{"3":{"games":152783,"wins":76391,
                "synergy":{"4":{"6":{"games":2000,"wins":1200}}}}}},
            "6":{"id":"Sona","name":"Sona","statsByRole":{"4":{"games":10000,"wins":5000}}}
        }}"#,
        )
        .unwrap();
        let mut board = Board::default();
        board.data = Some(Data {
            current: dataset,
            history,
            cached: false,
        });
        board.manual[0][0] = Some("1".into());
        board.manual[1][0] = Some("2".into());
        board.manual[0][2] = Some("3".into());
        board.manual[1][2] = Some("4".into());
        board.manual[0][3] = Some("5".into());
        board.manual[0][4] = Some("6".into());
        w.set_analysis(true);
        w.set_category(-1);
        board.render(&w);

        let good: Vec<_> = w.get_insights_good().iter().collect();
        let bad: Vec<_> = w.get_insights_bad().iter().collect();
        let top = good.iter().find(|i| i.title == "Top matchup").unwrap();
        assert!(top.has_pair);
        assert_eq!(top.first.name, "Shen");
        assert_eq!(top.second.name, "Cho'Gath");
        assert_eq!(top.headline, "holds a 55.00% winrate against");
        assert_eq!(top.direction, 1);

        let bot = good.iter().find(|i| i.title == "Ally bot duo").unwrap();
        assert!(!bot.has_pair);
        assert_eq!(bot.message, "Ally bot lane has strong synergy (55.0%)");

        let mid = bad.iter().find(|i| i.title == "Mid matchup").unwrap();
        assert!(mid.has_pair);
        assert_eq!(mid.first.name, "Annie");
        assert_eq!(mid.second.name, "Syndra");
        assert_eq!(mid.headline, "holds a 45.00% winrate against");
        assert_eq!(mid.direction, -1);
    }

    #[test]
    #[ignore = "requires published datasets in native/target"]
    fn linked_reports_keep_the_preview_and_draft_focus() {
        use slint::platform::{Key, WindowEvent};
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(980, 635));
        let board = Rc::new(RefCell::new(Board::default()));
        setup_reports(&w, &board);
        w.set_filter(2);
        w.set_query("ahri".into());
        board.borrow_mut().manual[1][2] = Some("238".into());
        board.borrow_mut().manual[0][4] = Some("111".into());
        board
            .borrow_mut()
            .receive(&w, Message::Loaded(Ok(fixture_data())));
        let original = board.borrow().teams.clone();
        let row = w.get_rows().row_data(0).unwrap();
        assert_eq!(row.key, "103");
        assert!(board.borrow().hints(false, &row).row_count() > 0);
        let click = |x, y| click_at(&w, &screen, x, y);
        let escape = || {
            w.window().dispatch_event(WindowEvent::KeyPressed {
                text: Key::Escape.into(),
            });
            w.window().dispatch_event(WindowEvent::KeyReleased {
                text: Key::Escape.into(),
            });
            platform::update_timers_and_animations();
        };
        w.set_selected_row(0);
        w.invoke_focus_search();
        click_button(&w, &screen, 350., 260., platform::PointerEventButton::Right);
        assert!(w.get_report_open() && !w.get_analysis());
        assert_eq!(w.get_trial_pick().key, "103");
        assert_eq!(w.get_report_pick().key, "103");
        let report = w.get_report();
        assert_eq!(report.lines.row_count(), 2);
        let matchup = report.lines.row_data(0).unwrap();
        assert_eq!(matchup.second.key, "238");
        assert_ne!(matchup.reading.observed, "—");
        assert_eq!(matchup.reading.adjusted, matchup.impact.rate);
        assert!(matchup.reading.has_observed);
        assert!(!matchup.reading.risk_label.is_empty());
        assert_eq!(
            report.insights.row_count(),
            board.borrow().hints(false, &row).row_count()
        );
        // Two-row previews are centered and show both interactions directly.
        let matchup_y = 400.;
        click(720., matchup_y);
        assert!(w.get_reading_open());
        escape();
        assert!(!w.get_reading_open() && w.get_report_open());
        click(240., matchup_y);
        assert_eq!(w.get_report_pick().key, "238");
        assert_eq!(w.get_report().lines.row_count(), 2);
        assert!(w
            .get_report()
            .lines
            .iter()
            .any(|line| line.second.key == "103"));
        escape();
        assert!(!w.get_report_open() && w.get_draft_search_focused());
        assert_eq!(w.get_selected_row(), 0);
        assert_eq!(w.get_filter(), 2);
        assert_eq!(w.get_query(), "ahri");
        assert_eq!(board.borrow().teams, original);
    }

    #[test]
    fn champion_search_keeps_chinese_characters_and_ascii_aliases() {
        assert_eq!(normalize(" 九尾·妖狐 "), "九尾妖狐");
        assert_eq!(normalize("Kai'Sa 虚空之女"), "kaisa虚空之女");
        assert_eq!(normalize("K'SANTE 123"), "ksante123");
    }

    #[test]
    #[ignore = "release benchmark; requires published datasets in native/target"]
    fn search_refresh() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let mut board = Board::default();
        board.manual[0][2] = Some("103".into());
        board.manual[1][2] = Some("238".into());
        board.receive(&w, Message::Loaded(Ok(fixture_data())));
        let mut times = Vec::new();
        for _ in 0..7 {
            let start = std::time::Instant::now();
            for _ in 0..20 {
                for query in ["k", "ka", "kay", "kayl", "kayle", ""] {
                    w.set_query(query.into());
                    board.render(&w);
                    assert!(w.get_rows().row_count() > 0);
                }
            }
            times.push(start.elapsed());
        }
        times.sort();
        eprintln!(
            "Median batch of 120 search model refreshes: {:?} ({:?} per refresh on average)",
            times[3],
            times[3] / 120
        );
    }

    #[test]
    #[ignore = "requires published datasets in native/target"]
    fn live_availability_filters_only_ranked_ally_rows() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen))).unwrap();
        let w = DraftWindow::new().unwrap();
        let mut board = Board::default();
        board.receive(&w, Message::Loaded(Ok(fixture_data())));
        let ranked = || {
            w.get_rows()
                .iter()
                .map(|r| (r.key, r.slot, r.rate, r.tier))
                .collect::<Vec<_>>()
        };
        let original = ranked();
        board.receive(
            &w,
            Message::League(Event::Draft {
                allies: Team::default(),
                enemies: Team::default(),
                hovers: Default::default(),
                assigned: [[None; 5]; 2],
                bans: vec![],
                live: Default::default(),
            }),
        );
        let first = &original[0];
        let playable = original.iter().find(|row| row.0 != first.0).unwrap();
        board.prefs.unavailable = settings::Unavailable::Hidden;
        board.receive(&w, Message::Pickable(HashSet::new()));
        assert_eq!(ranked(), original);
        board.receive(
            &w,
            Message::Pickable(HashSet::from([playable.0.to_string()])),
        );
        let expected: Vec<_> = original
            .iter()
            .filter(|row| row.0 == playable.0)
            .cloned()
            .collect();
        assert_eq!(ranked(), expected);
        board.prefs.unavailable = settings::Unavailable::InPlace;
        board.render(&w);
        assert_eq!(ranked(), original);
        assert!(w.get_rows().row_data(0).unwrap().unavailable);
        board.prefs.toggle(&first.0, first.1 as usize);
        board.prefs.favorites_first = true;
        board.prefs.unavailable = settings::Unavailable::Bottom;
        board.render(&w);
        assert_eq!(&ranked()[..expected.len()], expected.as_slice());
        assert_eq!(ranked()[expected.len()], *first);

        // Make rank, favorites and availability disagree within a single role.
        let favorite = original
            .iter()
            .rev()
            .find(|r| r.1 == first.1 && r.0 != playable.0)
            .unwrap();
        board.prefs.toggle(&favorite.0, favorite.1 as usize);
        if let Some(Event::Draft { bans, .. }) = &mut board.event {
            bans.push(first.0.to_string());
        }
        board.prefs.ban_placement = settings::Unavailable::Bottom;
        let mut placed = original.clone();
        placed.sort_by_key(|r| {
            (
                r.0 != playable.0,
                r.0 == first.0,
                r != first && r != favorite,
            )
        });
        board.render(&w);
        assert_eq!(ranked(), placed);
        w.set_sort_column(1);
        for descending in [false, true] {
            w.set_sort_descending(descending);
            board.render(&w);
            let mut by_role = placed.clone();
            by_role.sort_by_key(|r| if descending { -r.1 } else { r.1 });
            assert_eq!(ranked(), by_role);
        }
        w.set_sort_column(8);
        board.render(&w);
        assert_eq!(ranked()[0].2, first.2);
        w.set_sort_column(-1);
        board.render(&w);
        assert_eq!(ranked(), placed);

        w.set_sort_column(1);
        w.set_pool_only(true);
        board.render(&w);
        assert_eq!(ranked(), [favorite.clone(), first.clone()]);
        board.prefs.ban_placement = settings::Unavailable::Hidden;
        board.render(&w);
        assert_eq!(ranked(), [favorite.clone()]);
        board.prefs.unavailable = settings::Unavailable::Hidden;
        board.render(&w);
        assert!(ranked().is_empty());
        w.set_opponent(true);
        board.render(&w);
        let mut opponents = original.clone();
        opponents.retain(|r| r.0 != first.0);
        opponents.sort_by_key(|r| -r.1);
        assert_eq!(ranked(), opponents);
        w.set_query("Ahri".into());
        board.render(&w);
        opponents.retain(|r| r.0 == "103");
        assert!(!opponents.is_empty());
        assert_eq!(ranked(), opponents);
        w.set_query(SharedString::new());
        w.set_pool_only(false);
        w.set_sort_column(-1);
        board.prefs.ban_placement = settings::Unavailable::InPlace;
        board.render(&w);
        assert_eq!(ranked(), original);
        assert!(w.get_rows().iter().all(|row| !row.unavailable));
        board.prefs = Default::default();
        board.receive(&w, Message::League(Event::Lobby));
        assert!(board.pickable.is_none());
        assert_eq!(ranked(), original);
    }

    #[test]
    #[ignore = "requires published datasets in native/target"]
    fn overview_perspective_stays_canonical_across_entry_paths() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(1220, 790));
        let board = Rc::new(RefCell::new(Board::default()));
        setup_reports(&w, &board);
        board
            .borrow_mut()
            .receive(&w, Message::Loaded(Ok(fixture_data())));

        #[derive(Debug, PartialEq)]
        struct OverviewSnapshot {
            ally_rate: String,
            enemy_rate: String,
            ally_keys: Vec<String>,
            enemy_keys: Vec<String>,
            ally_summary: Vec<String>,
            ally_contrib: Vec<(String, String)>,
            enemy_contrib: Vec<(String, String)>,
            matchups: Vec<(String, String, String, String)>,
            good: Vec<(String, i32)>,
            bad: Vec<(String, i32)>,
            ally_curve: Vec<String>,
            enemy_curve: Vec<String>,
            dodge_state: i32,
            dodge_message: String,
        }

        let snapshot = |w: &DraftWindow| OverviewSnapshot {
            ally_rate: w.get_ally_rate().to_string(),
            enemy_rate: w.get_enemy_rate().to_string(),
            ally_keys: w.get_allies().iter().map(|p| p.key.to_string()).collect(),
            enemy_keys: w.get_enemies().iter().map(|p| p.key.to_string()).collect(),
            ally_summary: w
                .get_ally_summary()
                .iter()
                .map(|m| m.rate.to_string())
                .collect(),
            ally_contrib: w
                .get_ally_contributions()
                .iter()
                .map(|r| (r.pick.key.to_string(), r.total.to_string()))
                .collect(),
            enemy_contrib: w
                .get_enemy_contributions()
                .iter()
                .map(|r| (r.pick.key.to_string(), r.total.to_string()))
                .collect(),
            matchups: w
                .get_matchups()
                .iter()
                .map(|r| {
                    (
                        r.ally.key.to_string(),
                        r.opponent.key.to_string(),
                        r.ally_rate.to_string(),
                        r.opponent_rate.to_string(),
                    )
                })
                .collect(),
            good: w
                .get_insights_good()
                .iter()
                .map(|i| (i.title.to_string(), i.direction))
                .collect(),
            bad: w
                .get_insights_bad()
                .iter()
                .map(|i| (i.title.to_string(), i.direction))
                .collect(),
            ally_curve: w
                .get_ally_curve()
                .iter()
                .map(|p| p.label.to_string())
                .collect(),
            enemy_curve: w
                .get_enemy_curve()
                .iter()
                .map(|p| p.label.to_string())
                .collect(),
            dodge_state: w.get_dodge_state(),
            dodge_message: w.get_dodge_message().to_string(),
        };

        // 1. Ahri vs Zed must stay 51.17% / 48.83% regardless of entry side.
        {
            let mut b = board.borrow_mut();
            b.manual[0][2] = Some("103".into());
            b.manual[1][2] = Some("238".into());
            w.set_opponent(false);
            w.set_analysis(true);
            w.set_category(-1);
            b.render(&w);
        }
        let ahri_from_ally = snapshot(&w);
        assert_eq!(ahri_from_ally.ally_rate, "51.17");
        assert_eq!(ahri_from_ally.enemy_rate, "48.83");
        assert_eq!(ahri_from_ally.ally_summary[3], "51.17%");
        {
            let mut b = board.borrow_mut();
            w.set_opponent(true);
            w.set_analysis(true);
            w.set_category(-1);
            b.render(&w);
        }
        assert_eq!(snapshot(&w), ahri_from_ally);

        // A previous trial must not leak into Overview or its linked reports.
        w.set_analysis(false);
        let trial = board.borrow().pick(Some("222"), 3);
        w.invoke_inspect(true, trial, true);
        assert!(w.get_report_open() && w.get_trial_enemy());
        assert_eq!(w.get_trial_pick().key, "222");
        w.invoke_close_reports();
        w.set_analysis(true);
        w.set_query("jin".into());
        w.set_filter(3);
        w.set_expanded_matchups(true);
        board.borrow_mut().render(&w);
        w.invoke_sort_overview(4, 3);
        w.invoke_inspect(true, w.get_matchups().row_data(0).unwrap().opponent, false);
        assert!(w.get_report_open() && w.get_trial_pick().key.is_empty());
        w.invoke_close_reports();
        assert!(w.get_opponent() && w.get_expanded_matchups());
        assert_eq!(w.get_query(), "jin");
        assert_eq!(w.get_filter(), 3);
        assert_eq!(w.get_overview_sort_col().row_data(4), Some(3));
        assert_eq!(snapshot(&w), ahri_from_ally);
        w.invoke_sort_overview(4, 3);
        w.invoke_sort_overview(4, 3);
        w.set_expanded_matchups(false);

        // 2. Full fixture: Garen/LeeSin/Ahri/Ashe/Thresh vs Darius/Vi/Zed/Jinx/Leona.
        let full_allies = ["86", "64", "103", "22", "412"];
        let full_enemies = ["122", "254", "238", "222", "89"];
        {
            let mut b = board.borrow_mut();
            b.reset(&w, None);
            b.manual = [
                full_allies.map(|k| Some(k.into())),
                full_enemies.map(|k| Some(k.into())),
            ];
            w.set_manual_opponent(false);
            w.set_opponent(false);
            w.set_analysis(true);
            w.set_category(-1);
            b.render(&w);
        }
        let canonical = snapshot(&w);
        assert_eq!(canonical.ally_rate, "45.89");
        assert_eq!(canonical.enemy_rate, "54.11");
        assert_eq!(canonical.ally_summary[3], "45.89%");
        assert_eq!(canonical.ally_contrib[0].0, "86");
        assert_eq!(canonical.enemy_contrib[0].0, "122");
        assert_eq!(canonical.matchups[0].0, "86");
        assert_eq!(canonical.matchups[0].1, "122");

        assert_eq!(
            w.get_ally_summary()
                .iter()
                .map(|m| m.jump_target)
                .collect::<Vec<_>>(),
            [1, 2, 3, 0]
        );
        assert_eq!(w.get_ally_duo_footer().rate, canonical.ally_summary[2]);
        assert_eq!(w.get_ally_champ_footer().rate, canonical.ally_summary[0]);
        assert_eq!(w.get_ally_contrib_footer().duo, canonical.ally_summary[2]);
        let top = w
            .get_insights_bad()
            .iter()
            .find(|i| i.title == "Top matchup")
            .unwrap();
        assert_eq!(
            (top.first.key.as_str(), top.second.key.as_str()),
            ("86", "122")
        );
        assert_eq!(top.headline, "holds a 47.35% winrate against");
        assert!(!canonical
            .bad
            .iter()
            .any(|(title, _)| title == "Difficult draft"));
        let lane_footer = w.get_matchup_footer().ally_rate;
        w.invoke_sort_overview(0, 5);
        assert!(w
            .get_ally_contributions()
            .iter()
            .map(|r| r.total_wr)
            .is_sorted_by(|a, b| a >= b));
        assert_eq!(snapshot(&w).enemy_contrib, canonical.enemy_contrib);
        w.invoke_sort_overview(0, 5);
        assert!(w
            .get_ally_contributions()
            .iter()
            .map(|r| r.total_wr)
            .is_sorted());
        w.invoke_sort_overview(0, 5);
        assert_eq!(snapshot(&w), canonical);

        screen.set_size(PhysicalSize::new(980, 635));
        let press = |key: platform::Key| {
            let text: SharedString = key.into();
            w.window()
                .dispatch_event(platform::WindowEvent::KeyPressed { text: text.clone() });
            w.window()
                .dispatch_event(platform::WindowEvent::KeyReleased { text });
        };
        let click = |x, y| click_at(&w, &screen, x, y);
        click(751., 484.);
        assert!(w.get_expanded_insights());
        press(platform::Key::Return);
        assert!(!w.get_expanded_insights());

        // Exercise the actual buttons on both rows, including the stacked enemy targets.
        for (column, x) in [255., 405., 560., 720.].into_iter().enumerate() {
            let mut ally_y = 0.;
            for y in [298., 404.] {
                click(x, y);
                let position = w.get_overview_scroll_y();
                assert!(position < -200., "metric {column} at {y}");
                assert!(
                    [
                        w.get_expanded_champions(),
                        w.get_expanded_matchups(),
                        w.get_expanded_duos(),
                        w.get_expanded_contributions()
                    ][column]
                );
                if y == 298. {
                    ally_y = position;
                } else if column == 1 {
                    assert_eq!(position, ally_y);
                } else {
                    assert!(position < ally_y, "opponent column {column}");
                }
                w.set_overview_scroll_y(0.);
                press(platform::Key::Return);
                assert_eq!(w.get_overview_scroll_y(), position);
                w.set_overview_scroll_y(0.);
            }
        }
        click(405., 298.);
        let position = w.get_overview_scroll_y();
        click(750., 194.);
        assert!(!w.get_expanded_matchups());
        assert_eq!(w.get_overview_scroll_y(), position);
        press(platform::Key::Return);
        assert!(w.get_expanded_matchups());
        assert_eq!(w.get_overview_scroll_y(), position);
        assert_eq!(w.get_matchups().row_count(), 5);
        click(270., 279.);
        assert_eq!(w.get_report_pick().key, "86");
        let report = w.get_report();
        w.invoke_decompose(report.lines.row_data(0).unwrap().reading);
        press(platform::Key::Escape);
        assert!(!w.get_reading_open() && w.get_report_open());
        press(platform::Key::Escape);
        assert!(!w.get_report_open() && w.get_analysis());
        assert_eq!(w.get_overview_scroll_y(), position);
        press(platform::Key::Return);
        assert!(!w.get_expanded_matchups(), "return focus to the disclosure");
        click(762., 279.);
        assert!(w.get_reading_open());
        press(platform::Key::Escape);
        assert_eq!(w.get_overview_scroll_y(), position);
        let weak = w.as_weak();
        let state = board.clone();
        w.on_refresh(move || state.borrow_mut().render(&weak.unwrap()));
        click(650., 194.);
        assert!(!w.get_head_to_head());
        assert_eq!(w.get_matchups().row_count(), 25);
        let all_total = w.get_matchup_footer().ally_rate;
        click(750., 194.);
        assert!(w.get_expanded_matchups());
        assert_eq!(w.get_overview_scroll_y(), position);
        assert_eq!(w.get_matchup_footer().ally_rate, all_total);
        click(570., 194.);
        assert!(w.get_head_to_head());
        assert_eq!(w.get_matchups().row_count(), 5);
        w.set_overview_scroll_y(0.);

        w.set_category(4);
        board.borrow_mut().render(&w);
        for (curve, team) in [
            (w.get_ally_curve(), full_allies),
            (w.get_enemy_curve(), full_enemies),
        ] {
            for point in curve.iter() {
                assert_eq!(
                    point
                        .roles
                        .iter()
                        .map(|row| row.pick.key.to_string())
                        .collect::<Vec<_>>(),
                    team
                );
                assert!(point.roles.iter().all(|row| row.effect.ends_with(" pp")));
            }
        }
        assert!(!w.get_scale_champions());
        assert!(w.get_scale_takeaway().contains("min"));
        click_at(&w, &screen, 315., 494.);
        assert_eq!(w.get_scale_bucket(), 0);
        press(platform::Key::RightArrow);
        assert_eq!(w.get_scale_bucket(), 1);
        w.window()
            .dispatch_event(platform::WindowEvent::PointerMoved {
                position: slint::LogicalPosition::new(735., 494.),
            });
        platform::update_timers_and_animations();
        assert_eq!(w.get_scale_bucket(), 1, "hover only previews");
        press(platform::Key::Return);
        assert_eq!(w.get_scale_bucket(), 4, "Enter keeps the hovered bucket");
        press(platform::Key::RightArrow);
        assert_eq!(w.get_scale_bucket(), 4);
        press(platform::Key::Home);
        assert_eq!(w.get_scale_bucket(), 0);
        press(platform::Key::End);
        assert_eq!(w.get_scale_bucket(), 4);
        press(platform::Key::LeftArrow);
        assert_eq!(w.get_scale_bucket(), 3);
        click_at(&w, &screen, 712., 340.);
        assert!(w.get_scale_champions());
        press(platform::Key::Return);
        assert!(!w.get_scale_champions());
        w.window()
            .dispatch_event(platform::WindowEvent::PointerExited);

        // 2a. Enter Overview from Opponent side.
        {
            let mut b = board.borrow_mut();
            w.set_manual_opponent(true);
            w.set_opponent(true);
            w.set_analysis(true);
            w.set_category(-1);
            b.render(&w);
        }
        assert_eq!(snapshot(&w), canonical);

        // 2b. Enter Overview automatically after the tenth pick on Opponent.
        {
            let mut b = board.borrow_mut();
            b.reset(&w, None);
            for (slot, key) in full_allies.iter().enumerate() {
                b.assign(&w, key, slot as i32);
            }
            for (slot, key) in full_enemies.iter().enumerate() {
                b.assign(&w, key, slot as i32);
            }
        }
        assert!(w.get_analysis() && w.get_category() == -1 && w.get_opponent());
        assert_eq!(snapshot(&w), canonical);

        // 2c. Enter Overview from an opponent-focused tab.
        {
            let mut b = board.borrow_mut();
            w.set_opponent(true);
            w.set_category(4);
            b.render(&w);
            assert_eq!(w.get_enemy_curve().row_count(), 5);
            w.set_category(-1);
            b.render(&w);
        }
        assert_eq!(snapshot(&w), canonical);

        // 2d. Inspecting champions from both teams opens the correct champion and rate.
        let ally_top = w.get_ally_contributions().row_data(0).unwrap();
        let enemy_top = w.get_enemy_contributions().row_data(0).unwrap();
        let (expected_garen, expected_darius) = {
            let b = board.borrow();
            let d = b.data.as_ref().unwrap();
            let s = b.prefs.scoring;
            (
                percent(
                    s.champion_summary(&d.current, &d.history, &b.teams[0], &b.teams[1], 0)
                        .unwrap()
                        .overall,
                ),
                percent(
                    s.champion_summary(&d.current, &d.history, &b.teams[1], &b.teams[0], 0)
                        .unwrap()
                        .overall,
                ),
            )
        };
        w.invoke_inspect(false, ally_top.pick.clone(), false);
        assert_eq!(w.get_report_pick().key, "86");
        assert_eq!(
            w.get_report().metrics.row_data(0).unwrap().rate,
            ally_top.base
        );
        assert_eq!(
            w.get_report().metrics.row_data(1).unwrap().rate,
            ally_top.matchup
        );
        assert_eq!(
            w.get_report().metrics.row_data(3).unwrap().rate,
            expected_garen
        );
        w.invoke_close_reports();
        w.invoke_inspect(true, enemy_top.pick.clone(), false);
        assert_eq!(w.get_report_pick().key, "122");
        assert_eq!(
            w.get_report().metrics.row_data(0).unwrap().rate,
            enemy_top.base
        );
        assert_eq!(
            w.get_report().metrics.row_data(1).unwrap().rate,
            enemy_top.matchup
        );
        assert_eq!(
            w.get_report().metrics.row_data(3).unwrap().rate,
            expected_darius
        );
        w.invoke_close_reports();

        // 2e. Head-to-head vs All must not change verdict or full-team summaries.
        {
            let mut b = board.borrow_mut();
            w.set_head_to_head(false);
            b.render(&w);
        }
        assert_eq!(w.get_matchups().row_count(), 25);
        assert_eq!(
            w.get_ally_summary()
                .iter()
                .map(|m| m.rate.to_string())
                .collect::<Vec<_>>(),
            canonical.ally_summary
        );
        assert_eq!(w.get_dodge_state(), canonical.dodge_state);
        assert_eq!(
            w.get_dodge_message().as_str(),
            canonical.dodge_message.as_str()
        );
        assert_ne!(lane_footer, w.get_matchup_footer().ally_rate);
        assert_eq!(w.get_matchup_footer().ally_rate, canonical.ally_summary[1]);
        w.invoke_sort_overview(4, 3);
        assert!(w
            .get_matchups()
            .iter()
            .filter(|r| r.has_sample)
            .map(|r| r.ally_wr)
            .is_sorted_by(|a, b| a >= b));
        w.set_ignore_winrates(true);
        let mut b = board.borrow_mut();
        b.prefs.scoring.ignore_champion_winrates = true;
        b.render(&w);
        let base = w.get_ally_summary().row_data(0).unwrap();
        assert_eq!(base.rate, "Off");
        w.set_expanded_champions(false);
        w.set_overview_scroll_y(0.);
        click(255., 298.);
        assert!(!w.get_expanded_champions());
        assert_eq!(w.get_overview_scroll_y(), 0.);
        assert!(!base.available && base.jump_target == -1);
        assert_eq!(w.get_ally_champions().row_count(), 0);
        assert_eq!(w.get_ally_duo_footer().rate, canonical.ally_summary[2]);
    }

    #[test]
    #[ignore = "exports offline PNGs using published datasets in native/target"]
    fn visual_baseline() {
        use std::{fs, path::Path, time::Instant};

        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        setup_header(&w);
        w.set_windows_desktop(true);
        let mut board = Board::default();
        w.set_show_advanced_winrates(board.prefs.show_advanced_winrates);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(1220, 790));
        let output = std::env::var_os("OXIDEDRAFT_VISUAL_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "target/visual/current".into());
        let review = std::env::var_os("OXIDEDRAFT_UI_REVIEW");
        let capture = |name: &str| {
            let analysis_only = review.as_deref() == Some(std::ffi::OsStr::new("analysis"));
            if analysis_only
                && !matches!(
                    name,
                    "analysis-overview-full"
                        | "analysis-contributions-sorted"
                        | "analysis-lanes"
                        | "analysis-champions"
                        | "analysis-opponent-duos"
                        | "analysis-scaling-champions"
                        | "analysis-scaling-full-35-plus"
                )
            {
                return;
            }
            if !analysis_only
                && review.is_some()
                && !matches!(
                    name,
                    "matchup"
                        | "champion-dialog"
                        | "champion-dialog-full"
                        | "champion-dialog-expanded"
                        | "settings"
                        | "analysis-overview-full"
                        | "analysis-scaling-champions"
                        | "hover-pairs"
                        | "winrate-dialog"
                        | "live"
                )
            {
                return;
            }
            use slint::platform::{PointerEventButton, WindowEvent};
            use std::io::{BufWriter, Write};

            // Jump via the metric cards after each resize: tables switch between stacked and paired.
            let jump = match name {
                "analysis-contributions-sorted" => Some((0.75, 298.)),
                "analysis-champions" => Some((0.25, 298.)),
                "analysis-opponent-duos" => Some((7. / 12., 404.)),
                "analysis-lanes" | "analysis-matchups-sorted" => Some((5. / 12., 404.)),
                _ => None,
            };
            for (width, height) in [
                (980, 635),
                (1220, 790),
                (1280, 720),
                (1366, 768),
                (1920, 1080),
                (2560, 1440),
            ] {
                if review.is_some() && width > 1220 {
                    continue;
                }
                let dir = output.join(format!("{width}x{height}"));
                fs::create_dir_all(&dir).unwrap();
                screen.set_size(PhysicalSize::new(width, height));
                let mut pixels = vec![Rgb8Pixel::default(); (width * height) as usize];
                let mut draw = || {
                    screen.request_redraw();
                    assert!(screen.draw_if_needed(|renderer| {
                        renderer.render(&mut pixels, width as usize);
                    }));
                };

                // Resolve bindings first, then capture and benchmark only the settled frame.
                if jump.is_some() {
                    w.set_overview_scroll_y(0.);
                }
                draw();
                if let Some((x, y)) = jump {
                    let position = slint::LogicalPosition::new(width as f32 * x, y);
                    let button = PointerEventButton::Left;
                    w.window()
                        .dispatch_event(WindowEvent::PointerMoved { position });
                    draw();
                    w.window()
                        .dispatch_event(WindowEvent::PointerPressed { position, button });
                    w.window()
                        .dispatch_event(WindowEvent::PointerReleased { position, button });
                    w.window().dispatch_event(WindowEvent::PointerExited);
                    draw();
                }
                if name == "hover" || name == "hover-pairs" {
                    w.window()
                        .dispatch_event(platform::WindowEvent::PointerMoved {
                            position: slint::LogicalPosition::new(width as f32 / 2., 260.),
                        });
                    draw();
                }
                // Allow the 2 s sidebar count-up to settle even at the first size.
                advance(2100);
                draw();
                if (width, height) == (1220, 790) {
                    let mut times = [std::time::Duration::ZERO; 7];
                    for time in &mut times {
                        let start = Instant::now();
                        draw();
                        *time = start.elapsed();
                    }
                    times.sort();
                    eprintln!("{name} 1220x790 median full redraw: {:?}", times[3]);
                }
                let rgb: Vec<_> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
                if name == "hover" || name == "hover-pairs" {
                    w.window()
                        .dispatch_event(platform::WindowEvent::PointerExited);
                }
                if jump.is_some() {
                    let y = w.get_overview_scroll_y();
                    let expanded = match name {
                        "analysis-contributions-sorted" => w.get_expanded_contributions(),
                        "analysis-champions" => w.get_expanded_champions(),
                        "analysis-opponent-duos" => w.get_expanded_duos(),
                        _ => w.get_expanded_matchups(),
                    };
                    // Paired compact panels may fit the tallest viewport without scrolling.
                    assert!(
                        expanded && -y >= w.get_overview_overflow().min(200.),
                        "{name} {width}x{height}: expanded={expanded}, scroll y={y}, overflow={}",
                        w.get_overview_overflow()
                    );
                    w.set_overview_scroll_y(0.);
                }
                let path = dir.join(format!("{name}.png"));
                let file = fs::File::create_new(&path)
                    .unwrap_or_else(|err| panic!("Cannot create {}: {err}", path.display()));
                let mut writer = BufWriter::new(file);
                image::write_buffer_with_format(
                    &mut writer,
                    &rgb,
                    width,
                    height,
                    image::ColorType::Rgb8,
                    image::ImageFormat::Png,
                )
                .unwrap();
                writer.flush().unwrap();
            }
        };
        board.receive(&w, Message::Loaded(Err("Offline fixture".into())));
        assert!(w.get_failed() && !w.get_ready());
        assert!(w.get_notice().contains("Offline fixture"));
        capture("no-data");
        w.set_failed(false);
        screen.set_size(PhysicalSize::new(1220, 790));
        let start = Instant::now();
        board.receive(&w, Message::Loaded(Ok(fixture_data())));
        header::refresh(&w, board.data.as_ref().unwrap(), header::capture_time());
        eprintln!("Fixture read, parse and first model: {:?}", start.elapsed());
        if let Some(icons) = data::read_portraits(|name, _| Some(Path::new("target").join(name))) {
            board.receive(&w, Message::Icons(icons));
        }
        eprintln!("{}, {} portraits", w.get_patch(), board.icons.len());
        for id in [
            "Garen", "LeeSin", "Ahri", "Ashe", "Thresh", "Darius", "Vi", "Zed", "Jinx", "Leona",
        ] {
            let path = format!("target/{id}.jpg");
            if !Path::new(&path).exists() {
                eprintln!("Missing optional art: {path}");
                continue;
            }
            board.art.insert(
                id.into(),
                Splash {
                    hovering: false,
                    image: None,
                },
            );
            let art = data::thumbnail(&fs::read(path).unwrap(), false).unwrap();
            board.receive(&w, Message::Splash(id.into(), false, Some(art)));
        }
        capture("empty");
        w.set_analysis(true);
        w.set_category(-1);
        board.render(&w);
        assert_eq!(w.get_dodge_title(), "No estimate yet");
        assert!(w.get_ally_summary().iter().all(|m| !m.available));
        assert_eq!(w.get_matchups().row_count(), 0);
        capture("analysis-empty");
        w.set_analysis(false);
        w.set_category(-1);
        w.set_filter(2);
        w.set_query("Ahri".into());
        board.render(&w);
        assert_eq!(w.get_rows().row_data(0).unwrap().key, "103");
        capture("search");
        clear_filters(&w);
        board.manual[0][2] = Some("103".into());
        board.render(&w);
        capture("ahri");
        w.set_analysis(true);
        w.set_category(-1);
        w.set_opponent(true);
        board.render(&w);
        assert_eq!(w.get_ally_contributions().row_count(), 1);
        assert_eq!(
            w.get_ally_contributions().row_data(0).unwrap().pick.key,
            "103"
        );
        assert_eq!(w.get_enemy_contributions().row_count(), 0);
        assert_eq!(w.get_matchups().row_count(), 0);
        capture("analysis-one-sided");
        w.set_opponent(false);
        w.set_category(-1);
        w.set_analysis(false);
        board.manual[1][2] = Some("238".into());
        board.render(&w);
        assert!(!w.get_team_full() && !w.get_draft_full());
        capture("matchup");
        w.set_filters_open(true);
        capture("filters");
        w.set_filters_open(false);
        let reports = Rc::new(RefCell::new(board));
        setup_reports(&w, &reports);
        capture("hover");
        let rows = w.get_rows();
        let paired = rows
            .iter()
            .find(|row| row.duo.direction != 0 || row.matchup.direction != 0)
            .expect("fixture should include a strong or weak interaction");
        assert!(w
            .invoke_load_hints(false, paired.clone())
            .iter()
            .any(|hint| hint.pairs.row_count() > 0));
        w.set_rows(model(vec![paired]));
        capture("hover-pairs");
        w.set_rows(rows);
        let candidate = w.get_rows().row_data(0).unwrap();
        w.invoke_inspect(false, candidate.pick, true);
        capture("champion-dialog");
        w.invoke_decompose(w.get_report().lines.row_data(0).unwrap().reading);
        capture("winrate-dialog");
        w.invoke_close_reports();
        let mut board = std::mem::take(&mut *reports.borrow_mut());
        w.set_selected_row(0);
        capture("selection");
        w.set_selected_row(-1);
        w.set_options_open(true);
        capture("options");
        w.set_options_open(false);
        w.set_analysis(true);
        w.set_category(-1);
        board.render(&w);
        capture("analysis-overview");
        w.set_expanded_insights(true);
        capture("analysis");
        w.set_expanded_insights(false);
        w.set_category(4);
        board.render(&w);
        capture("analysis-scaling");
        w.set_category(-1);
        w.set_analysis(false);
        w.set_settings_open(true);
        board.render(&w);
        capture("settings");
        w.set_settings_open(false);
        let live = Event::Draft {
            allies: board.manual[0].clone(),
            enemies: board.manual[1].clone(),
            hovers: [
                [None, None, None, None, Some("412".into())],
                Team::default(),
            ],
            assigned: [std::array::from_fn(Some); 2],
            bans: vec!["14".into()],
            live: Default::default(),
        };
        board.manual = [
            ["86", "64", "103", "22", "412"],
            ["122", "254", "238", "222", "89"],
        ]
        .map(|team| team.map(|key| Some(key.into())));
        board.render(&w);
        assert!(w.get_team_full() && w.get_draft_full());
        capture("full");
        w.set_analysis(true);
        w.set_category(-1);
        board.render(&w);
        assert_eq!(w.get_ally_summary().row_count(), 4);
        assert_eq!(w.get_ally_contributions().row_count(), 5);
        assert_eq!(w.get_enemy_contributions().row_count(), 5);
        assert_eq!(w.get_ally_champions().row_count(), 5);
        assert_eq!(w.get_enemy_champions().row_count(), 5);
        assert_eq!(w.get_matchups().row_count(), 5);
        assert_eq!(w.get_ally_duos().row_count(), 10);
        assert_eq!(w.get_enemy_duos().row_count(), 10);
        capture("analysis-overview-full");
        let icons = std::mem::take(&mut board.icons);
        let art = std::mem::take(&mut board.art);
        board.render(&w);
        let top = w.get_allies().row_data(0).unwrap();
        assert_eq!(top.name, "Garen");
        assert_eq!(top.art.size().width, 0);
        let lane = w.get_matchups().row_data(0).unwrap();
        assert_eq!((lane.ally.icon.w, lane.opponent.icon.w), (0, 0));
        assert_eq!(lane.ally_rate, "47.35%");
        capture("analysis-no-art");
        board.icons = icons;
        board.art = art;

        w.set_ignore_winrates(true);
        board.prefs.scoring.ignore_champion_winrates = true;
        board.render(&w);
        let base = w.get_ally_summary().row_data(0).unwrap();
        assert_eq!(base.rate, "Off");
        assert!(!base.available && base.jump_target == -1);
        assert_eq!(w.get_ally_champions().row_count(), 0);
        assert_eq!(w.get_enemy_champions().row_count(), 0);
        capture("analysis-overview-base-off");
        w.set_ignore_winrates(false);
        board.prefs.scoring.ignore_champion_winrates = false;
        board.render(&w);

        // Sort and report callbacks read the same board as the rendered Overview.
        *reports.borrow_mut() = board;
        w.invoke_sort_overview(0, 5);
        assert!(w
            .get_ally_contributions()
            .iter()
            .map(|r| r.total_wr)
            .is_sorted_by(|a, b| a >= b));
        assert_eq!(
            w.get_enemy_contributions().row_data(0).unwrap().pick.key,
            "122"
        );
        capture("analysis-contributions-sorted");
        let mut sort_times = [std::time::Duration::ZERO; 7];
        for elapsed in &mut sort_times {
            let start = Instant::now();
            for _ in 0..10 {
                for _ in 0..3 {
                    w.invoke_sort_overview(0, 5);
                }
            }
            *elapsed = start.elapsed() / 30;
        }
        sort_times.sort();
        eprintln!(
            "Full Overview sort model refresh (median of seven 30-sort batches): {:?}",
            sort_times[3]
        );
        w.invoke_sort_overview(0, 5);
        w.invoke_sort_overview(0, 5);
        let garen = w.get_ally_contributions().row_data(0).unwrap().pick;
        assert_eq!(garen.key, "86");
        w.invoke_inspect(false, garen, false);
        let report = w.get_report();
        assert_eq!(report.lines.row_count(), 9);
        assert!(report
            .insights
            .iter()
            .any(|hint| hint.pairs.iter().any(|p| p.pick.key == "122")));
        assert!((1..=4).contains(&report.highlights.row_count()));
        assert!(report
            .highlights
            .iter()
            .all(|line| line.reading.has_observed));
        capture("champion-dialog-full");
        let report_key = |text: SharedString| {
            w.window()
                .dispatch_event(platform::WindowEvent::KeyPressed { text: text.clone() });
            w.window()
                .dispatch_event(platform::WindowEvent::KeyReleased { text });
            platform::update_timers_and_animations();
        };
        report_key(" ".into());
        assert!(w.get_report_expanded());
        capture("champion-dialog-expanded");
        let escape = || {
            w.window()
                .dispatch_event(platform::WindowEvent::KeyPressed {
                    text: platform::Key::Escape.into(),
                });
            w.window()
                .dispatch_event(platform::WindowEvent::KeyReleased {
                    text: platform::Key::Escape.into(),
                });
            platform::update_timers_and_animations();
        };
        for _ in 0..report.lines.row_count() {
            report_key(platform::Key::DownArrow.into());
        }
        report_key(platform::Key::Return.into());
        assert_eq!(
            w.get_reading().title,
            report.lines.row_data(8).unwrap().reading.title
        );
        assert!(w.get_reading_open());
        escape();
        assert!(!w.get_reading_open() && w.get_report_open());
        assert_eq!(w.get_report_pick().key, "86");
        escape();
        assert!(!w.get_report_open() && w.get_analysis());
        assert_eq!(w.get_category(), -1);

        w.set_head_to_head(false);
        reports.borrow_mut().render(&w);
        assert_eq!(w.get_matchups().row_count(), 25);
        w.invoke_sort_overview(4, 3);
        assert!(w
            .get_matchups()
            .iter()
            .filter(|r| r.has_sample)
            .map(|r| r.ally_wr)
            .is_sorted_by(|a, b| a >= b));
        capture("analysis-matchups-sorted");
        w.invoke_sort_overview(4, 3);
        w.invoke_sort_overview(4, 3);
        let mut board = std::mem::take(&mut *reports.borrow_mut());
        w.set_head_to_head(true);
        w.set_category(-1);
        board.render(&w);
        assert_eq!(w.get_matchups().row_count(), 5);
        capture("analysis-lanes");
        capture("analysis-champions");
        w.set_opponent(true);
        board.render(&w);
        assert_eq!(w.get_ally_duos().row_count(), 10);
        assert_eq!(w.get_enemy_duos().row_count(), 10);
        capture("analysis-opponent-duos");
        w.set_expanded_insights(true);
        capture("analysis-insights");
        w.set_opponent(false);
        w.set_category(4);
        let previous_bucket = w.get_scale_bucket();
        w.set_scale_bucket(4);
        board.render(&w);
        assert_eq!(w.get_scale_bucket(), 4);
        for curve in [w.get_ally_curve(), w.get_enemy_curve()] {
            assert_eq!(curve.row_count(), 5);
            assert!(curve.row_data(4).unwrap().valid);
        }
        capture("analysis-scaling-full-35-plus");
        // Simulate one missing time sample in the presentation model only.
        let complete = w.get_ally_curve();
        let mut sparse: Vec<_> = complete.iter().collect();
        sparse[2].valid = false;
        sparse[2].label = "—".into();
        w.set_ally_curve(model(sparse));
        w.set_scale_bucket(2);
        capture("analysis-scaling-gap");
        w.set_ally_curve(complete);
        w.set_scale_bucket(4);
        w.set_scale_champions(true);
        capture("analysis-scaling-champions");
        w.set_scale_champions(false);
        w.set_scale_bucket(previous_bucket);
        w.set_category(-1);
        w.set_analysis(false);
        board.receive(&w, Message::League(live));
        let locked_art = board.art.remove("Thresh");
        if let Ok(bytes) = fs::read("target/Thresh.jpg") {
            let gray = data::thumbnail(&bytes, true).unwrap();
            assert!(gray.pixels().all(|p| p[0] == p[1] && p[1] == p[2]));
            board.art.insert(
                "Thresh".into(),
                Splash {
                    hovering: true,
                    image: None,
                },
            );
            board.receive(&w, Message::Splash("Thresh".into(), true, Some(gray)));
        }
        assert!(w.get_allies().row_data(4).unwrap().hovering);
        capture("live");
        board.prefs.unavailable = settings::Unavailable::InPlace;
        let playable = w.get_rows().row_data(1).unwrap().key.to_string();
        board.receive(&w, Message::Pickable(HashSet::from([playable])));
        assert!(w.get_rows().iter().any(|row| row.unavailable));
        capture("unavailable");
        board.receive(
            &w,
            Message::GridFavorites(vec![("103".into(), 2), ("111".into(), 4)]),
        );
        assert!(board.offer_import(&w, 100));
        capture("league-favorites-offer");
        board.import_favorites(&w);
        board.render(&w);
        capture("league-favorites-imported");

        // The headless fixture has no splash worker to replace hover art on lock.
        if let Some(art) = locked_art {
            board.art.insert("Thresh".into(), art);
        }
        let mut finished = select_event(None);
        if let Event::Draft {
            allies, enemies, ..
        } = &mut finished
        {
            *allies = board.manual[1].clone();
            *enemies = board.manual[0].clone();
        }
        board.receive(&w, Message::League(finished));
        let final_teams = board.teams.clone();
        let final_rate = w.get_ally_winrate();
        assert_ne!(board.manual, final_teams);
        board.receive(&w, Message::League(Event::InGame));
        board.receive(&w, Message::League(Event::Lobby));
        assert_eq!(board.manual, final_teams);
        assert!(w.get_draft_full());
        assert_eq!(w.get_ally_winrate(), final_rate);
        assert_eq!(w.get_rows().row_count(), 0);
        assert!(!w.get_live());
        w.set_analysis(true);
        w.set_category(-1);
        board.render(&w);
        let mid = w.get_matchups().row_data(2).unwrap();
        assert_eq!(
            (mid.ally.key.as_str(), mid.opponent.key.as_str()),
            ("238", "103")
        );
        capture("analysis-post-game");
        w.set_analysis(false);
        w.set_category(-1);
        board.remove(&w, false, 2);
        assert!(!w.get_draft_full());
        capture("post-game-edited");
        assert!(w
            .get_rows()
            .iter()
            .any(|row| row.key == "238" && row.slot == 2));
    }

    #[test]
    #[ignore = "requires published datasets in native/target"]
    fn draft_screen() {
        let screen = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        platform::set_platform(Box::new(Headless(screen.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        setup_header(&w);
        w.show().unwrap();
        screen.set_size(PhysicalSize::new(1220, 790));
        let mut board = Board::default();
        board.receive(&w, Message::Loaded(Ok(fixture_data())));
        if let Some(icons) =
            data::read_portraits(|name, _| Some(std::path::Path::new("target").join(name)))
        {
            board.receive(&w, Message::Icons(icons));
            assert!(board.icons.contains_key("Ahri"));
        }
        w.set_sort_column(8);
        w.set_sort_descending(false);
        board.render(&w);
        let rates: Vec<_> = w.get_rows().iter().map(|row| row.winrate).collect();
        assert!(rates.windows(2).all(|pair| pair[0] <= pair[1]));
        w.set_sort_column(2);
        w.set_sort_descending(false);
        board.render(&w);
        let names: Vec<_> = w
            .get_rows()
            .iter()
            .map(|row| row.pick.name.to_lowercase())
            .collect();
        assert!(names.windows(2).all(|pair| pair[0] <= pair[1]));
        w.set_sort_column(-1);
        board.render(&w);
        for query in ["wukong", "Monkey King", "齐天大圣", "齐天·大"] {
            w.set_query(query.into());
            board.render(&w);
            assert!(w.get_rows().row_count() > 0);
            assert!(w.get_rows().iter().all(|row| row.key == "62"));
        }
        w.set_query("不存在".into());
        board.render(&w);
        assert_eq!(w.get_rows().row_count(), 0);
        w.set_query("Ahri".into());
        w.set_filter(2);
        board.render(&w);
        let ahri = w.get_rows().row_data(0).unwrap();
        assert_eq!(ahri.key, "103");
        let scoring = board.prefs.scoring;
        board.prefs.scoring.min_games = u32::MAX;
        board.render(&w);
        assert_eq!(w.get_rows().row_count(), 0);
        board.prefs.scoring = scoring;
        board.render(&w);
        let restored = w.get_rows().row_data(0).unwrap();
        assert_eq!(restored.winrate, ahri.winrate);
        assert_eq!(restored.tier, ahri.tier);
        clear_filters(&w);
        let opponent_order = || {
            w.get_rows()
                .iter()
                .map(|row| (row.key, row.slot))
                .collect::<Vec<_>>()
        };
        w.set_opponent(true);
        board.render(&w);
        let before_favorites = opponent_order();
        w.set_opponent(false);
        board.prefs.toggle("103", 2);
        board.prefs.favorites_first = true;
        w.set_favorites_first(true);
        board.render(&w);
        assert_eq!(w.get_rows().row_data(0).unwrap().key, "103");

        w.set_pool_only(true);
        board.render(&w);
        assert_eq!(w.get_rows().row_count(), 1);
        let favorite = w.get_rows().row_data(0).unwrap();
        assert!(favorite.favorite);
        assert_eq!(favorite.rate, ahri.rate);
        assert_eq!(favorite.tier, ahri.tier);
        w.set_opponent(true);
        board.render(&w);
        assert!(w.get_rows().row_count() > 1);
        assert_eq!(opponent_order(), before_favorites);
        w.set_opponent(false);
        board.prefs.toggle("103", 2);
        board.render(&w);
        assert_eq!(w.get_rows().row_count(), 0);
        board.prefs.toggle("103", 2);
        board.render(&w);
        assert_eq!(w.get_rows().row_count(), 1);
        w.set_windows_desktop(true);
        w.set_settings_open(true);
        board.render(&w);
        let mut settings_pixels = vec![Rgb8Pixel::default(); 1220 * 790];
        assert!(screen.draw_if_needed(|renderer| {
            renderer.render(&mut settings_pixels, 1220);
        }));
        let rgb: Vec<u8> = settings_pixels
            .iter()
            .flat_map(|p| [p.r, p.g, p.b])
            .collect();
        std::fs::write("target/settings.rgb", rgb).unwrap();
        w.set_settings_open(false);
        board.manual[0][2] = Some("103".into());
        board.render(&w);
        assert_eq!(w.get_rows().row_count(), 0);
        assert_eq!(w.get_ally_rate(), ahri.rate);
        board.prefs = settings::Settings::default();
        w.set_pool_only(false);
        w.set_favorites_first(false);
        clear_filters(&w);
        board.render(&w);
        assert!(w.get_rows().iter().all(|r| r.slot != 2 && r.key != "103"));
        w.set_analysis(true);
        board.manual[0][0] = Some("86".into());
        board.manual[0][1] = Some("64".into());
        board.render(&w);
        board.move_slot(&w, 0, 2, 0);
        assert_eq!(board.manual[0][0].as_deref(), Some("103"));
        assert!(board.unlocked.contains("86"));
        assert_eq!(board.manual[0][board.order[0].0[0]].as_deref(), Some("86"));
        assert_eq!(w.get_allies().row_data(0).unwrap().key, "103");
        board.move_slot(&w, 0, 0, 2);
        board.manual[0][0] = None;
        board.manual[0][1] = None;
        clear_filters(&w);
        board.render(&w);
        let mut enemies = Team::default();
        enemies[0] = Some("238".into());
        board.prefs.ban_placement = settings::Unavailable::Hidden;
        board.receive(
            &w,
            Message::League(Event::Draft {
                allies: board.manual[0].clone(),
                enemies,
                hovers: [
                    [None, None, None, None, Some("412".into())],
                    Team::default(),
                ],
                assigned: [std::array::from_fn(Some), [None; 5]],
                bans: vec!["14".into()],
                live: Default::default(),
            }),
        );
        assert!(w.get_live());
        assert_eq!(w.get_enemies().row_data(2).unwrap().name, "Zed");
        let zed = w.get_enemies().row_data(2).unwrap();
        assert!(zed
            .roles
            .iter()
            .any(|role| role.slot == 2 && role.label != "—"));
        let raw = &board.role_probs[1]["238"];
        assert!((raw.iter().map(|(_, p)| p).sum::<f64>() - 1.0).abs() < 1e-9);
        assert_eq!(
            zed.roles.row_count(),
            raw.iter().filter(|(_, p)| *p > 0.05).count()
        );
        assert!(w.get_rows().iter().all(|r| r.key != "14"));
        board.prefs.ban_placement = settings::Unavailable::Bottom;
        board.render(&w);
        if let Some(index) = w.get_rows().iter().position(|r| r.key == "14") {
            assert!(w.get_rows().row_data(index).unwrap().banned);
            assert!(w.get_rows().iter().skip(index).all(|r| r.banned));
        }
        assert!(w.get_allies().row_data(4).unwrap().hovering);
        assert!(board.teams[0][4].is_none());
        let (tx, rx) = mpsc::channel();
        board.requests = Some(tx);
        board.render(&w);
        assert!(rx.try_iter().any(|(id, hover)| id == "Thresh" && hover));
        board.receive(
            &w,
            Message::Splash("Thresh".into(), false, Some(image::RgbImage::new(1, 1))),
        );
        assert!(board.art["Thresh"].image.is_none());
        board.receive(
            &w,
            Message::Splash("Ahri".into(), true, Some(image::RgbImage::new(1, 1))),
        );
        assert!(board.art["Ahri"].image.is_none());
        board.requests = None;
        let locked_rate = w.get_ally_rate();
        w.set_analyze_hovers(true);
        board.render(&w);
        assert_eq!(board.teams[0][4].as_deref(), Some("412"));
        assert!(w.get_rows().iter().all(|r| r.slot != 4 && r.key != "412"));
        w.set_analyze_hovers(false);
        board.render(&w);
        assert_eq!(w.get_ally_rate(), locked_rate);
        for id in ["Ahri", "Zed", "Thresh"] {
            if let Ok(bytes) = std::fs::read(format!("target/{id}.jpg")) {
                let hovering = id == "Thresh";
                board.art.insert(
                    id.into(),
                    Splash {
                        hovering,
                        image: None,
                    },
                );
                board.receive(
                    &w,
                    Message::Splash(
                        id.into(),
                        hovering,
                        Some(data::thumbnail(&bytes, hovering).unwrap()),
                    ),
                );
                assert!(board.art[id].image.is_some());
            }
        }
        screen.request_redraw();
        let mut pixels = vec![Rgb8Pixel::default(); 1220 * 790];
        assert!(screen.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, 1220);
        }));
        let rgb: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write("target/draft.rgb", rgb).unwrap();
        let original = board.teams.clone();
        let baseline = w.get_ally_rate();
        let candidate = w.get_rows().row_data(0).unwrap();
        assert_eq!(candidate.duo.name, "Ahri");
        assert_eq!(candidate.matchup.name, "Zed");
        println!(
            "Top row: {} duo {}, vs {}",
            candidate.pick.name, candidate.duo.exact, candidate.matchup.exact
        );
        let report = board.report(false, &candidate.pick, false, &candidate.pick);
        let matchup = report
            .lines
            .iter()
            .find(|line| line.relation == "vs")
            .unwrap();
        assert_eq!(matchup.impact.value, candidate.matchup.exact);
        assert!(report.lines.iter().any(|line| line.second.name == "Ahri"));
        assert!(report.lines.iter().any(|line| line.second.name == "Zed"));
        w.set_category(-1);
        w.set_analysis(true);
        board.render(&w);
        // Analysis labels retain their unit; the draft table and sidebars omit it.
        let metric = w.get_metrics().row_data(3).unwrap();
        assert_eq!(metric.value.as_str(), format!("{baseline}%"));
        assert_eq!(w.get_matchups().row_count(), 1);
        let lane = w.get_matchups().row_data(0).unwrap();
        assert_eq!((lane.ally.slot, lane.opponent.slot), (2, 2));
        assert_eq!(lane.has_sample, lane.ally_sample.has_observed);
        w.set_head_to_head(false);
        board.render(&w);
        assert_eq!(w.get_matchups().row_count(), 1);
        assert_eq!(w.get_ally_duos().row_count(), 0);
        assert_eq!(board.teams, original);
        assert_eq!(w.get_ally_rate(), baseline);
        assert!(!w.get_ally_mix().legend.is_empty());
        screen.request_redraw();
        assert!(screen.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, 1220);
        }));
        let rgb: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write("target/analysis.rgb", rgb).unwrap();
        w.set_category(4);
        board.render(&w);
        assert_eq!(w.get_ally_curve().row_count(), 5);
        assert_eq!(w.get_enemy_curve().row_count(), 5);
        let ally_curve: Vec<_> = w.get_ally_curve().iter().map(|p| p.label).collect();
        let enemy_curve: Vec<_> = w.get_enemy_curve().iter().map(|p| p.label).collect();
        println!("Team scaling: {ally_curve:?} vs {enemy_curve:?}");
        assert!(ally_curve.iter().all(|label| label.ends_with('%')));
        screen.request_redraw();
        assert!(screen.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, 1220);
        }));
        let rgb: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write("target/scaling.rgb", rgb).unwrap();
        w.set_opponent(true);
        board.render(&w);
        assert_eq!(
            w.get_enemy_curve()
                .iter()
                .map(|p| p.label)
                .collect::<Vec<_>>(),
            enemy_curve
        );
        assert_eq!(
            w.get_ally_curve()
                .iter()
                .map(|p| p.label)
                .collect::<Vec<_>>(),
            ally_curve
        );
        w.set_opponent(false);
        w.set_category(-1);
        board.render(&w);
        assert!(w.get_insights_good().row_count() + w.get_insights_bad().row_count() > 0);
        screen.request_redraw();
        assert!(screen.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, 1220);
        }));
        let rgb: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write("target/insights.rgb", rgb).unwrap();
        w.set_analysis(false);
        board.render(&w);
        w.invoke_inspect(false, candidate.pick.clone(), true);
        assert!(w.get_report_open() && !w.get_analysis());
        assert_eq!(w.get_trial_pick().key, candidate.key);
        let mut live = board.event.clone().unwrap();
        if let Event::Draft { bans, .. } = &mut live {
            bans.push(candidate.key.to_string());
        }
        board.receive(&w, Message::League(live));
        assert!(!w.get_report_open());
        w.set_analysis(true);
        board.render(&w);
        assert_eq!(w.get_ally_duos().row_count(), 0);
        assert_eq!(w.get_ally_rate(), baseline);
        w.set_opponent(true);
        board.render(&w);
        assert_eq!(w.get_enemies().row_data(2).unwrap().key, "238");
        assert_eq!(w.get_matchups().row_count(), 1);
        assert_eq!(w.get_matchups().row_data(0).unwrap().opponent.name, "Zed");
        board.move_slot(&w, 1, 2, 0);
        assert_eq!(board.teams[1][0].as_deref(), Some("238"));
        assert!(w.get_enemies().row_data(0).unwrap().pinned);
        let mut changed = board.event.clone().unwrap();
        if let Event::Draft { enemies, .. } = &mut changed {
            enemies[1] = Some("86".into());
        }
        board.receive(&w, Message::League(changed));
        assert_eq!(board.teams[1][0].as_deref(), Some("238"));
        assert!(w.get_enemies().row_data(0).unwrap().pinned);
        let opponents: Vec<_> = w
            .get_matchups()
            .iter()
            .map(|row| row.opponent.key.to_string())
            .collect();
        assert_eq!(opponents, ["238", "86"]);
        screen.request_redraw();
        assert!(screen.draw_if_needed(|renderer| {
            renderer.render(&mut pixels, 1220);
        }));
        let rgb: Vec<u8> = pixels.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write("target/champion.rgb", rgb).unwrap();
        board.overrides[1] = Team::default();
        board.render(&w);
        assert_eq!(board.teams[1][2].as_deref(), Some("238"));
        assert!(!w.get_enemies().row_data(2).unwrap().pinned);
        board.move_slot(&w, 1, 2, 0);
        board.receive(&w, Message::League(Event::InGame));
        assert!(!w.get_live());
        assert_eq!(board.teams, board.manual);
        assert!(w.get_connection().contains("Sync paused"));
        assert_eq!(board.overrides, [Team::default(), Team::default()]);
        board.receive(&w, Message::League(Event::Lobby));
        assert!(w.get_connection().contains("League connected"));
        assert!(!w.get_report_open());
        assert!(!w.get_live());
        assert_eq!(board.teams, board.manual);
    }

    #[test]
    fn right_click_preview_keeps_window_size_constraints() {
        use slint::platform::software_renderer::SoftwareRenderer;
        use slint::platform::{PointerEventButton, WindowAdapter, WindowEvent, WindowProperties};

        struct ProbingAdapter {
            window: slint::Window,
            renderer: SoftwareRenderer,
            size: std::cell::Cell<PhysicalSize>,
            constraints: RefCell<Vec<platform::LayoutConstraints>>,
        }
        impl WindowAdapter for ProbingAdapter {
            fn window(&self) -> &slint::Window {
                &self.window
            }
            fn size(&self) -> PhysicalSize {
                self.size.get()
            }
            fn set_size(&self, size: slint::WindowSize) {
                self.size.set(size.to_physical(1.0));
                self.window.dispatch_event(WindowEvent::Resized {
                    size: size.to_logical(1.0),
                });
            }
            fn renderer(&self) -> &dyn platform::Renderer {
                &self.renderer
            }
            fn update_window_properties(&self, properties: WindowProperties<'_>) {
                self.constraints
                    .borrow_mut()
                    .push(properties.layout_constraints());
            }
        }
        struct ProbingPlatform(Rc<ProbingAdapter>);
        impl platform::Platform for ProbingPlatform {
            fn create_window_adapter(
                &self,
            ) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
        }

        let adapter = Rc::new_cyclic(|weak| ProbingAdapter {
            window: slint::Window::new(weak.clone()),
            renderer: SoftwareRenderer::new(),
            size: std::cell::Cell::new(PhysicalSize::new(1600, 900)),
            constraints: RefCell::new(Vec::new()),
        });
        platform::set_platform(Box::new(ProbingPlatform(adapter.clone()))).unwrap();
        let w = DraftWindow::new().unwrap();
        w.show().unwrap();
        adapter.set_size(PhysicalSize::new(1600, 900).into());
        let board = Rc::new(RefCell::new(Board::default()));
        setup_reports(&w, &board);
        let dataset = || {
            draft::Dataset::parse(
                br#"{"version":"16.1","championData":{
            "1":{"id":"Annie","name":"Annie","statsByRole":{"2":{"games":75000,"wins":37500}}},
            "2":{"id":"Ahri","name":"Ahri","statsByRole":{"2":{"games":75000,"wins":37500}}},
            "3":{"id":"Zed","name":"Zed","statsByRole":{"2":{"games":75000,"wins":37500}}},
            "4":{"id":"Lux","name":"Lux","statsByRole":{"2":{"games":75000,"wins":37500}}},
            "5":{"id":"Orianna","name":"Orianna","statsByRole":{"2":{"games":75000,"wins":37500}}}
        }}"#,
            )
            .unwrap()
        };
        let data = Data {
            current: dataset(),
            history: dataset(),
            cached: false,
        };
        board
            .borrow_mut()
            .receive(&w, Message::Loaded(Ok(data)));
        let render = || {
            platform::update_timers_and_animations();
            let sz = adapter.size.get();
            adapter.renderer.render(
                &mut vec![Rgb8Pixel::default(); (sz.width * sz.height) as usize],
                sz.width as usize,
            );
        };
        render();
        let expected = *adapter.constraints.borrow().last().unwrap();
        assert_eq!(expected.min, Some(slint::LogicalSize::new(980., 635.)));
        assert_eq!(expected.max, None);
        assert_eq!(expected.preferred, slint::LogicalSize::new(1220., 790.));

        adapter.constraints.borrow_mut().clear();
        let pos = slint::LogicalPosition::new(500., 300.);
        w.window()
            .dispatch_event(WindowEvent::PointerMoved { position: pos });
        render();
        w.window().dispatch_event(WindowEvent::PointerPressed {
            position: pos,
            button: PointerEventButton::Right,
        });
        w.window().dispatch_event(WindowEvent::PointerReleased {
            position: pos,
            button: PointerEventButton::Right,
        });
        render();
        assert!(w.get_report_open());
        assert_eq!(w.get_report().lines.row_count(), 0);
        for constraints in adapter.constraints.borrow().iter() {
            assert_eq!(*constraints, expected);
        }
        w.invoke_close_reports();
        render();
        for constraints in adapter.constraints.borrow().iter() {
            assert_eq!(*constraints, expected);
        }
    }
}
