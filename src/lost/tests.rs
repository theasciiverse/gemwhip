use super::*;
use crate::dos::{self, BiosKey, Scripted};

fn game() -> Lost {
    let mut g = Lost::new(Dos::headless(vec![]));
    g.color = true;
    g
}

/// Every level procedure in the source parses into statements the port
/// understands, and every random level builds.
#[test]
fn every_level_builds() {
    for n in 1..=75 {
        if Lost::has_level_procedure(n) {
            assert!(g_has(&format!("level{n}")), "level{n} missing from the source");
        }
    }
    let mut g = game();
    g.difficulty = 5;
    g.init_screen();
    g.define_levels();
    for n in 1..=75 {
        g.level = n;
        g.next_level();
        g.special_conditions();
        // a player somewhere on the field
        let mut players = 0;
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if g.pf(x, y) == 40 {
                    players += 1;
                }
            }
        }
        assert_eq!(players, 1, "level {n} has {players} players");
        assert!((XBOT..=XTOP).contains(&g.px) && (YBOT..=YTOP).contains(&g.py), "level {n}");
    }
}

fn g_has(name: &str) -> bool {
    game().source.contains_key(name)
}

#[test]
fn level_one_matches_the_source() {
    let mut g = game();
    g.difficulty = 5;
    g.init_screen();
    g.define_levels();
    g.level = 1;
    g.next_level();
    g.display_playfield();
    let text = g.d.sh.screen().text();
    assert!(text.contains("YOUR"), "{text}");
    assert!(text.contains("STORAGE"), "{text}");
}

fn keys(at: &mut u64, ks: &[BiosKey], gap: u64) -> Vec<Scripted> {
    ks.iter()
        .map(|&key| {
            *at += gap;
            Scripted { at: *at, key }
        })
        .collect()
}

/// Through the opening questions and title screens into level 1, then a
/// minute of walking and whipping: no panic, and the game is still there.
#[test]
fn plays_from_the_start() {
    let mut at = 0;
    let mut script = keys(
        &mut at,
        &[BiosKey::ch(b'c'), BiosKey::ch(b'f'), BiosKey::ch(b' '), BiosKey::ch(b'n'), BiosKey::ch(b' ')],
        2_000_000,
    );
    script.extend(keys(&mut at, &[BiosKey::ch(b' '), BiosKey::ch(b'b')], 3_000_000));
    script.extend(keys(&mut at, &[BiosKey::ch(b' ')], 8_000_000));
    let walk = [dos::RIGHT, dos::RIGHT, dos::DOWN, dos::LEFT, BiosKey::ch(b'w'), dos::UP, dos::RIGHT, dos::PGDN];
    for _ in 0..40 {
        script.extend(keys(&mut at, &walk, 150_000));
    }
    let mut g = Lost::new(Dos::headless(script));
    assert!(play(&mut g));
    assert!(g.d.out_of_keys, "the game stopped before the script ran out");
    assert!(g.level >= 1);
    let text = g.d.sh.screen().text();
    assert!(text.contains("Score"), "{text}");
}

#[test]
fn save_and_restore_round_trip() {
    let s = SaveStuff {
        level: 12,
        score: 345,
        gems: 20,
        whips: 3,
        teleports: 1,
        keys: 0,
        whip_power: 2,
        difficulty: 5,
        px: 10,
        py: 11,
        found: vec![1, 4, 44],
        mix_up: true,
    };
    assert_eq!(SaveStuff::parse(s.to_text().as_bytes()), Some(s));
    assert_eq!(SaveStuff::parse(b"rubbish"), None);
}
