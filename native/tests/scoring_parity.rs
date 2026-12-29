use draftgap_native::draft::{Dataset, Scoring, Team};
use ring::digest::{digest, SHA256};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Reference {
    hashes: HashMap<String, String>,
    patch: Dataset,
    days: Dataset,
    small: Vec<Case>,
    full: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    team: Team,
    enemy: Team,
    risk: usize,
    ignore: bool,
    #[serde(rename = "minGames")]
    min_games: u32,
    summary: [f64; 4],
    scaling: Option<[f64; 5]>,
    rows: Vec<(String, usize, String, [f64; 4])>,
}

fn reference() -> Reference {
    serde_json::from_str(include_str!("reference.json")).unwrap()
}

fn check(label: &str, actual: &[f64], expected: &[f64]) {
    for (i, (a, e)) in actual.iter().zip(expected).enumerate() {
        assert!((a - e).abs() < 1e-12, "{label} metric {i}: {a} != {e}");
    }
}

fn compare(patch: &Dataset, days: &Dataset, cases: Vec<Case>) {
    assert!(!cases.is_empty());
    for case in cases {
        let name = case.name;
        let scoring = Scoring {
            risk: case.risk,
            ignore_champion_winrates: case.ignore,
            min_games: case.min_games,
        };
        let s = scoring.analyze(patch, days, &case.team, &case.enemy, |_| {});
        check(
            &name,
            &[s.overall, s.champions, s.matchups, s.duos],
            &case.summary,
        );
        if let Some(expected) = case.scaling {
            let buckets = scoring.scaling_buckets(days, &case.team);
            let reconstructed = buckets.map(|bucket| {
                for (slot, rating) in case.team.iter().zip(bucket.ratings) {
                    assert_eq!(slot.is_some(), rating.is_some(), "{name} scaling role");
                }
                draftgap_native::draft::rating_to_winrate(bucket.ratings.iter().flatten().sum())
            });
            check(
                &format!("{name} scaling components"),
                &reconstructed,
                &expected,
            );
            check(
                &format!("{name} scaling"),
                &scoring.scaling(days, &case.team).map(Option::unwrap),
                &expected,
            );
        }
        let rows = scoring.suggestions(patch, days, &case.team, &case.enemy);
        assert_eq!(rows.len(), case.rows.len(), "{name} count");
        for (index, (row, (key, role, tier, metrics))) in rows.iter().zip(case.rows).enumerate() {
            assert_eq!(
                (&row.key, row.role, row.tier),
                (&key, role, tier.as_str()),
                "{name} rank {}",
                index + 1
            );
            check(
                &format!("{name} {key}/{role}"),
                &[row.winrate, row.champions, row.matchups, row.duos],
                &metrics,
            );
        }
    }
}

#[test]
fn baseline_460_offline() {
    let data = reference();
    compare(&data.patch, &data.days, data.small);
}

#[test]
#[ignore = "requires the exact Milestone A datasets in native/target"]
fn baseline_460_full_roster() {
    let data = reference();
    let load = |name: &str| {
        let bytes = std::fs::read(format!("target/{name}.json")).unwrap();
        let hash: String = digest(&SHA256, &bytes)
            .as_ref()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(hash, data.hashes[name], "{name} differs from Milestone A");
        Dataset::parse(&bytes).unwrap()
    };
    compare(&load("current-patch"), &load("30-days"), data.full);
}
