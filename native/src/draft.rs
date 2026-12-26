//! Draft scoring for the generated (already rank-adjusted) JSON datasets.
use serde::Deserialize;
use std::collections::BTreeMap;

/// Champion keys in top, jungle, middle, bottom, support order.
pub type Team = [Option<String>; 5];

const PRIOR_GAMES: f64 = 1000.0; // Medium risk
const MIN_WEEKLY_GAMES: f64 = 7500.0;

#[derive(Debug, Deserialize)]
pub struct Dataset {
    pub version: String,
    #[serde(rename = "championData")]
    pub champions: BTreeMap<String, Champion>,
}

#[derive(Debug, Deserialize)]
pub struct Champion {
    pub id: String,
    pub name: String,
    #[serde(rename = "statsByRole")]
    roles: BTreeMap<usize, RoleData>,
}

type PairTable = BTreeMap<usize, BTreeMap<String, Stats>>;

#[derive(Debug, Deserialize)]
struct RoleData {
    #[serde(flatten)]
    stats: Stats,
    #[serde(default, rename = "damageProfile")]
    damage: Option<Damage>,
    #[serde(default)]
    synergy: PairTable,
    #[serde(default)]
    matchup: PairTable,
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

    pub fn predict(&self, team: &Team, fixed: [bool; 5]) -> Team {
        // The denominator (total games per champion) is constant across permutations.
        fn search(
            data: &Dataset,
            trial: &mut Team,
            free: &mut [usize],
            score: f64,
            best: &mut (f64, Team),
        ) {
            if free.is_empty() {
                if score > best.0 {
                    *best = (score, trial.clone());
                }
                return;
            }
            let role = free[0];
            for i in 0..free.len() {
                trial.swap(role, free[i]);
                let games = trial[role]
                    .as_ref()
                    .map_or(1.0, |key| data.stats(key, role).games);
                search(data, trial, &mut free[1..], score * games, best);
                trial.swap(role, free[i]);
            }
        }
        let mut free: Vec<_> = (0..5).filter(|&i| !fixed[i]).collect();
        let mut best = (0.0, team.clone());
        search(self, &mut team.clone(), &mut free, 1.0, &mut best);
        best.1
    }

    fn role(&self, key: &str, role: usize) -> Option<&RoleData> {
        self.champions.get(key)?.roles.get(&role)
    }

    fn stats(&self, key: &str, role: usize) -> Stats {
        self.role(key, role)
            .map(|data| data.stats)
            .unwrap_or_default()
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

impl Stats {
    fn rate(self) -> f64 {
        if self.games == 0.0 {
            0.5
        } else {
            self.wins / self.games
        }
    }

    fn adjusted_rating(self, prior: f64) -> f64 {
        rating((self.wins + PRIOR_GAMES * prior) / (self.games + PRIOR_GAMES))
    }
}

struct Pick<'a> {
    key: &'a str,
    role: usize,
    history: Option<&'a RoleData>,
    historical_rating: f64,
    champion_rating: f64,
}

fn picks<'a>(current: &Dataset, history: &'a Dataset, team: &'a Team) -> Vec<Pick<'a>> {
    team.iter()
        .enumerate()
        .filter_map(|(role, slot)| {
            let key = slot.as_deref()?;
            let history = history.role(key, role);
            let prior = history.map_or(0.5, |data| data.stats.rate());
            Some(Pick {
                key,
                role,
                history,
                historical_rating: rating(prior),
                champion_rating: current.stats(key, role).adjusted_rating(prior),
            })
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
            .copied()
            .unwrap_or_default()
    }

    fn evaluate(self, a: &Pick<'_>, b: &Pick<'_>) -> (f64, f64) {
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
            return (0.0, 0.0);
        }
        (
            combined.adjusted_rating(probability(expected)) - expected,
            combined.games,
        )
    }
}

fn team_ratings(team: &[Pick<'_>]) -> (f64, f64) {
    let mut champions = 0.0;
    let mut duos = 0.0;
    for (i, pick) in team.iter().enumerate() {
        champions += pick.champion_rating;
        for partner in &team[i + 1..] {
            duos += Pair::Duo.evaluate(pick, partner).0;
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
}

pub struct Summary {
    pub champions: f64,
    pub duos: f64,
    pub matchups: f64,
    pub overall: f64,
}

// Suggestions use a no-op visitor so ranking never allocates the detail table.
pub fn analyze(
    current: &Dataset,
    history: &Dataset,
    team: &Team,
    enemy: &Team,
    mut visit: impl FnMut(Contribution),
) -> Summary {
    let allies = picks(current, history, team);
    let opponents = picks(current, history, enemy);
    let (enemy_champions, enemy_duos) = team_ratings(&opponents);
    let (mut champions, mut duos, mut matchups) = (0.0, 0.0, 0.0);
    for (i, ally) in allies.iter().enumerate() {
        champions += ally.champion_rating;
        visit(Contribution {
            factor: Factor::Champion(ally.role),
            games: current.stats(ally.key, ally.role).games,
            rate: probability(ally.champion_rating),
        });
        for partner in &allies[i + 1..] {
            let (rating, games) = Pair::Duo.evaluate(ally, partner);
            duos += rating;
            visit(Contribution {
                factor: Factor::Duo(ally.role, partner.role),
                games,
                rate: probability(rating),
            });
        }
        for opponent in &opponents {
            let (rating, games) = Pair::Matchup.evaluate(ally, opponent);
            matchups += rating;
            visit(Contribution {
                factor: Factor::Matchup(ally.role, opponent.role),
                games,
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

pub fn winrate(current: &Dataset, history: &Dataset, team: &Team, enemy: &Team) -> f64 {
    analyze(current, history, team, enemy, |_| {}).overall
}

#[derive(Clone, Debug)]
pub struct Suggestion {
    pub key: String,
    pub role: usize,
    pub tier: &'static str,
    pub winrate: f64,
    pub games: f64,
}

pub fn suggestions(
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
            if slot.is_some() || history.stats(key, role).games / 30.0 * 7.0 < MIN_WEEKLY_GAMES {
                continue;
            }
            trial[role] = Some(key.clone());
            result.push(Suggestion {
                key: key.clone(),
                role,
                tier: "",
                winrate: winrate(current, history, &trial, enemy),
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
    fn tiers_compare_to_each_tier_leader_and_stop_at_d() {
        let mut rows = [0.60, 0.59, 0.58, 0.56, 0.54, 0.52, 0.50].map(|winrate| Suggestion {
            key: String::new(),
            role: 0,
            tier: "",
            winrate,
            games: 0.0,
        });
        assign_tiers(&mut rows);
        assert_eq!(rows.map(|s| s.tier), ["S", "S", "A", "B", "C", "D", "D"]);
    }
}
