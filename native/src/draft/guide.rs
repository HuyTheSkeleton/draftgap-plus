use super::{probability, Dataset, Insight, Pair, Pick, Scoring, Team};
use crate::stats::ROLES;

struct Effect<'a> {
    name: &'a str,
    role: usize,
    delta: f64,
    games: f64,
}

fn direction(delta: f64) -> i32 {
    if delta.abs() < 0.005 {
        0
    } else if delta > 0.0 {
        1
    } else {
        -1
    }
}

fn pair_card(items: &mut Vec<Insight>, title: &str, mut effects: Vec<Effect<'_>>) {
    if effects.is_empty() {
        return;
    }
    effects.sort_by(|a, b| {
        b.delta
            .abs()
            .total_cmp(&a.delta.abs())
            .then_with(|| b.games.total_cmp(&a.games))
    });
    let mut lines = Vec::new();
    let mut names = Vec::new();
    for effect in &effects {
        // A flex pick may qualify in multiple roles. Show its strongest role once.
        if names.contains(&effect.name) {
            continue;
        }
        names.push(effect.name);
        lines.push(format!(
            "{} ({}) {:+.2} pp · {:.0} games",
            effect.name, ROLES[effect.role], effect.delta, effect.games
        ));
        if lines.len() == 2 {
            break;
        }
    }
    items.push(Insight {
        title: title.into(),
        message: lines.join("\n"),
        direction: direction(effects[0].delta),
    });
}

impl Scoring {
    /// Both `team` and the explanation use the selected side's perspective.
    /// For previews the candidate is already in the trial team, never the board.
    pub fn pick_guide(
        self,
        current: &Dataset,
        history: &Dataset,
        team: &Team,
        enemy: &Team,
        role: usize,
        bans: &[String],
    ) -> Vec<Insight> {
        let Some(key) = team.get(role).and_then(Option::as_deref) else {
            return vec![];
        };
        let Some(champion) = current.champions.get(key) else {
            return vec![];
        };
        let selected = Pick::new(current, history, key, role, self);
        let mut without = team.clone();
        without[role] = None;
        let before = self.winrate(current, history, &without, enemy) * 100.0;
        let after = self.winrate(current, history, team, enemy) * 100.0;
        let delta = after - before;
        let mut items = vec![Insight {
            title: format!("{} · {delta:+.2} pp draft impact", champion.name),
            message: format!(
                "Estimated team winrate: {before:.2}% without this pick → {after:.2}% with it."
            ),
            direction: direction(delta),
        }];

        let mut partners = Vec::new();
        let mut counters = Vec::new();
        for (pair, side, positive, negative) in [
            (Pair::Duo, team, "Works well with", "Weaker pairing with"),
            (Pair::Matchup, enemy, "Favorable against", "Watch out for"),
        ] {
            let mut advantages = Vec::new();
            let mut risks = Vec::new();
            for (other_role, other_key) in side.iter().enumerate() {
                let Some(other_key) = other_key.as_deref().filter(|&k| k != key) else {
                    continue;
                };
                let Some(other) = current.champions.get(other_key) else {
                    continue;
                };
                let pick = Pick::new(current, history, other_key, other_role, self);
                let (rating, games) = pair.evaluate(&selected, &pick, self.prior_games());
                let delta = probability(rating) * 100.0 - 50.0;
                if games <= 0.0 || direction(delta) == 0 {
                    continue;
                }
                let effect = Effect {
                    name: &other.name,
                    role: other_role,
                    delta,
                    games,
                };
                if delta > 0.0 {
                    advantages.push(effect);
                } else {
                    risks.push(effect);
                }
            }
            pair_card(&mut items, positive, advantages);
            pair_card(&mut items, negative, risks);
        }

        // Screen open roles by the same weekly volume as suggestions. Evaluate
        // only the selected pair, not hundreds of hypothetical full drafts.
        for (other_key, other) in &current.champions {
            if bans.contains(other_key)
                || team.iter().chain(enemy).flatten().any(|k| k == other_key)
            {
                continue;
            }
            for slot in 0..5 {
                if (team[slot].is_some() && enemy[slot].is_some())
                    || history.stats(other_key, slot).games / 30.0 * 7.0 < f64::from(self.min_games)
                {
                    continue;
                }
                let pick = Pick::new(current, history, other_key, slot, self);
                for (pair, side, effects, sign) in [
                    (Pair::Duo, team, &mut partners, 1.0),
                    (Pair::Matchup, enemy, &mut counters, -1.0),
                ] {
                    if side[slot].is_some() {
                        continue;
                    }
                    let (rating, games) = pair.evaluate(&selected, &pick, self.prior_games());
                    let delta = probability(rating) * 100.0 - 50.0;
                    if games > 0.0 && delta * sign >= 1.0 {
                        effects.push(Effect {
                            name: &other.name,
                            role: slot,
                            delta,
                            games,
                        });
                    }
                }
            }
        }
        pair_card(&mut items, "Possible partners · open roles", partners);
        pair_card(&mut items, "Possible counterpicks · open roles", counters);

        if !self.ignore_champion_winrates {
            let games = current.stats(key, role).games;
            let rate = probability(selected.champion_rating) * 100.0;
            let strength = if rate >= 51.0 {
                "Above average"
            } else if rate <= 49.0 {
                "Below average"
            } else {
                "Near average"
            };
            items.push(Insight {
                title: format!("{} base strength · {strength}", ROLES[role]),
                message: format!("{rate:.2}% adjusted winrate · {games:.0} games this patch"),
                direction: if (rate - 50.0).abs() >= 1.0 {
                    direction(rate - 50.0)
                } else {
                    0
                },
            });
        }
        let mut solo = Team::default();
        solo[role] = Some(key.to_owned());
        let curve = self.scaling(history, &solo);
        if let (Some(early), Some(late)) = (curve[0], curve[4]) {
            items.push(Insight {
                title: format!("{} by game length", champion.name),
                message: format!(
                    "0–20 min: {:+.1} pp · 35+ min: {:+.1} pp vs this pick’s own baseline.",
                    early * 100.0 - 50.0,
                    late * 100.0 - 50.0
                ),
                direction: 0,
            });
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_distinguishes_present_pairs_from_eligible_future_picks() {
        let data = Dataset::parse(br#"{"version":"1","championData":{
            "1":{"id":"A","name":"Anchor","statsByRole":{"2":{"games":60000,"wins":30000,
                "synergy":{"1":{"2":{"games":2000,"wins":1600},"3":{"games":2000,"wins":1500}},"4":{"4":{"games":2000,"wins":1600}}},
                "matchup":{"1":{"2":{"games":2000,"wins":200},"3":{"games":2000,"wins":300}},"4":{"4":{"games":2000,"wins":200}}}
            }}},
            "2":{"id":"B","name":"Partner","statsByRole":{"1":{"games":60000,"wins":30000}}},
            "3":{"id":"C","name":"Rival","statsByRole":{"1":{"games":60000,"wins":30000}}},
            "4":{"id":"D","name":"Rare","statsByRole":{"4":{"games":100,"wins":50}}}
        }}"#).unwrap();
        let scoring = Scoring::default();
        let mut team = Team::default();
        let mut enemy = Team::default();
        assert!(scoring
            .pick_guide(&data, &data, &team, &enemy, 2, &[])
            .is_empty());
        team[2] = Some("1".into());
        let open = scoring.pick_guide(&data, &data, &team, &enemy, 2, &["3".into()]);
        let possible: Vec<_> = open
            .iter()
            .filter(|item| item.title.starts_with("Possible"))
            .collect();
        assert_eq!(possible.len(), 2);
        assert!(possible.iter().all(|item| item.message.contains("Partner")
            && !item.message.contains("Rare")
            && !item.message.contains("Rival")));
        assert_eq!(possible[0].direction, 1);
        assert_eq!(possible[1].direction, -1);
        team[1] = Some("2".into());
        let locked = scoring.pick_guide(&data, &data, &team, &enemy, 2, &[]);
        assert!(!locked
            .iter()
            .any(|item| item.title.starts_with("Possible partners")));
        assert!(locked
            .iter()
            .any(|item| item.title.starts_with("Possible counter")
                && item.message.contains("Rival")
                && !item.message.contains("Partner")));
        enemy[1] = Some("3".into());
        let guide = Scoring {
            ignore_champion_winrates: true,
            ..scoring
        }
        .pick_guide(&data, &data, &team, &enemy, 2, &[]);
        assert!(guide
            .iter()
            .any(|i| i.message.contains("Partner") && i.direction == 1));
        assert!(guide
            .iter()
            .any(|i| i.message.contains("Rival") && i.direction == -1));
        assert!(!guide
            .iter()
            .any(|i| i.title.contains("base strength") || i.title.starts_with("Possible")));
    }
}
