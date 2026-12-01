use game_hub::core::{
    game::overlaps,
    input::{can_bind, names, Bindings},
    save::{record, Save, Store},
};
use game_hub::games::CATALOG;
#[test]
fn input_aliases_are_unique_for_each_active_party() {
    let keys = Bindings::new();
    for n in 2..=4 {
        let mut seen = std::collections::HashSet::new();
        for p in 0..n {
            for a in 0..6 {
                for k in names(p, a, n, &keys) {
                    assert!(seen.insert(k));
                }
            }
        }
    }
    assert!(names(1, 4, 2, &keys).contains(&"K".to_owned()));
    assert!(!names(1, 4, 4, &keys).contains(&"K".to_owned()));
    assert!(!can_bind(2, 0, "Up", &keys));
    assert!(!can_bind(0, 4, "Escape", &keys));
    assert!(can_bind(0, 4, "Z", &keys));
}
#[test]
fn collision_requires_positive_area() {
    assert!(overlaps((0., 0., 4., 4.), (3., 3., 2., 2.)));
    assert!(!overlaps((0., 0., 4., 4.), (4., 1., 2., 2.)));
}
#[test]
fn backup_round_trip_and_invalid_import_preserves_save() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store {
        root: tmp.path().into(),
    };
    let mut s = Save::default();
    s.settings.english = true;
    s.settings.keys.insert("0.4".into(), "Z".into());
    record(&mut s.highscores, "snake", 2, &[4, 8]);
    record(&mut s.highscores, "snake", 2, &[1, 0]);
    store.replace(&s).unwrap();
    store.export(&s).unwrap();
    store.replace(&Save::default()).unwrap();
    assert_eq!(store.import().unwrap(), s);
    assert_eq!(store.load().unwrap(), s);
    assert_eq!(s.highscores["snake:2"], 8);
    std::fs::write(store.backup(), b"{").unwrap();
    assert!(store.import().is_err());
    assert_eq!(store.load().unwrap(), s);
}
#[test]
fn unfinished_save_is_recovered() {
    let tmp = tempfile::tempdir().unwrap();
    let store = Store {
        root: tmp.path().into(),
    };
    let mut s = Save::default();
    s.settings.muted = true;
    std::fs::write(
        store.root.join("pending.json"),
        serde_json::to_vec(&s).unwrap(),
    )
    .unwrap();
    assert_eq!(store.load().unwrap(), s);
    assert!(!store.root.join("pending.json").exists());
}
#[test]
fn registered_games_accept_their_lobby_and_freeze_during_pause() {
    use game_hub::core::input::PlayerFrame;
    for e in CATALOG {
        for &n in e.modes {
            let mut game = e.start(n, 1);
            let frames = vec![PlayerFrame::default(); n];
            game.handle_input(&frames);
            let initial_score = game.get_score().to_vec();
            game.pause();
            for _ in 0..9000 {
                game.update(1. / 60.);
            }
            assert!(!game.is_game_over());
            assert_eq!(game.get_score(), initial_score);
            game.resume();
            game.update(1. / 60.);
        }
    }
}

#[test]
fn catalog_covers_all_party_sizes_and_history_filters() {
    use game_hub::games::Era;
    for seats in 1..=4 {
        assert!(CATALOG.iter().any(|e| e.modes.contains(&seats)));
    }
    for era in Era::ALL {
        assert!(CATALOG.iter().any(|e| e.era == era));
    }
    let ids: std::collections::HashSet<_> = CATALOG.iter().map(|e| e.id).collect();
    assert_eq!(ids.len(), CATALOG.len());
}

#[test]
fn invalid_writes_and_backups_preserve_existing_files() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store {
        root: dir.path().into(),
    };
    let mut save = Save::default();
    record(&mut save.highscores, "caro", 2, &[1, 0]);
    store.replace(&save).unwrap();
    store.export(&save).unwrap();
    let mut invalid = save.clone();
    invalid.highscores.insert("caro:9".into(), 800);
    assert!(store.scores(&invalid.highscores).is_err());
    assert!(store.export(&invalid).is_err());
    assert_eq!(store.import().unwrap(), save);
    std::fs::write(store.backup(), vec![b' '; 65_537]).unwrap();
    assert!(store.import().is_err());
    assert_eq!(store.load().unwrap(), save);
}

#[test]
fn seeded_rounds_are_repeatable_in_every_supported_mode() {
    use game_hub::core::{clock::STEP, game::next_random, input::PlayerFrame};
    for entry in CATALOG {
        for &seats in entry.modes {
            let mut a = entry.start(seats, 8128);
            let mut b = entry.start(seats, 8128);
            let mut sequence = 1147;
            let mut frames = vec![PlayerFrame::default(); seats];
            for tick in 0..1800 {
                for frame in &mut frames {
                    let mask = next_random(&mut sequence);
                    for action in 0..6 {
                        let down = mask & (1 << action) != 0;
                        frame.pressed[action] = down && !frame.held[action];
                        frame.held[action] = down;
                    }
                }
                for game in [&mut a, &mut b] {
                    game.handle_input(&frames);
                    game.update(STEP);
                }
                assert_eq!(
                    a.round().result,
                    b.round().result,
                    "{} {seats}P tick {tick}",
                    entry.id
                );
                assert_eq!(a.get_score(), b.get_score());
                assert_eq!(a.get_score().len(), seats);
                assert_eq!(a.round().cues, b.round().cues);
                a.round_mut().cues.clear();
                b.round_mut().cues.clear();
                if a.is_game_over() {
                    break;
                }
            }
        }
    }
}
