//! Draft scoring for the generated (already rank-adjusted) JSON datasets.
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};

/// Champion keys in top, jungle, middle, bottom, support order.
pub type Team = [Option<String>; 5];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
#[serde(default)]
pub struct Scoring {
    pub risk: usize,
    pub min_games: u32,
    pub ignore_champion_winrates: bool,
}

impl Default for Scoring {
    fn default() -> Self {
        Self {
            risk: 2,
            min_games: 7500,
            ignore_champion_winrates: false,
        }
    }
}

impl Scoring {
    fn prior_games(self) -> f64 {
        const PRIORS: [f64; 5] = [3000.0, 2000.0, 1000.0, 500.0, 250.0];
        PRIORS[self.risk.min(PRIORS.len() - 1)]
    }
}

#[derive(Debug, Deserialize)]
pub struct Dataset {
    pub version: String,
    pub date: Option<String>,
    #[serde(rename = "championData")]
    pub champions: BTreeMap<String, Champion>,
}

#[derive(Debug, Deserialize)]
pub struct Champion {
    pub id: String,
    pub name: String,
    i18n: Option<ChampionTranslations>,
    #[serde(rename = "statsByRole")]
    roles: BTreeMap<usize, RoleData>,
}

#[derive(Debug, Deserialize)]
struct ChampionTranslations {
    #[serde(rename = "zh_CN")]
    zh_cn: Option<ChampionTranslation>,
}

#[derive(Debug, Deserialize)]
struct ChampionTranslation {
    name: Option<String>,
}

impl Champion {
    pub fn chinese_name(&self) -> Option<&str> {
        self.i18n.as_ref()?.zh_cn.as_ref()?.name.as_deref()
    }
}

type PairTable = BTreeMap<usize, PairRow>;

// Pair rows are immutable after loading. Keep numeric Riot keys in sorted order
// without retaining a tree node or allocating a String for every observation.
#[derive(Debug, Deserialize)]
#[serde(from = "BTreeMap<u32, Stats>")]
struct PairRow(Box<[(u32, Stats)]>);

impl From<BTreeMap<u32, Stats>> for PairRow {
    fn from(row: BTreeMap<u32, Stats>) -> Self {
        Self(row.into_iter().collect())
    }
}

impl PairRow {
    fn get(&self, key: &str) -> Option<Stats> {
        let id = key.parse::<u32>().ok()?;
        let index = self.0.binary_search_by_key(&id, |entry| entry.0).ok()?;
        Some(self.0[index].1)
    }
}

#[derive(Debug, Deserialize)]
struct RoleData {
    #[serde(flatten)]
    stats: Stats,
    #[serde(default, rename = "damageProfile")]
    damage: Option<Damage>,
    #[serde(rename = "statsByTime")]
    by_time: Option<Vec<Option<TimeStats>>>,
    #[serde(default)]
    synergy: PairTable,
    #[serde(default)]
    matchup: PairTable,
}

// Sparse duration buckets can have null games as well as null wins.
#[derive(Debug, Deserialize)]
struct TimeStats {
    games: Option<f64>,
    wins: Option<f64>,
}

impl TimeStats {
    fn observed(&self) -> Option<Stats> {
        let games = self.games?;
        let wins = self.wins?;
        (games > 0.0 && wins >= 0.0 && wins <= games).then_some(Stats { games, wins })
    }
}

#[derive(Debug, Deserialize)]
struct Damage {
    physical: Option<f64>,
    magic: Option<f64>,
    #[serde(rename = "true")]
    true_damage: Option<f64>,
}

/// Sum raw role profiles before normalizing: a carry and a support don't have equal weight.
pub fn damage_shares(current: &Dataset, team: &Team) -> Option<[f64; 3]> {
    let mut totals = [0.0; 3];
    for (role, key) in team.iter().enumerate() {
        let Some(profile) = key
            .as_ref()
            .and_then(|k| current.role(k, role))
            .and_then(|r| r.damage.as_ref())
        else {
            continue;
        };
        totals[0] += profile.physical.unwrap_or_default();
        totals[1] += profile.magic.unwrap_or_default();
        totals[2] += profile.true_damage.unwrap_or_default();
    }
    let total: f64 = totals.iter().sum();
    (total > 0.0).then(|| totals.map(|value| value / total))
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(try_from = "RawStats")]
struct Stats {
    wins: f64,
    games: f64,
}

#[derive(Deserialize)]
struct RawStats {
    wins: Option<f64>,
    games: f64,
}

impl TryFrom<RawStats> for Stats {
    type Error = &'static str;

    fn try_from(raw: RawStats) -> Result<Self, Self::Error> {
        // Rank adjustment computes 0/0 for empty rows; JSON.stringify emits null.
        let games = raw.games;
        let wins = match raw.wins {
            Some(wins) => wins,
            None if games == 0.0 => 0.0,
            None => return Err("missing wins for nonempty stats"),
        };
        if wins < 0.0 || wins > games {
            return Err("expected 0 <= wins <= games");
        }
        Ok(Self { wins, games })
    }
}

impl Dataset {
    pub fn parse(bytes: &[u8]) -> Result<Dataset, String> {
        serde_json::from_slice(bytes).map_err(|error| format!("Invalid draft dataset: {error}"))
    }

    /// Returns the most likely role assignment and, per champion, the normalized
    /// probability of each role.
    pub fn predict_roles(
        &self,
        team: &Team,
        fixed: [bool; 5],
    ) -> (Team, HashMap<String, Vec<(usize, f64)>>) {
        self.predict_roles_in_order(team, fixed, [0, 1, 2, 3, 4])
    }

    /// Visit champions in display order and candidate roles in ascending order.
    /// The first maximum then matches the reference's stable composition sort.
    /// A free champion has an empty probability list if no lineup has support.
    pub fn predict_roles_in_order(
        &self,
        team: &Team,
        fixed: [bool; 5],
        order: [usize; 5],
    ) -> (Team, HashMap<String, Vec<(usize, f64)>>) {
        // Each champion's total games is constant across all assignments.
        #[derive(Default)]
        struct Search {
            best: [Option<usize>; 5],
            maximum: f64,
            total: f64,
            sums: [[f64; 5]; 5],
        }
        impl Search {
            fn visit(
                &mut self,
                remaining: &[(usize, [f64; 5])],
                trial: &mut [Option<usize>; 5],
                score: f64,
            ) {
                if let Some(((source, games), rest)) = remaining.split_first() {
                    for role in 0..5 {
                        if trial[role].is_none() && games[role] > 0.0 {
                            trial[role] = Some(*source);
                            self.visit(rest, trial, score * games[role]);
                            trial[role] = None;
                        }
                    }
                    return;
                }
                if score > self.maximum {
                    self.best = *trial;
                    self.maximum = score;
                }
                self.total += score;
                for (role, source) in trial.iter().enumerate() {
                    if let Some(source) = source {
                        self.sums[*source][role] += score;
                    }
                }
            }
        }
        let mut trial = [None; 5];
        let mut free = Vec::new();
        for source in order {
            let Some(key) = &team[source] else { continue };
            if fixed[source] {
                trial[source] = Some(source);
            } else {
                free.push((
                    source,
                    std::array::from_fn(|role| self.stats(key, role).games),
                ));
            }
        }
        let mut search = Search::default();
        search.visit(&free, &mut trial, 1.0);
        let mut probabilities = HashMap::new();
        for (source, key) in team.iter().enumerate() {
            let Some(key) = key else { continue };
            let mut list = Vec::new();
            if fixed[source] {
                list.push((source, 1.0));
            } else if search.total > 0.0 {
                for (role, sum) in search.sums[source].iter().enumerate() {
                    if *sum > 0.0 {
                        list.push((role, sum / search.total));
                    }
                }
                list.sort_by(|a, b| {
                    b.1.total_cmp(&a.1).then_with(|| {
                        (search.best[b.0] == Some(source)).cmp(&(search.best[a.0] == Some(source)))
                    })
                });
            }
            probabilities.insert(key.clone(), list);
        }
        let best = if search.total > 0.0 {
            search
                .best
                .map(|source| source.and_then(|i| team[i].clone()))
        } else {
            team.clone()
        };
        (best, probabilities)
    }

    pub fn predict(&self, team: &Team, fixed: [bool; 5]) -> Team {
        self.predict_roles(team, fixed).0
    }

    fn role(&self, key: &str, role: usize) -> Option<&RoleData> {
        self.champions.get(key)?.roles.get(&role)
    }

    fn stats(&self, key: &str, role: usize) -> Stats {
        self.role(key, role)
            .map(|data| data.stats)
            .unwrap_or_default()
    }

    pub fn champion_games(&self, key: &str, role: usize) -> f64 {
        self.stats(key, role).games
    }
}

fn rating(probability: f64) -> f64 {
    // Avoid infinite residuals when a sparse role has only wins or only losses.
    let p = probability.clamp(f64::EPSILON, 1.0 - f64::EPSILON);
    -400.0 * (1.0 / p - 1.0).log10()
}

fn probability(rating: f64) -> f64 {
    1.0 / (1.0 + 10.0_f64.powf(-rating / 400.0))
}

pub fn winrate_to_rating(rate: f64) -> f64 {
    rating(rate)
}

pub fn rating_to_winrate(rating: f64) -> f64 {
    probability(rating)
}

impl Stats {
    fn rate(self) -> f64 {
        if self.games == 0.0 {
            0.5
        } else {
            self.wins / self.games
        }
    }

    fn adjusted_rate(self, prior: f64, prior_games: f64) -> f64 {
        (self.wins + prior_games * prior) / (self.games + prior_games)
    }
}

struct Pick<'a> {
    key: &'a str,
    role: usize,
    history: Option<&'a RoleData>,
    historical_rating: f64,
    champion_rating: f64,
}

impl<'a> Pick<'a> {
    fn new(
        current: &Dataset,
        history: &'a Dataset,
        key: &'a str,
        role: usize,
        scoring: Scoring,
    ) -> Self {
        let history = history.role(key, role);
        let prior = history.map_or(0.5, |data| data.stats.rate());
        Self {
            key,
            role,
            history,
            historical_rating: rating(prior),
            champion_rating: if scoring.ignore_champion_winrates {
                0.0
            } else {
                rating(
                    current
                        .stats(key, role)
                        .adjusted_rate(prior, scoring.prior_games()),
                )
            },
        }
    }
}

fn picks<'a>(
    current: &Dataset,
    history: &'a Dataset,
    team: &'a Team,
    scoring: Scoring,
) -> Vec<Pick<'a>> {
    team.iter()
        .enumerate()
        .filter_map(|(role, slot)| {
            Some(Pick::new(current, history, slot.as_deref()?, role, scoring))
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Pair {
    Duo,
    Matchup,
}

impl Pair {
    fn stats(self, from: &Pick<'_>, to: &Pick<'_>) -> Stats {
        let Some(data) = from.history else {
            return Stats::default();
        };
        let table = match self {
            Self::Duo => &data.synergy,
            Self::Matchup => &data.matchup,
        };
        table
            .get(&to.role)
            .and_then(|row| row.get(to.key))
            .unwrap_or_default()
    }

    fn evaluate(self, a: &Pick<'_>, b: &Pick<'_>, prior_games: f64) -> (f64, f64) {
        let (value, sample, _) = self.evaluate_sample(a, b, prior_games);
        (value, sample.games)
    }

    fn evaluate_sample(self, a: &Pick<'_>, b: &Pick<'_>, prior_games: f64) -> (f64, Stats, f64) {
        let forward = self.stats(a, b);
        let reverse = self.stats(b, a);
        let (expected, reverse_wins) = match self {
            Self::Duo => (a.historical_rating + b.historical_rating, reverse.wins),
            Self::Matchup => (
                a.historical_rating - b.historical_rating,
                reverse.games - reverse.wins,
            ),
        };
        // Average both reports, even if one is absent, before applying the prior.
        let combined = Stats {
            wins: (forward.wins + reverse_wins) / 2.0,
            games: (forward.games + reverse.games) / 2.0,
        };
        if combined.games == 0.0 {
            return (0.0, combined, expected);
        }
        (
            rating(combined.adjusted_rate(probability(expected), prior_games)) - expected,
            combined,
            expected,
        )
    }
}

fn team_ratings(team: &[Pick<'_>], prior_games: f64) -> (f64, f64) {
    let mut champions = 0.0;
    let mut duos = 0.0;
    for (i, pick) in team.iter().enumerate() {
        champions += pick.champion_rating;
        for partner in &team[i + 1..] {
            duos += Pair::Duo.evaluate(pick, partner, prior_games).0;
        }
    }
    (champions, duos)
}

#[derive(Clone, Copy, Debug)]
pub enum Factor {
    Champion(usize),
    Duo(usize, usize),
    Matchup(usize, usize),
}

pub struct Contribution {
    pub factor: Factor,
    pub games: f64,
    pub rate: f64,
    sample: Stats,
    expected: f64,
}

impl Contribution {
    // Normalize the raw sample just like the model, but without its risk prior.
    pub fn observed(&self) -> Option<f64> {
        (self.games > 0.0).then(|| match self.factor {
            Factor::Champion(_) => self.sample.rate(),
            _ => probability(rating(self.sample.rate()) - self.expected),
        })
    }
}

pub struct Summary {
    pub champions: f64,
    pub duos: f64,
    pub matchups: f64,
    pub overall: f64,
}

pub fn analyze(
    current: &Dataset,
    history: &Dataset,
    team: &Team,
    enemy: &Team,
    visit: impl FnMut(Contribution),
) -> Summary {
    Scoring::default().analyze(current, history, team, enemy, visit)
}

impl Scoring {
    /// Isolate one champion's effects, combining them in rating space like the web summary cards.
    pub fn champion_summary(
        self,
        current: &Dataset,
        history: &Dataset,
        team: &Team,
        enemy: &Team,
        role: usize,
    ) -> Option<Summary> {
        let allies = picks(current, history, team, self);
        let selected = allies.iter().find(|p| p.role == role)?;
        let champions = selected.champion_rating;
        let duos: f64 = allies
            .iter()
            .filter(|p| p.role != role)
            .map(|partner| {
                let (a, b) = if partner.role < role {
                    (partner, selected)
                } else {
                    (selected, partner)
                };
                Pair::Duo.evaluate(a, b, self.prior_games()).0
            })
            .sum();
        let matchups: f64 = picks(current, history, enemy, self)
            .iter()
            .map(|other| {
                Pair::Matchup
                    .evaluate(selected, other, self.prior_games())
                    .0
            })
            .sum();
        Some(Summary {
            champions: probability(champions),
            duos: probability(duos),
            matchups: probability(matchups),
            overall: probability(champions + duos + matchups),
        })
    }

    // Suggestions use a no-op visitor so ranking never allocates the detail table.
    pub fn analyze(
        self,
        current: &Dataset,
        history: &Dataset,
        team: &Team,
        enemy: &Team,
        mut visit: impl FnMut(Contribution),
    ) -> Summary {
        let prior_games = self.prior_games();
        let allies = picks(current, history, team, self);
        let opponents = picks(current, history, enemy, self);
        let (enemy_champions, enemy_duos) = team_ratings(&opponents, prior_games);
        let (mut champions, mut duos, mut matchups) = (0.0, 0.0, 0.0);
        for (i, ally) in allies.iter().enumerate() {
            if !self.ignore_champion_winrates {
                champions += ally.champion_rating;
                let sample = current.stats(ally.key, ally.role);
                visit(Contribution {
                    factor: Factor::Champion(ally.role),
                    games: sample.games,
                    sample,
                    expected: 0.0,
                    rate: probability(ally.champion_rating),
                });
            }
            for partner in &allies[i + 1..] {
                let (rating, sample, expected) =
                    Pair::Duo.evaluate_sample(ally, partner, prior_games);
                duos += rating;
                visit(Contribution {
                    factor: Factor::Duo(ally.role, partner.role),
                    games: sample.games,
                    sample,
                    expected,
                    rate: probability(rating),
                });
            }
            for opponent in &opponents {
                let (rating, sample, expected) =
                    Pair::Matchup.evaluate_sample(ally, opponent, prior_games);
                matchups += rating;
                visit(Contribution {
                    factor: Factor::Matchup(ally.role, opponent.role),
                    games: sample.games,
                    sample,
                    expected,
                    rate: probability(rating),
                });
            }
        }
        Summary {
            champions: probability(champions),
            duos: probability(duos),
            matchups: probability(matchups),
            overall: probability(champions + duos + matchups - enemy_champions - enemy_duos),
        }
    }
}

#[derive(Debug)]
pub struct Insight {
    pub title: String,
    pub message: String,
    /// Relative to the chosen team: 1 advantage, 0 information, -1 disadvantage.
    pub direction: i32,
}

pub struct ScalingBucket {
    pub ratings: [Option<f64>; 5],
    pub total: Option<f64>,
}

fn scaling_at(history: &Dataset, team: &Team, prior_games: f64, index: usize) -> ScalingBucket {
    let ratings = std::array::from_fn(|role| {
        let data = history.role(team[role].as_deref()?, role)?;
        let sample = data.by_time.as_ref()?.get(index)?.as_ref()?.observed()?;
        if data.stats.games == 0.0 {
            return None;
        }
        let base = data.stats.adjusted_rate(0.5, prior_games);
        Some(rating(sample.adjusted_rate(base, prior_games)) - rating(base))
    });
    // Keep known roles visible, but never draw a partial team as a complete sample.
    let count = team.iter().flatten().count();
    let total = (count > 0 && ratings.iter().flatten().count() == count)
        .then(|| probability(ratings.iter().flatten().sum()));
    ScalingBucket { ratings, total }
}

impl Scoring {
    pub fn scaling_buckets(self, history: &Dataset, team: &Team) -> [ScalingBucket; 5] {
        std::array::from_fn(|i| scaling_at(history, team, self.prior_games(), i))
    }

    pub fn scaling(self, history: &Dataset, team: &Team) -> [Option<f64>; 5] {
        self.scaling_buckets(history, team)
            .map(|bucket| bucket.total)
    }
}

fn scaling_change(history: &Dataset, team: &Team, prior_games: f64) -> Option<f64> {
    Some(
        (scaling_at(history, team, prior_games, 4).total?
            - scaling_at(history, team, prior_games, 0).total?)
            * 100.0,
    )
}

pub fn pair_direction(rate: f64, side: i32) -> Option<i32> {
    if rate >= 0.51 {
        Some(side)
    } else if rate <= 0.49 {
        Some(-side)
    } else {
        None
    }
}

fn bot_synergy_insight(label: &str, rate: f64, side: i32) -> Option<Insight> {
    let direction = pair_direction(rate, side)?;
    let strength = if rate >= 0.51 { "strong" } else { "weak" };
    Some(Insight {
        title: format!("{label} bot duo"),
        message: format!(
            "{label} bot lane has {strength} synergy ({:.1}%)",
            rate * 100.0
        ),
        direction,
    })
}

fn solo_matchup_insight(lane: &str, ally: &str, opponent: &str, rate: f64) -> Option<Insight> {
    let direction = pair_direction(rate, 1)?;
    Some(Insight {
        title: format!("{lane} matchup"),
        message: format!(
            "{ally} holds a {:.2}% winrate against {opponent}",
            rate * 100.0
        ),
        direction,
    })
}

pub fn insights(current: &Dataset, history: &Dataset, team: &Team, enemy: &Team) -> Vec<Insight> {
    Scoring::default().insights(current, history, team, enemy)
}

impl Scoring {
    pub fn composition_insights(
        self,
        current: &Dataset,
        history: &Dataset,
        team: &Team,
        enemy: &Team,
    ) -> Vec<Insight> {
        let mut result = Vec::new();
        for (picks, label, side) in [(team, "Ally", 1), (enemy, "Enemy", -1)] {
            if let Some([physical, magic, _]) = damage_shares(current, picks) {
                for (kind, share) in [("physical", physical), ("magic", magic)] {
                    if share >= 0.60 {
                        result.push(Insight {
                            title: format!("{label} damage skew"),
                            message: format!(
                                "{label} team deals mostly {kind} damage ({:.0}%)",
                                share * 100.0
                            ),
                            direction: -side,
                        });
                    }
                }
            }
            if let Some(change) =
                scaling_change(history, picks, self.prior_games()).filter(|d| d.abs() >= 8.0)
            {
                let trend = if change > 0.0 {
                    "scales well"
                } else {
                    "falls off"
                };
                result.push(Insight {
                    title: format!("{label} scaling"),
                    message: format!("{label} team {trend} late game"),
                    direction: 0,
                });
            }
        }

        result
    }

    pub fn insights(
        self,
        current: &Dataset,
        history: &Dataset,
        team: &Team,
        enemy: &Team,
    ) -> Vec<Insight> {
        let mut result = self.composition_insights(current, history, team, enemy);
        let mut losing_lanes = Vec::new();
        let summary = self.analyze(current, history, team, enemy, |row| {
            if row.games == 0.0 {
                return;
            }
            match row.factor {
                Factor::Duo(3, 4) => {
                    result.extend(bot_synergy_insight("Ally", row.rate, 1));
                }
                Factor::Matchup(role, other) if role == other && matches!(role, 0 | 2) => {
                    let lane = if role == 0 { "Top" } else { "Mid" };
                    if row.rate < 0.47 {
                        losing_lanes.push(lane);
                    }
                    let name = |side: &Team| {
                        let key = side[role].as_ref()?;
                        Some(current.champions.get(key)?.name.as_str())
                    };
                    if let (Some(ally), Some(opponent)) = (name(team), name(enemy)) {
                        result.extend(solo_matchup_insight(lane, ally, opponent, row.rate));
                    }
                }
                _ => {}
            }
        });
        // analyze visits only allied duos. Evaluate just the opposing bot pair.
        if enemy[3].is_some() && enemy[4].is_some() {
            let opponents = picks(current, history, enemy, self);
            let bot = &opponents[opponents.len() - 2..];
            let (rating, games) = Pair::Duo.evaluate(&bot[0], &bot[1], self.prior_games());
            if games > 0.0 {
                result.extend(bot_synergy_insight("Enemy", probability(rating), -1));
            }
        }

        let overall = summary.overall * 100.0;
        let warning = if overall <= 42.0 {
            Some(format!("Critical: {overall:.2}% estimated draft win rate"))
        } else if losing_lanes.len() == 2 {
            Some("Both solo lanes are heavily countered".into())
        } else if let Some(lane) = losing_lanes.first() {
            Some(format!("{lane} is heavily countered"))
        } else if overall < 50.0 {
            Some(format!("{overall:.2}% estimated draft win rate"))
        } else {
            None
        };
        if let Some(message) = warning {
            result.push(Insight {
                title: "Difficult draft".into(),
                message,
                direction: -1,
            });
        }
        result.sort_by_key(|item| -item.direction);
        result
    }

    pub fn winrate(self, current: &Dataset, history: &Dataset, team: &Team, enemy: &Team) -> f64 {
        self.analyze(current, history, team, enemy, |_| {}).overall
    }
}

pub fn winrate(current: &Dataset, history: &Dataset, team: &Team, enemy: &Team) -> f64 {
    Scoring::default().winrate(current, history, team, enemy)
}

#[derive(Clone, Debug)]
pub struct Suggestion {
    pub key: String,
    pub role: usize,
    pub tier: &'static str,
    pub winrate: f64,
    pub champions: f64,
    pub duos: f64,
    pub matchups: f64,
    pub games: f64,
    pub duo: Option<Interaction>,
    pub matchup: Option<Interaction>,
}

#[derive(Clone, Copy, Debug)]
pub struct Interaction {
    pub role: usize,
    pub rate: f64,
}

// Select by magnitude so a bad counter isn't hidden by a weaker positive matchup.
fn highlight(
    candidate: usize,
    row: Contribution,
    duo: &mut Option<Interaction>,
    matchup: &mut Option<Interaction>,
) {
    if row.games <= 0.0 {
        return;
    }
    let (best, role) = match row.factor {
        Factor::Duo(a, b) if a == candidate => (duo, b),
        Factor::Duo(a, b) if b == candidate => (duo, a),
        Factor::Matchup(a, b) if a == candidate => (matchup, b),
        _ => return,
    };
    if best.is_none_or(|old| (row.rate - 0.5).abs() > (old.rate - 0.5).abs()) {
        *best = Some(Interaction {
            role,
            rate: row.rate,
        });
    }
}

pub fn suggestions(
    current: &Dataset,
    history: &Dataset,
    team: &Team,
    enemy: &Team,
) -> Vec<Suggestion> {
    Scoring::default().suggestions(current, history, team, enemy)
}

impl Scoring {
    pub fn suggestions(
        self,
        current: &Dataset,
        history: &Dataset,
        team: &Team,
        enemy: &Team,
    ) -> Vec<Suggestion> {
        let mut result = Vec::new();
        let mut trial = team.clone();
        for key in current.champions.keys() {
            if team.iter().chain(enemy).flatten().any(|taken| taken == key) {
                continue;
            }
            for (role, slot) in team.iter().enumerate() {
                if slot.is_some()
                    || history.stats(key, role).games / 30.0 * 7.0 < f64::from(self.min_games)
                {
                    continue;
                }
                trial[role] = Some(key.clone());
                let (mut duo, mut matchup) = (None, None);
                let summary = self.analyze(current, history, &trial, enemy, |row| {
                    highlight(role, row, &mut duo, &mut matchup);
                });
                result.push(Suggestion {
                    key: key.clone(),
                    role,
                    tier: "",
                    duo,
                    matchup,
                    winrate: summary.overall,
                    champions: summary.champions,
                    duos: summary.duos,
                    matchups: summary.matchups,
                    games: current.stats(key, role).games,
                });
                trial[role] = None;
            }
        }
        // JS Object.keys visits numeric champion keys in ascending numeric order.
        result.sort_by(|a, b| {
            b.winrate
                .total_cmp(&a.winrate)
                .then_with(|| a.key.parse::<u32>().ok().cmp(&b.key.parse::<u32>().ok()))
        });
        assign_tiers(&mut result);
        result
    }
}

fn assign_tiers(sorted: &mut [Suggestion]) {
    const TIERS: [&str; 6] = ["S+", "S", "A", "B", "C", "D"];
    let Some(first) = sorted.first() else { return };
    let mut leader = first.winrate;
    let mut tier = if sorted.len() == 1 || leader - sorted[1].winrate >= 0.0175 {
        0
    } else {
        1
    };
    for suggestion in sorted {
        if leader - suggestion.winrate >= 0.0125 && tier + 1 < TIERS.len() {
            tier += 1;
            leader = suggestion.winrate;
        }
        suggestion.tier = TIERS[tier];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires current-patch.json and 30-days.json in native/target"]
    fn published_draft() {
        let load = |name: &str| {
            Dataset::parse(&std::fs::read(format!("target/{name}.json")).unwrap()).unwrap()
        };
        let current = load("current-patch");
        let history = load("30-days");
        let mut team = Team::default();
        let mut enemy = Team::default();
        for step in 0..3 {
            let rows = suggestions(&current, &history, &team, &enemy);
            let first = &rows[0];
            println!(
                "{} {} {} {} {} {}",
                rows.len(),
                first.key,
                first.role,
                first.tier,
                first.winrate,
                winrate(&current, &history, &team, &enemy)
            );
            assert!(rows
                .iter()
                .all(|s| s.winrate.is_finite() && team[s.role].is_none()));
            if step == 0 {
                team[2] = Some("103".into());
            } else {
                enemy[2] = Some("238".into());
            }
        }
    }

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-12, "{actual} != {expected}");
    }

    #[test]
    fn parses_generated_rows_and_blends_patch_with_history() {
        let current = Dataset::parse(
            br#"{"version":"16.1","championData":{
            "1":{"id":"Annie","name":"Annie","statsByRole":{
                "2":{"wins":600.5,"games":1000,"synergy":{},"matchup":{}},
                "4":{"wins":null,"games":0}
            }}
        }}"#,
        )
        .unwrap();
        let history = Dataset::parse(
            br#"{"version":"16.1","championData":{
            "1":{"id":"Annie","name":"Annie","statsByRole":{"2":{"wins":16000,"games":40000}}}
        }}"#,
        )
        .unwrap();
        assert_eq!(current.version, "16.1");
        assert_eq!(current.champions["1"].id, "Annie");
        assert_eq!(current.champions["1"].name, "Annie");
        let empty = Team::default();
        close(winrate(&current, &history, &empty, &empty), 0.5);
        let mut team = Team::default();
        team[2] = Some("1".into());
        close(winrate(&current, &history, &team, &empty), 1000.5 / 2000.0);
        let result = suggestions(&current, &history, &empty, &empty);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].tier, "S+");
        assert_eq!(result[0].games, 1000.0);
        close(result[0].winrate, 1000.5 / 2000.0);
        assert!(Dataset::parse(b"{}").is_err());
    }

    #[test]
    fn suggestions_apply_risk_and_include_the_exact_weekly_cutoff() {
        let current = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":600,"games":1000}}}
        }}"#,
        )
        .unwrap();
        let history = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":1200,"games":3000}}}
        }}"#,
        )
        .unwrap();
        let empty = Team::default();
        let mut scoring = Scoring::default();
        assert_eq!(
            scoring,
            Scoring {
                risk: 2,
                min_games: 7500,
                ignore_champion_winrates: false
            }
        );
        scoring.min_games = 700;
        for (risk, prior) in [3000.0, 2000.0, 1000.0, 500.0, 250.0]
            .into_iter()
            .enumerate()
        {
            scoring.risk = risk;
            let rows = scoring.suggestions(&current, &history, &empty, &empty);
            assert_eq!(rows.len(), 1);
            close(rows[0].winrate, (600.0 + prior * 0.4) / (1000.0 + prior));
        }
        scoring.ignore_champion_winrates = true;
        close(
            scoring.suggestions(&current, &history, &empty, &empty)[0].winrate,
            0.5,
        );
        scoring.min_games = 701;
        assert!(scoring
            .suggestions(&current, &history, &empty, &empty)
            .is_empty());
    }

    #[test]
    fn missing_duration_sample_only_skips_scaling() {
        let data = Dataset::parse(br#"{"version":"1","championData":{"1":{"id":"A","name":"A","statsByRole":{"0":{"wins":6,"games":10,"statsByTime":[{"games":null,"wins":null},null,null,null,{"games":2,"wins":1}]}}}}}"#).unwrap();
        let team = [Some("1".to_string()), None, None, None, None];
        assert_eq!(
            scaling_change(&data, &team, Scoring::default().prior_games()),
            None
        );
        close(winrate(&data, &data, &team, &Team::default()), 0.6);
    }

    #[test]
    fn incomplete_bucket_keeps_known_roles_and_other_intervals() {
        let history = Dataset::parse(br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":5000,"games":10000,"statsByTime":[{"games":1000,"wins":600},null,{"games":1000,"wins":400}]}}},
            "2":{"id":"B","name":"B","statsByRole":{"3":{"wins":3000,"games":4000,"statsByTime":[{"games":1000,"wins":800},{"games":1000,"wins":700},{"games":1000,"wins":600}]}}}
        }}"#).unwrap();
        let team = [Some("1".into()), None, None, Some("2".into()), None];
        let buckets = Scoring::default().scaling_buckets(&history, &team);
        close(buckets[0].ratings[0].unwrap(), rating(0.55));
        close(buckets[0].ratings[3].unwrap(), rating(0.75) - rating(0.70));
        close(
            buckets[0].total.unwrap(),
            probability(rating(0.55) + rating(0.75) - rating(0.70)),
        );
        assert_eq!(buckets[1].total, None);
        assert_eq!(buckets[1].ratings[0], None);
        close(buckets[1].ratings[3].unwrap(), 0.0);
        assert!(buckets[2].total.unwrap() < 0.5);
    }

    #[test]
    fn champion_summary_isolates_the_selected_picks_factors() {
        let data=Dataset::parse(br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":60,"games":100}}},
            "2":{"id":"B","name":"B","statsByRole":{"1":{"wins":50,"games":100,"synergy":{"0":{"1":{"wins":800,"games":1000}}},"matchup":{"2":{"3":{"wins":300,"games":1000}}}}}},
            "3":{"id":"C","name":"C","statsByRole":{"2":{"wins":50,"games":100}}}
        }}"#).unwrap();
        let mut team = Team::default();
        team[0] = Some("1".into());
        team[1] = Some("2".into());
        let mut enemy = Team::default();
        enemy[2] = Some("3".into());
        let scoring = Scoring::default();
        let a = scoring
            .champion_summary(&data, &data, &team, &enemy, 0)
            .unwrap();
        let b = scoring
            .champion_summary(&data, &data, &team, &enemy, 1)
            .unwrap();
        scoring.analyze(&data, &data, &team, &enemy, |row| match row.factor {
            Factor::Champion(0) => close(row.observed().unwrap(), 0.6),
            Factor::Duo(0, 1) => {
                close(row.games, 500.0);
                close(
                    row.observed().unwrap(),
                    probability(rating(0.8) - rating(0.6)),
                );
                assert!(row.rate < row.observed().unwrap());
            }
            Factor::Matchup(0, 2) => assert!(row.observed().is_none()),
            Factor::Matchup(1, 2) => close(row.observed().unwrap(), 0.3),
            _ => (),
        });
        close(a.champions, 0.6);
        close(b.champions, 0.5);
        close(a.duos, b.duos);
        assert!(b.duos > 0.5);
        close(a.matchups, 0.5);
        assert!(b.matchups < 0.5);
        assert!(scoring
            .champion_summary(&data, &data, &team, &enemy, 4)
            .is_none());
        let ignored = Scoring {
            ignore_champion_winrates: true,
            ..scoring
        }
        .champion_summary(&data, &data, &team, &enemy, 0)
        .unwrap();
        close(ignored.overall, a.duos);
    }

    #[test]
    fn damage_is_weighted_by_output_and_ignores_empty_roles() {
        let current = Dataset::parse(br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":1,"games":2,"damageProfile":{"physical":60,"magic":10,"true":10}}}},
            "2":{"id":"B","name":"B","statsByRole":{"1":{"wins":1,"games":2,"damageProfile":{"physical":0,"magic":20,"true":0}}}}
        }}"#).unwrap();
        let mut team = Team::default();
        assert_eq!(damage_shares(&current, &team), None);
        team[0] = Some("1".into());
        team[1] = Some("2".into());
        assert_eq!(damage_shares(&current, &team), Some([0.6, 0.3, 0.1]));
    }

    #[test]
    fn insights_use_patch_damage_and_historical_scaling() {
        let current = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":1,"games":2,
                "damageProfile":{"physical":30,"magic":60,"true":10}}}}
        }}"#,
        )
        .unwrap();
        let history = Dataset::parse(br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":2000,"games":4000,
                "statsByTime":[{"wins":300,"games":1000},null,null,null,{"wins":700,"games":1000}]}}}
        }}"#).unwrap();
        let empty = Team::default();
        assert!(insights(&current, &history, &empty, &empty).is_empty());
        let mut team = Team::default();
        team[0] = Some("1".into());
        close(
            scaling_change(&history, &team, Scoring::default().prior_games()).unwrap(),
            20.0,
        );
        let curve = Scoring::default().scaling(&history, &team);
        close(curve[0].unwrap(), 0.40);
        close(curve[4].unwrap(), 0.60);
        assert_eq!(&curve[1..4], &[None; 3]);
        assert_eq!(Scoring::default().scaling(&history, &empty), [None; 5]);
        let rows = insights(&current, &history, &team, &empty);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].direction, 0);
        assert_eq!(rows[0].message, "Ally team scales well late game");
        let cautious = Scoring {
            risk: 0,
            ..Scoring::default()
        };
        let adjusted = cautious.insights(&current, &history, &team, &empty);
        assert_eq!(adjusted[0].message, "Ally team scales well late game");
        assert_eq!(rows[1].direction, -1);
        assert_eq!(
            rows[1].message,
            "Ally team deals mostly magic damage (60%)"
        );
        let reversed = insights(&current, &current, &empty, &team);
        assert_eq!(reversed.len(), 1);
        assert_eq!(reversed[0].direction, 1);
        assert_eq!(
            reversed[0].message,
            "Enemy team deals mostly magic damage (60%)"
        );
    }

    #[test]
    fn solo_effects_and_difficulty_follow_the_chosen_team() {
        let data = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":5000,"games":10000,
                "matchup":{"0":{"2":{"wins":400,"games":1000}}}}}},
            "2":{"id":"B","name":"B","statsByRole":{"0":{"wins":5000,"games":10000}}},
            "3":{"id":"C","name":"C","statsByRole":{"2":{"wins":5000,"games":10000,
                "matchup":{"2":{"4":{"wins":400,"games":1000}}}}}},
            "4":{"id":"D","name":"D","statsByRole":{"2":{"wins":5000,"games":10000}}}
        }}"#,
        )
        .unwrap();
        let mut team = Team::default();
        let mut enemy = Team::default();
        team[0] = Some("1".into());
        enemy[0] = Some("2".into());
        let rows = insights(&data, &data, &team, &enemy);
        assert_eq!(rows[0].message, "A holds a 46.67% winrate against B");
        assert!(rows[1].message.contains("Top"));
        team[2] = Some("3".into());
        enemy[2] = Some("4".into());
        let rows = insights(&data, &data, &team, &enemy);
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|row| row.direction == -1));
        assert!(rows[2].message.contains("Both solo lanes"));
        let reversed = insights(&data, &data, &enemy, &team);
        assert_eq!(reversed.len(), 2);
        assert!(reversed.iter().all(|row| row.direction == 1));
        assert_eq!(reversed[0].message, "B holds a 53.33% winrate against A");
    }

    #[test]
    fn bot_synergy_reverses_direction_but_not_the_duos_effect() {
        let data = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"3":{"wins":5000,"games":10000,
                "synergy":{"4":{"2":{"wins":800,"games":1000}}}}}},
            "2":{"id":"B","name":"B","statsByRole":{"4":{"wins":5000,"games":10000}}}
        }}"#,
        )
        .unwrap();
        let empty = Team::default();
        let mut team = Team::default();
        team[3] = Some("1".into());
        team[4] = Some("2".into());
        let ally = insights(&data, &data, &team, &empty);
        assert_eq!(ally[0].direction, 1);
        assert_eq!(ally[0].message, "Ally bot lane has strong synergy (60.0%)");
        let enemy = insights(&data, &data, &empty, &team);
        assert_eq!(enemy[0].direction, -1);
        assert_eq!(
            enemy[0].message,
            "Enemy bot lane has strong synergy (60.0%)"
        );
        assert!(enemy[1].message.contains("Critical: 40.00%"));
        let scoring = Scoring {
            risk: 3,
            ..Scoring::default()
        };
        let enemy = scoring.insights(&data, &data, &empty, &team);
        assert_eq!(
            enemy[0].message,
            "Enemy bot lane has strong synergy (65.0%)"
        );
        assert!(enemy[1].message.contains("Critical: 35.00%"));
    }

    #[test]
    fn pair_rows_lookup_numeric_keys_without_rounding() {
        let row: PairRow = serde_json::from_str(
            r#"{"103":{"games":3,"wins":1.125},"2":{"games":0,"wins":null},"10":{"games":4,"wins":2.5}}"#,
        )
        .unwrap();
        assert_eq!(row.get("2").unwrap().wins, 0.0);
        assert_eq!(row.get("10").unwrap().wins, 2.5);
        assert_eq!(row.get("103").unwrap().wins, 1.125);
        assert!(row.get("11").is_none());
        assert!(row.get("unknown").is_none());
    }

    #[test]
    fn pairs_use_history_and_reverse_enemy_losses() {
        let current = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":400,"games":1000}}},
            "2":{"id":"B","name":"B","statsByRole":{"1":{"wins":500,"games":1000}}}
        }}"#,
        )
        .unwrap();
        let history = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":6000,"games":10000,
                "synergy":{"1":{"2":{"wins":800,"games":1000}}},
                "matchup":{"1":{"2":{"wins":700,"games":1000}}}
            }}},
            "2":{"id":"B","name":"B","statsByRole":{"1":{"wins":5000,"games":10000,
                "matchup":{"0":{"1":{"wins":100,"games":1000}}}
            }}}
        }}"#,
        )
        .unwrap();
        let empty = Team::default();
        let mut a = Team::default();
        let mut b = Team::default();
        a[0] = Some("1".into());
        b[1] = Some("2".into());
        // Both patch-adjusted champions are neutral. Pair baseline odds are 3:2.
        // Matchup posterior is 1400/2000; dividing its odds by 3:2 gives 14:9.
        let mut rows = vec![];
        let summary = analyze(&current, &history, &a, &b, |row| rows.push(row));
        assert_eq!(rows.len(), 2);
        assert!(matches!(rows[1].factor, Factor::Matchup(0, 1)));
        close(rows[1].games, 1000.0);
        close(rows[1].rate, 14.0 / 23.0);
        close(summary.matchups, summary.overall);
        close(winrate(&current, &history, &a, &b), 14.0 / 23.0);
        close(winrate(&current, &history, &b, &a), 9.0 / 23.0);
        a[1] = b[1].clone();
        // One-sided duo report: (400 + 600) / (500 + 1000), odds ratio 4:3.
        let summary = analyze(&current, &history, &a, &empty, |row| {
            if let Factor::Duo(0, 1) = row.factor {
                close(row.games, 500.0);
                close(row.rate, 4.0 / 7.0);
            }
        });
        close(summary.duos, 4.0 / 7.0);
        close(winrate(&current, &history, &a, &empty), 4.0 / 7.0);
        close(winrate(&current, &history, &empty, &a), 3.0 / 7.0);
    }

    #[test]
    fn ignoring_champions_keeps_historical_pair_baselines_on_both_sides() {
        let data = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"wins":6000,"games":10000,
                "synergy":{"1":{"2":{"wins":800,"games":1000}}},
                "matchup":{"1":{"2":{"wins":800,"games":1000}}}
            }}},
            "2":{"id":"B","name":"B","statsByRole":{"1":{"wins":5000,"games":10000}}}
        }}"#,
        )
        .unwrap();
        let scoring = Scoring {
            risk: 3,
            ignore_champion_winrates: true,
            ..Scoring::default()
        };
        let empty = Team::default();
        let mut a = Team::default();
        let mut b = Team::default();
        a[0] = Some("1".into());
        b[1] = Some("2".into());
        close(scoring.winrate(&data, &data, &a, &empty), 0.5);
        close(scoring.winrate(&data, &data, &empty, &a), 0.5);
        // Each one-sided report gives 400/500; the 60% prior adds 300/500.
        // Divide posterior odds 7:3 by baseline odds 3:2 to get 14:9.
        let mut factors = Vec::new();
        let summary = scoring.analyze(&data, &data, &a, &b, |row| factors.push(row.factor));
        assert!(matches!(factors.as_slice(), [Factor::Matchup(0, 1)]));
        close(summary.champions, 0.5);
        close(summary.overall, 14.0 / 23.0);
        a[1] = b[1].clone();
        factors.clear();
        let summary = scoring.analyze(&data, &data, &a, &empty, |row| factors.push(row.factor));
        assert!(matches!(factors.as_slice(), [Factor::Duo(0, 1)]));
        close(summary.overall, 14.0 / 23.0);
        close(scoring.winrate(&data, &data, &empty, &a), 9.0 / 23.0);
    }

    #[test]
    fn excludes_taken_keys_filled_roles_and_low_weekly_volume() {
        let data = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"2":{"wins":20000,"games":40000}}},
            "2":{"id":"B","name":"B","statsByRole":{"2":{"wins":20000,"games":40000}}},
            "3":{"id":"C","name":"C","statsByRole":{
                "0":{"wins":20000,"games":40000},"1":{"wins":16071,"games":32142},
                "2":{"wins":16071.5,"games":32143},"3":{"wins":22000,"games":40000}
            }}
        }}"#,
        )
        .unwrap();
        let mut team = Team::default();
        let mut enemy = Team::default();
        team[0] = Some("1".into());
        enemy[2] = Some("2".into());
        let result = suggestions(&data, &data, &team, &enemy);
        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|s| s.key == "3"));
        assert_eq!((result[0].role, result[1].role), (3, 2));
        assert_eq!((result[0].tier, result[1].tier), ("S+", "S"));
        team[3] = Some("3".into());
        assert!(suggestions(&data, &data, &team, &enemy).is_empty());
    }

    #[test]
    fn highlights_only_pairs_involving_the_candidate() {
        let mut duo = None;
        let mut matchup = None;
        for (factor, rate, games) in [
            (Factor::Duo(0, 1), 0.9, 100.),
            (Factor::Duo(0, 2), 0.52, 100.),
            (Factor::Duo(2, 4), 0.47, 100.),
            (Factor::Matchup(0, 2), 0.8, 100.),
            (Factor::Matchup(2, 3), 0.51, 100.),
            (Factor::Matchup(2, 4), 0.46, 0.),
        ] {
            highlight(
                2,
                Contribution {
                    factor,
                    rate,
                    games,
                    sample: Stats {
                        wins: games * rate,
                        games,
                    },
                    expected: 0.0,
                },
                &mut duo,
                &mut matchup,
            );
        }
        let duo = duo.unwrap();
        let matchup = matchup.unwrap();
        assert_eq!(duo.role, 4);
        close(duo.rate, 0.47);
        assert_eq!(matchup.role, 3);
        close(matchup.rate, 0.51);
    }

    #[test]
    fn tiers_compare_to_each_tier_leader_and_stop_at_d() {
        let mut rows = [0.60, 0.59, 0.58, 0.56, 0.54, 0.52, 0.50].map(|winrate| Suggestion {
            key: String::new(),
            role: 0,
            tier: "",
            winrate,
            champions: 0.0,
            duos: 0.0,
            matchups: 0.0,
            games: 0.0,
            duo: None,
            matchup: None,
        });
        assign_tiers(&mut rows);
        assert_eq!(rows.map(|s| s.tier), ["S", "S", "A", "B", "C", "D", "D"]);
    }

    #[test]
    fn prediction_uses_display_order_for_ties_and_ignores_empty_locks() {
        let data = Dataset::parse(br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"games":5,"wins":2},"2":{"games":5,"wins":2}}},
            "2":{"id":"B","name":"B","statsByRole":{"0":{"games":5,"wins":2},"2":{"games":5,"wins":2}}}
        }}"#).unwrap();
        let mut team = [Some("2".into()), None, Some("1".into()), None, None];
        let (best, probs) = data.predict_roles_in_order(&team, [false; 5], [2, 1, 0, 3, 4]);
        assert_eq!(best[0].as_deref(), Some("1"));
        assert_eq!(best[2].as_deref(), Some("2"));
        assert_eq!(probs["1"], [(0, 0.5), (2, 0.5)]);
        assert_eq!(probs["2"], [(2, 0.5), (0, 0.5)]);
        assert_eq!(
            data.predict(&team, [true, false, false, false, false]),
            team
        );
        team[0] = None;
        let (best, probs) = data.predict_roles(&team, [true, false, false, false, false]);
        assert_eq!(best[0].as_deref(), Some("1"));
        assert_eq!(probs["1"], [(0, 0.5), (2, 0.5)]);
    }

    #[test]
    fn unsupported_predictions_preserve_slots_without_inventing_confidence() {
        let data = Dataset::parse(
            br#"{"version":"1","championData":{
            "1":{"id":"A","name":"A","statsByRole":{"0":{"games":0,"wins":0}}},
            "2":{"id":"B","name":"B","statsByRole":{"0":{"games":5,"wins":2}}},
            "3":{"id":"C","name":"C","statsByRole":{"0":{"games":8,"wins":4}}}
        }}"#,
        )
        .unwrap();
        let mut team = [None, None, Some("1".into()), None, None];
        let (best, probs) = data.predict_roles(&team, [false; 5]);
        assert_eq!(best, team);
        assert!(probs["1"].is_empty());
        team[1] = Some("2".into());
        team[4] = Some("3".into());
        let (best, probs) = data.predict_roles(&team, [false, false, true, false, false]);
        assert_eq!(best, team);
        assert_eq!(probs["1"], [(2, 1.0)]);
        assert!(probs["2"].is_empty() && probs["3"].is_empty());
    }

    #[test]
    fn predicts_role_probabilities_for_flex_champions() {
        let data = Dataset::parse(
            br#"{"version":"1","championData":{
                "1":{"id":"A","name":"Flex","statsByRole":{
                    "0":{"games":300,"wins":150},
                    "2":{"games":700,"wins":350}
                }},
                "2":{"id":"B","name":"Mid","statsByRole":{
                    "0":{"games":100,"wins":50},
                    "2":{"games":1000,"wins":500}
                }}
            }}"#,
        )
        .unwrap();
        let mut team = Team::default();
        team[0] = Some("1".into());
        team[2] = Some("2".into());
        let (predicted, probabilities) = data.predict_roles(&team, [false; 5]);
        assert_eq!(predicted[0].as_deref(), Some("1"));
        assert_eq!(predicted[2].as_deref(), Some("2"));
        let flex = &probabilities["1"];
        assert_eq!(flex[0].0, 0);
        assert!((flex[0].1 - 300.0 / 370.0).abs() < 1e-9);
        assert_eq!(flex[1].0, 2);
        assert!((flex[1].1 - 70.0 / 370.0).abs() < 1e-9);
        let mid = &probabilities["2"];
        assert_eq!(mid[0].0, 2);
        assert!((mid[0].1 - 300.0 / 370.0).abs() < 1e-9);
        assert_eq!(mid[1].0, 0);
        assert!((mid[1].1 - 70.0 / 370.0).abs() < 1e-9);
    }
}
