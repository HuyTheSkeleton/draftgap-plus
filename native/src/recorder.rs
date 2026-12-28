//! Optional, local diagnostic for one match. Only aggregate transitions leave the UI thread.
use crate::{settings, Board, DraftWindow, Event};
use slint::Model;
use std::{
    fs::{self, File},
    io::{self, Write},
    sync::mpsc::{self, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(2 * 60 * 60);

// Never serialize an Event, a Board, or strings from the client.
#[derive(Debug, PartialEq)]
pub enum Transition {
    Offline,
    Lobby,
    Game,
    Draft {
        allies: usize,
        enemies: usize,
        bans: usize,
        hovers: usize,
        local_locked: bool,
        order_changed: bool,
        picks_redistributed: bool,
    },
}

impl Transition {
    pub fn new(previous: Option<&Event>, next: &Event) -> Self {
        match next {
            Event::Offline => Self::Offline,
            Event::Lobby => Self::Lobby,
            Event::InGame => Self::Game,
            Event::Draft {
                allies,
                enemies,
                bans,
                hovers,
                live,
                ..
            } => {
                let (order_changed, picks_redistributed) = match previous {
                    Some(Event::Draft {
                        live: old,
                        allies: a,
                        enemies: e,
                        ..
                    }) => {
                        let moved = [(a, allies), (e, enemies)].iter().any(|(before, after)| {
                            before != after
                                && before.iter().all(|pick| after.contains(pick))
                                && after.iter().all(|pick| before.contains(pick))
                        });
                        (old.cells != live.cells, moved)
                    }
                    _ => (false, false),
                };
                Self::Draft {
                    allies: allies.iter().flatten().count(),
                    enemies: enemies.iter().flatten().count(),
                    bans: bans.len(),
                    hovers: hovers.iter().flatten().flatten().count(),
                    local_locked: live.local_slot().is_some_and(|slot| allies[slot].is_some()),
                    order_changed,
                    picks_redistributed,
                }
            }
        }
    }
}

struct Sample {
    elapsed: Duration,
    transition: Transition,
    rows: usize,
    manual: bool,
    auto_minimize: bool,
    app_minimized: bool,
}

pub struct Recorder(Instant, Sender<Sample>);

impl Recorder {
    pub fn record(&self, transition: Transition, w: &DraftWindow, board: &Board) {
        let _ = self.1.send(Sample {
            elapsed: self.0.elapsed(),
            transition,
            rows: w.get_rows().row_count(),
            manual: !w.get_live() && board.displayed == board.manual,
            auto_minimize: w.get_auto_minimize(),
            app_minimized: w.get_game_minimized(),
        });
    }
}

pub fn start() -> Option<(Recorder, JoinHandle<()>)> {
    if !std::env::args_os().any(|arg| arg == "--record-draft") {
        return None;
    }
    let dir = settings::path()?.with_file_name("diagnostics");
    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    let worker = thread::spawn(move || {
        let _ = (|| -> io::Result<()> {
            fs::create_dir_all(&dir)?;
            let name = format!("draft-{}.log", chrono::Utc::now().timestamp_millis());
            let mut log = File::create_new(dir.join(name))?;
            writeln!(log, "DraftGap+ aggregate transitions (elapsed seconds)")?;
            let mut in_game = false;
            while let Ok(sample) = rx.recv_timeout(LIMIT.saturating_sub(start.elapsed())) {
                let Sample {
                    elapsed,
                    transition,
                    rows,
                    manual,
                    auto_minimize,
                    app_minimized,
                } = sample;
                if elapsed >= LIMIT {
                    break;
                }
                writeln!(log, "{}s {transition:?} rows={rows} manual={manual} auto_minimize={auto_minimize} app_minimized={app_minimized}", elapsed.as_secs())?;
                if in_game && matches!(transition, Transition::Lobby | Transition::Draft { .. }) {
                    break;
                }
                in_game |= transition == Transition::Game;
            }
            writeln!(log, "Stopped")
        })();
    });
    Some((Recorder(start, tx), worker))
}

#[cfg(test)]
mod tests {
    use super::*;
    use draftgap_native::league::Live;

    #[test]
    fn reports_counts_and_changes_without_champion_or_cell_ids() {
        let mut event = Event::Draft {
            live: Live {
                local: Some(987654),
                cells: [[Some(987654), Some(123456), None, None, None], [None; 5]],
                ..Live::default()
            },
            allies: [
                Some("champ-a".into()),
                Some("champ-b".into()),
                None,
                None,
                None,
            ],
            enemies: [Some("enemy".into()), None, None, None, None],
            bans: vec!["ban-id".into()],
            hovers: Default::default(),
            assigned: Default::default(),
        };
        let old = event.clone();
        if let Event::Draft {
            allies,
            live,
            hovers,
            ..
        } = &mut event
        {
            live.cells[0].swap(0, 1);
            allies.swap(0, 1);
            hovers[0][2] = Some("intent".into());
        }
        let change = Transition::new(Some(&old), &event);
        assert_eq!(
            change,
            Transition::Draft {
                allies: 2,
                enemies: 1,
                bans: 1,
                hovers: 1,
                local_locked: true,
                order_changed: true,
                picks_redistributed: true
            }
        );
        let line = format!("{change:?}");
        for private in [
            "987654", "123456", "champ-a", "champ-b", "enemy", "ban-id", "intent",
        ] {
            assert!(!line.contains(private));
        }
    }
}
