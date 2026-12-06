use super::*;
use crate::dos::{self, BiosKey, Scripted};

fn game() -> Return {
    let mut g = Return::new(Dos::headless(vec![]));
    g.color = true;
    g
}

/// Every level procedure in the source parses into statements the port
/// understands, every random level builds, and each has one player.
#[test]
fn every_level_builds() {
    let g = game();
    for n in 1..=BOTTOM as i32 {
        if Return::has_level_procedure(n) {
            assert!(g.source.contains_key(&format!("level{n}")), "level{n} missing from the source");
        }
    }
    let mut g = game();
    g.difficulty = 5;
    g.init_screen();
    g.define_levels();
    for n in 1..=BOTTOM as i32 {
        if !Return::has_level_procedure(n) {
            assert_eq!(g.df[n as usize].len(), 192, "DF[{n}]");
        }
        g.level = n;
        g.next_level();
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
        assert_eq!(g.pf(g.px, g.py), 40, "level {n}");
    }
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
    // the lower-case letters of "return#to#gemwhip" are drawn in capitals
    assert!(text.contains("RETURN"), "{text}");
    assert!(text.contains("GEMWHIP"), "{text}");
    assert!(!text.contains("KROZ"), "{text}");
    assert!(text.contains("SCOTT"), "{text}");
    assert_eq!(g.slow, 142);
    assert_eq!(g.fast, 234);
}

#[test]
fn level_procedures_set_their_extras() {
    let mut g = game();
    g.define_levels();
    g.level_procedure(7);
    assert_eq!(g.t[8], 75);
    g.level_procedure(13);
    assert!(g.lava_flow);
    assert_eq!(g.lava_rate, 12);
    assert_eq!(g.slow, 143);
    g.level_procedure(17);
    assert_eq!(g.fast, 9);
    assert_eq!(g.t[3], 1700);
}

fn keys(at: &mut u64, ks: &[BiosKey], gap: u64) -> Vec<Scripted> {
    ks.iter()
        .map(|&key| {
            *at += gap;
            Scripted { at: *at, key }
        })
        .collect()
}

/// Through the opening questions and title screens into level 1, then
/// walking and whipping until the script runs out.
#[test]
fn plays_from_the_start() {
    let mut at = 0;
    // colour, fast PC, the difficulty question, "Press any key."
    let mut script = keys(
        &mut at,
        &[BiosKey::ch(b'c'), BiosKey::ch(b'f'), BiosKey::ch(b'n'), BiosKey::ch(b' ')],
        2_000_000,
    );
    // the menu's B, and "Press any key to begin this level."
    script.extend(keys(&mut at, &[BiosKey::ch(b'b')], 3_000_000));
    script.extend(keys(&mut at, &[BiosKey::ch(b' ')], 8_000_000));
    let walk = [dos::RIGHT, dos::RIGHT, dos::DOWN, dos::LEFT, BiosKey::ch(b'w'), dos::UP, dos::RIGHT, dos::PGDN];
    for _ in 0..30 {
        script.extend(keys(&mut at, &walk, 150_000));
    }
    let mut g = Return::new(Dos::headless(script));
    assert!(play(&mut g));
    assert!(g.d.out_of_keys, "the game stopped before the script ran out");
    assert!(g.fast_pc);
    assert_eq!(g.difficulty, 8);
    assert!(g.level >= 1);
    // the whip keys reached Player_Move (a Novice starts with 10)
    assert!(g.whips < 10 || g.level > 1, "whips {}", g.whips);
    let text = g.d.sh.screen().text();
    assert!(text.contains("Score"), "{text}");
    assert!(text.contains("Teleports"), "{text}");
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

#[test]
fn high_scores_start_with_the_pascal_table() {
    let mut g = game();
    g.load_high_scores();
    assert_eq!(g.hs_list[1].name, "Scott Miller");
    assert_eq!(g.hs_list[2].high_score, 4281);
    assert_eq!(g.hs_list[15].name, "-----");
    assert!(g.d.files.read("RETURN.HS").is_some());
}
