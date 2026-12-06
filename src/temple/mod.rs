//! Temple of Kroz (Scott Miller, 1989), translated from
//! `source/SUPERKZ/TEMPLE`: TEMPLE.PAS (this file and `moves.rs`, which
//! holds its Move), TEMPLE.LEV (`unit.rs`), TEMPLE.TIT (`screens.rs`) and
//! TEMPLE.MON (`monsters.rs`). The level layouts (TEMPLE.LEV's `Level1`
//! to `Level20` and `Define_Levels`) are read from the Pascal source
//! itself (`crate::pascal`).
//!
//! The translation keeps the Pascal's names, order and quirks; Pascal
//! globals are fields, `random` is Turbo Pascal's, and every write, tone
//! and delay goes through the emulated PC in `crate::dos`.

mod monsters;
mod moves;
mod screens;
mod unit;

use crate::dos::{Dos, Halt};
use crate::pascal::{self, Stmt};
use std::collections::HashMap;

pub const ID: &str = "gemwhip-temple";
pub const TITLE: &str = "Temple of Gemwhip";

const TEMPLE_LEV: &[u8] = include_bytes!("../../source/SUPERKZ/TEMPLE/TEMPLE.LEV");

// The objects' characters (TEMPLE.PAS's constants).
pub const BLOCK: u8 = 178;
pub const WHIP: u8 = 244;
pub const STAIRS: u8 = 240;
pub const CHEST: u8 = 67;
pub const SLOW_TIME: u8 = 232;
pub const GEM: u8 = 4;
pub const INVISIBLE: u8 = 173;
pub const TELEPORT: u8 = 24;
pub const KEY: u8 = 140;
pub const DOOR: u8 = 236;
pub const WALL: u8 = 219;
pub const SPEED_TIME: u8 = 233;
pub const TRAP: u8 = 249;
pub const RIVER: u8 = 247;
pub const POWER: u8 = 9;
pub const FOREST: u8 = 176;
pub const TREE: u8 = 177;
pub const BOMB: u8 = 157;
pub const LAVA: u8 = 178;
pub const PIT: u8 = 176;
pub const GRAIL: u8 = 5;
pub const TUNNEL: u8 = 239;
pub const FREEZE: u8 = 159;
pub const NUGGET: u8 = 15;
pub const ZAP: u8 = 30;
pub const CREATE: u8 = 31;
pub const GENERATOR: u8 = 6;
pub const MBLOCK: u8 = 178;
pub const PLAYER: u8 = 2;
pub const TABLET: u8 = 254;
pub const ZBLOCK: u8 = 178;
pub const CHANCE: u8 = 63;
pub const STATUE: u8 = 1;
pub const OSPELL1: u8 = 127;
pub const GBLOCK: u8 = 178;

pub const TOT_OBJECTS: usize = 64;

// TEMPLE.LEV's constants.
pub const BOTTOM: usize = 20;
pub const XBOT: i32 = 2;
pub const XTOP: i32 = 65;
pub const YBOT: i32 = 2;
pub const YTOP: i32 = 24;
pub const NULL: i32 = 0;
pub const YSIZE: i32 = 23;
pub const XSIZE: i32 = 64;
pub const TMAX: usize = 9;

#[derive(Clone, Debug, Default)]
pub struct HsEntry {
    pub name: String,
    pub high_score: i64,
    pub high_level: i64,
}

/// SaveType, kept as text in TEMPLE.SAV.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveStuff {
    pub level: i64,
    pub score: i64,
    pub gems: i64,
    pub whips: i64,
    pub teleports: i64,
    pub keys: i64,
    pub whip_power: i64,
    pub difficulty: i64,
    pub px: i64,
    pub py: i64,
    pub found: Vec<u8>,
    pub mix_up: bool,
}

/// The game's globals (TEMPLE.PAS's and unit Temple's `var`s) and the PC
/// it runs on.
pub struct Temple {
    pub d: Dos,
    pub parsed: [i32; TOT_OBJECTS + 1],
    pub score: i64,
    pub gems: i32,
    pub whips: i32,
    pub teleports: i32,
    pub keys: i32,
    pub difficulty: i32,
    pub level: i32,
    pub whip_power: i32,
    pub px_old: i32,
    pub py_old: i32,
    pub bc: i32,
    pub bb: i32,
    pub skip_time: i32,
    pub b_time: i32,
    pub s_time: i32,
    pub m_time: i32,
    pub f_time: i32,
    pub x_dir: i32,
    pub y_dir: i32,
    pub xl: i32,
    pub xr: i32,
    pub yl: i32,
    pub yr: i32,
    pub replacement: i32,
    pub bonus: i32,
    pub gen_factor: i32,
    pub mix_up: bool,
    pub done: bool,
    pub restart: bool,
    /// FoundSet: the objects whose message has been shown (0 is the
    /// electrified border).
    pub found: [bool; 256],
    pub i_score: i64,
    pub i_gems: i32,
    pub i_whips: i32,
    pub i_teleports: i32,
    pub i_keys: i32,
    pub i_whip_power: i32,
    pub i_difficulty: i32,
    pub i_px: i32,
    pub i_py: i32,
    /// I_FoundSet is a `set of 1..ToTObjects`: 0 never survives a save.
    pub i_found: [bool; 256],
    pub hs_list: Vec<HsEntry>,
    // ---- unit Temple ----
    pub df: Vec<Vec<u8>>,
    /// The play field, PF[x, y], 1-based (with a spare cell all round).
    pub pf: [[u8; 27]; 68],
    pub fp: Vec<Vec<u8>>,
    pub bx: Vec<i32>,
    pub by: Vec<i32>,
    pub sx: Vec<i32>,
    pub sy: Vec<i32>,
    pub mx: Vec<i32>,
    pub my: Vec<i32>,
    pub fx: Vec<i32>,
    pub fy: Vec<i32>,
    /// Timers: 1 slow, 2 medium, 3 fast creatures, 4 SlowTime,
    /// 5 invisible, 6 SpeedTime, 7 freeze, 8 moving walls, 9 statue.
    pub t: [i32; TMAX + 1],
    pub ch: u8,
    pub slow: u8,
    pub medium: u8,
    pub fast: u8,
    pub px: i32,
    pub py: i32,
    pub gen_num: i32,
    pub b_num: i32,
    pub s_num: i32,
    pub m_num: i32,
    pub f_num: i32,
    pub lava_rate: i32,
    pub gem_color: i32,
    pub art_color: i32,
    pub fast_pc: bool,
    pub lava_flow: bool,
    pub hide_open_wall: bool,
    pub hide_create: bool,
    pub color: bool,
    /// The level procedures of TEMPLE.LEV, and Define_Levels.
    pub source: HashMap<String, Vec<Stmt>>,
}

impl Temple {
    pub fn new(d: Dos) -> Temple {
        Temple {
            d,
            parsed: [0; TOT_OBJECTS + 1],
            score: 0,
            gems: 0,
            whips: 0,
            teleports: 0,
            keys: 0,
            difficulty: 0,
            level: 0,
            whip_power: 0,
            px_old: 0,
            py_old: 0,
            bc: 0,
            bb: 0,
            skip_time: 0,
            b_time: 0,
            s_time: 0,
            m_time: 0,
            f_time: 0,
            x_dir: 0,
            y_dir: 0,
            xl: 0,
            xr: 0,
            yl: 0,
            yr: 0,
            replacement: 0,
            bonus: 0,
            gen_factor: 0,
            mix_up: false,
            done: false,
            restart: false,
            found: [false; 256],
            i_score: 0,
            i_gems: 0,
            i_whips: 0,
            i_teleports: 0,
            i_keys: 0,
            i_whip_power: 0,
            i_difficulty: 0,
            i_px: 0,
            i_py: 0,
            i_found: [false; 256],
            hs_list: vec![HsEntry::default(); 16],
            df: vec![Vec::new(); BOTTOM + 1],
            pf: [[0; 27]; 68],
            fp: vec![Vec::new(); YSIZE as usize + 1],
            bx: vec![0; 1301],
            by: vec![0; 1301],
            sx: vec![0; 1001],
            sy: vec![0; 1001],
            mx: vec![0; 1001],
            my: vec![0; 1001],
            fx: vec![0; 1001],
            fy: vec![0; 1001],
            t: [0; TMAX + 1],
            ch: 0,
            slow: 0,
            medium: 0,
            fast: 0,
            px: 0,
            py: 0,
            gen_num: 0,
            b_num: 0,
            s_num: 0,
            m_num: 0,
            f_num: 0,
            lava_rate: 0,
            gem_color: 0,
            art_color: 0,
            fast_pc: false,
            lava_flow: false,
            hide_open_wall: false,
            hide_create: false,
            color: false,
            source: pascal::procedures(&crate::names::levels(TEMPLE_LEV)),
        }
    }

    // ---- shorthands for the CRT calls --------------------------------------

    pub(crate) fn pf(&self, x: i32, y: i32) -> i32 {
        if (0..68).contains(&x) && (0..27).contains(&y) {
            self.pf[x as usize][y as usize] as i32
        } else {
            0
        }
    }

    pub(crate) fn set_pf(&mut self, x: i32, y: i32, v: i32) {
        if (0..68).contains(&x) && (0..27).contains(&y) {
            self.pf[x as usize][y as usize] = v as u8;
        }
    }

    pub(crate) fn gotoxy(&mut self, x: i32, y: i32) {
        self.d.gotoxy(x, y);
    }
    pub(crate) fn write(&mut self, s: &str) {
        self.d.write(s);
    }
    pub(crate) fn wc(&mut self, b: u8) {
        self.d.write_ch(b);
    }
    pub(crate) fn writeln(&mut self, s: &str) {
        self.d.writeln_str(s);
    }
    pub(crate) fn sound(&mut self, hz: i32) {
        self.d.sound(hz);
    }
    pub(crate) fn nosound(&mut self) {
        self.d.nosound();
    }
    pub(crate) fn delay(&mut self, ms: i32) {
        self.d.delay(ms);
    }
    pub(crate) fn random(&mut self, n: i32) -> i32 {
        self.d.random(n)
    }
    pub(crate) fn keypressed(&mut self) -> bool {
        self.d.keypressed()
    }
    pub(crate) fn read_kbd(&mut self) -> u8 {
        self.d.read_kbd()
    }

    pub(crate) fn found(&self, n: i32) -> bool {
        (0..256).contains(&n) && self.found[n as usize]
    }

    pub(crate) fn add_found(&mut self, n: i32) {
        if (0..256).contains(&n) {
            self.found[n as usize] = true;
        }
    }

    /// `if not(n in FoundSet) then begin FoundSet:=FoundSet+[n]; Flash(...) end`.
    pub(crate) fn one_time(&mut self, n: i32, x: i32, y: i32, msg: &str) {
        if !self.found(n) {
            self.add_found(n);
            self.flash(x, y, msg);
        }
    }

    /// The I_ copies taken at the start of every level, for SAVE.
    pub(crate) fn keep_i_vars(&mut self) {
        self.i_score = self.score;
        self.i_gems = self.gems;
        self.i_whips = self.whips;
        self.i_teleports = self.teleports;
        self.i_keys = self.keys;
        self.i_whip_power = self.whip_power;
        self.i_difficulty = self.difficulty;
        self.i_px = self.px;
        self.i_py = self.py;
        for n in 0..256 {
            self.i_found[n] = self.found[n] && (1..=TOT_OBJECTS).contains(&n);
        }
    }

    /// A line for the session log once a second of play.
    pub(crate) fn snapshot(&mut self) {
        if self.d.snapshot_due() {
            log::debug!(
                "level {} score {} gems {} whips {} teleports {} keys {} at {},{} timers {:?}",
                self.level,
                self.score,
                self.gems,
                self.whips,
                self.teleports,
                self.keys,
                self.px,
                self.py,
                &self.t[1..]
            );
        }
    }

    /// The colourful player that marks the start of a level.
    pub(crate) fn sparkle_player(&mut self, n: i32) {
        for x in 1..=n {
            self.gotoxy(self.px, self.py);
            let (a, b) = (self.random(16), self.random(16));
            self.col(a, b);
            let a = self.random(8);
            self.bak(a, 0);
            self.wc(PLAYER);
            self.sound(x / 2);
        }
    }

    // ---- TEMPLE.PAS ---------------------------------------------------------

    /// The whole program. Returns only by `Halt` (a panic with [`Halt`]).
    pub fn run(&mut self) {
        self.screen();
        loop {
            // NewGame:
            self.title();
            self.border();
            self.init_screen();
            self.update_info();
            self.define_levels();
            self.level_procedure(1);
            self.display_playfield();
            self.keep_i_vars();
            log::info!("new game, difficulty {}", self.difficulty);
            self.sparkle_player(800);
            self.gotoxy(self.px, self.py);
            self.col(14, 15);
            self.bak(0, 0);
            self.wc(PLAYER);
            self.nosound();
            self.bak(0, 0);
            self.clear_keys();
            self.flash(16, 25, "Press any key to begin this level.");
            loop {
                self.player_move();
                self.d.loop_turn();
                if self.keypressed() {
                    self.skip_time = 801;
                } else {
                    self.skip_time += 1;
                }
                if self.skip_time > 800 {
                    self.tick();
                }
                if self.restart {
                    break;
                }
            }
            // goto NewGame
        }
    }

    /// The body of the main loop's `if SkipTime>800`: one tick of the
    /// game's clock.
    fn tick(&mut self) {
        for x in 1..=TMAX {
            self.t[x] -= 1;
        }
        self.skip_time = if self.fast_pc { -150 } else { 0 };
        self.snapshot();
        if self.t[7] < 1 {
            if self.t[1] < 1 {
                self.move_slow();
            }
            if self.t[2] < 1 {
                self.move_medium();
            }
            if self.t[3] < 1 {
                self.move_fast();
            }
        }
        if self.t[8] < 1 {
            self.move_mblock();
        }
        if self.t[9] > 0 && self.random(18) == 0 {
            // delete gem from player!
            self.gems -= 1;
            if self.gems < 0 {
                self.dead(true);
            }
            self.sound(3800);
            self.delay(20);
            self.nosound();
            self.bak(7, 0);
            self.col(20, 7);
            self.print_num(8, self.gems as i64);
        }
        self.col(4, 7);
        self.bak(7, 0);
        self.gotoxy(70, 2);
        let mut s = self.score.to_string();
        if self.score > 0 {
            s.push('0');
        }
        self.gotoxy(73 - s.len() as i32 / 2, 2);
        self.write(&s);
        if self.t[5] < 1 {
            self.bak(0, 0);
            self.col(14, 15);
            self.gotoxy(self.px, self.py);
            self.wc(PLAYER);
        }
        self.bak(0, 0);
        if self.gen_num > 0 && self.s_num < 995 && self.random(self.gen_factor) == 0 {
            self.done = false;
            loop {
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                if self.pf(x, y) == NULL {
                    self.done = true;
                    self.set_pf(x, y, 1);
                    self.gotoxy(x, y);
                    self.col(15, 15);
                    self.wc(self.slow);
                    self.s_num += 1;
                    let n = self.s_num as usize;
                    self.sx[n] = x;
                    self.sy[n] = y;
                    for x in 5..=70 {
                        self.sound(x * 8);
                        self.delay(1);
                    }
                    self.nosound();
                }
                if self.random(50) == 0 || self.done {
                    break;
                }
            }
        }
        if self.lava_flow && self.random(10) == 0 {
            for _ in 1..=self.lava_rate {
                self.done = false;
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                if matches!(self.pf(x, y),
                    0..=5 | 7..=11 | 15 | 16 | 18..=21 | 26..=28 | 32..=35 | 37..=39 | 41..=45 | 47..=51
                    | 57 | 60 | 64)
                {
                    if self.pf(x + 1, y) == 22
                        || self.pf(x - 1, y) == 22
                        || self.pf(x, y + 1) == 22
                        || self.pf(x, y - 1) == 22
                    {
                        self.done = true;
                    }
                    if self.done {
                        self.set_pf(x, y, 22);
                        self.gotoxy(x, y);
                        self.col(12, 16);
                        self.bak(4, 7);
                        self.wc(LAVA);
                        self.bak(0, 0);
                    }
                }
            }
        }
    }

    /// Player_Move: one key, if there is one.
    pub(crate) fn player_move(&mut self) {
        match self.get_key() {
            0 => {}
            // Pause
            80 => {
                self.bak(0, 0);
                self.play(500, 500, 100);
                self.play(200, 100, 2);
                self.clear_keys();
                self.flash(19, 25, "Press any key to resume game.");
                self.restore_border();
            }
            // Quit
            81 => {
                self.play(600, 600, 100);
                self.play(450, 450, 100);
                self.play(300, 300, 100);
                self.play(99, 99, 99);
                self.clear_keys();
                self.flash(16, 25, "Are you sure you want to quit (Y/N)?");
                self.ch = self.read_kbd();
                if self.ch.to_ascii_uppercase() == b'Y' {
                    self.sign_off();
                } else {
                    self.restore_border();
                }
            }
            // Restore
            82 => self.restore_game(),
            // Save
            83 => self.save_game(),
            // Teleport
            84 => self.teleport(),
            // Whip
            87 => {
                if self.whips < 1 {
                    self.none_sound();
                    return;
                }
                self.whips -= 1;
                self.sound(70);
                let (px, py) = (self.px, self.py);
                if py > YBOT && px > XBOT {
                    self.hit(px - 1, py - 1, b'\\');
                }
                if px > XBOT {
                    self.hit(px - 1, py, 196);
                }
                if py < YTOP && px > XBOT {
                    self.hit(px - 1, py + 1, b'/');
                }
                if py < YTOP {
                    self.hit(px, py + 1, 179);
                }
                if py < YTOP && px < XTOP {
                    self.hit(px + 1, py + 1, b'\\');
                }
                if px < XTOP {
                    self.hit(px + 1, py, 196);
                }
                if py > YBOT && px < XTOP {
                    self.hit(px + 1, py - 1, b'/');
                }
                if py > YBOT {
                    self.hit(px, py - 1, 179);
                }
                self.nosound();
                self.update_info();
                self.clear_keys();
            }
            // North, South, East, West, the diagonals
            172 => self.move_(0, -1),
            180 => self.move_(0, 1),
            177 => self.move_(1, 0),
            175 => self.move_(-1, 0),
            171 => self.move_(-1, -1),
            173 => self.move_(1, -1),
            179 => self.move_(-1, 1),
            181 => self.move_(1, 1),
            _ => {}
        }
    }

    fn restore_game(&mut self) {
        self.flash(15, 25, "Are you sure you want to RESTORE (Y/N)?");
        self.restore_border();
        self.ch = self.read_kbd();
        if self.ch.to_ascii_uppercase() == b'N' {
            return;
        }
        self.bak(0, 0);
        self.col(15, 15);
        self.clear_keys();
        self.print(26, 25, "  Restoring...  ");
        match self.d.files.read("TEMPLE.SAV").and_then(|b| SaveStuff::parse(&b)) {
            None => {
                self.restore_border();
                self.sound(300);
                self.delay(250);
                self.nosound();
                self.flash(14, 25, "A SAVE FILE does not exist on this disk.");
            }
            Some(s) => {
                log::info!("restored TEMPLE.SAV: level {}", s.level);
                self.level = s.level as i32;
                self.score = s.score;
                self.gems = s.gems as i32;
                self.whips = s.whips as i32;
                self.teleports = s.teleports as i32;
                self.keys = s.keys as i32;
                self.whip_power = s.whip_power as i32;
                self.difficulty = s.difficulty as i32;
                self.px = s.px as i32;
                self.py = s.py as i32;
                self.found = [false; 256];
                for &n in &s.found {
                    self.found[n as usize] = true;
                }
                self.mix_up = s.mix_up;
                self.keep_i_vars();
                self.update_info();
                self.delay(1000);
                self.gen_num = NULL;
                self.hide_create = false;
                self.hide_open_wall = false;
                self.bonus = 0;
                self.t[1] = 5;
                self.t[2] = 6;
                self.t[3] = 7;
                self.t[8] = 7;
                self.t[4] = 0; // restore SlowTime
                self.t[5] = 0; // restore visibility
                self.t[6] = 0; // restore SpeedTime
                self.next_level();
                // NOTE: The lines below are special conditions
                self.special_conditions();
                self.d.window(2, 2, XSIZE + 1, YSIZE + 1);
                self.bak(0, 0);
                self.d.clrscr();
                self.cur(3);
                self.d.window(1, 1, 80, 25);
                self.border();
                self.display_playfield();
                self.sparkle_player(600);
                self.nosound();
                self.gotoxy(self.px, self.py);
                self.col(14, 15);
                self.bak(0, 0);
                self.wc(PLAYER);
                self.bak(0, 0);
            }
        }
        self.level_flash();
    }

    /// The flash at the start of a level.
    pub(crate) fn level_flash(&mut self) {
        if self.level == 20 {
            self.flash(9, 25, "You've finally reached the deepest level of Gemwhip!");
        } else {
            self.flash(17, 25, "Press any key to begin this level.");
        }
    }

    /// The "special conditions" lines after the level procedures, in
    /// Move's stairs and in Restore.
    pub(crate) fn special_conditions(&mut self) {
        if self.level == 8 {
            self.slow = 142;
        }
        if self.level == 10 {
            self.lava_flow = true;
            self.lava_rate = 26;
        }
        if self.level == 14 {
            self.hide_create = true;
        }
    }

    fn save_game(&mut self) {
        self.flash(16, 25, "Are you sure you want to SAVE (Y/N)?");
        self.restore_border();
        self.ch = self.read_kbd();
        if self.ch.to_ascii_uppercase() == b'N' {
            return;
        }
        self.bak(0, 0);
        self.col(15, 15);
        let s = SaveStuff {
            level: self.level as i64,
            score: self.i_score,
            gems: self.i_gems as i64,
            whips: self.i_whips as i64,
            teleports: self.i_teleports as i64,
            keys: self.i_keys as i64,
            whip_power: self.i_whip_power as i64,
            difficulty: self.i_difficulty as i64,
            px: self.i_px as i64,
            py: self.i_py as i64,
            found: (0..256).filter(|&n| self.i_found[n]).map(|n| n as u8).collect(),
            mix_up: self.mix_up,
        };
        self.print(28, 25, "  Saving...  ");
        self.d.files.write("TEMPLE.SAV", s.to_text().as_bytes());
        log::info!("saved TEMPLE.SAV: level {}", self.level);
        self.delay(1000);
        self.restore_border();
    }

    fn teleport(&mut self) {
        if self.teleports < 1 {
            self.none_sound();
            return;
        }
        self.teleports -= 1;
        self.update_info();
        for _ in 1..=250 {
            self.gotoxy(self.px, self.py);
            let (a, b) = (self.random(16), self.random(16));
            self.col(a, b);
            let (a, b) = (self.random(8), self.random(8));
            self.bak(a, b);
            self.wc(PLAYER);
        }
        self.gotoxy(self.px, self.py);
        self.bak(0, 0);
        self.col(0, 0);
        self.write(" ");
        let mut xb: i32 = 0;
        loop {
            xb += 2;
            let mut yb = 0;
            loop {
                yb += 1;
                self.sound(xb * yb);
                if yb > 220 {
                    break;
                }
            }
            if xb > 90 {
                break;
            }
        }
        self.nosound();
        self.set_pf(self.px, self.py, self.replacement);
        self.px = NULL;
        loop {
            let x = self.random(XSIZE) + XBOT;
            let y = self.random(YSIZE) + YBOT;
            if self.pf(x, y) == NULL {
                self.px = x;
                self.py = y;
                self.set_pf(x, y, 40);
            }
            if self.px != NULL {
                break;
            }
        }
        self.clear_keys();
        let n = if self.fast_pc { 3000 } else { 500 };
        for _ in 1..=n {
            self.gotoxy(self.px, self.py);
            let (a, b) = (self.random(16), self.random(16));
            self.col(a, b);
            let (a, b) = (self.random(8), self.random(8));
            self.bak(a, b);
            self.wc(PLAYER);
        }
        if self.t[5] < 1 {
            self.gotoxy(self.px, self.py);
            self.col(14, 15);
            self.bak(0, 0);
            self.wc(PLAYER);
        } else {
            self.gotoxy(self.px, self.py);
            self.bak(0, 0);
            self.col(0, 0);
            self.write(" ");
        }
    }

    /// `case Level of 1:Level1; 3:Level3; ... else Create_PlayField end`.
    pub(crate) fn next_level(&mut self) {
        log::info!("level {}", self.level);
        if Temple::has_level_procedure(self.level) {
            self.level_procedure(self.level);
        } else {
            self.create_playfield();
        }
    }

    pub(crate) fn has_level_procedure(n: i32) -> bool {
        matches!(n, 1 | 3 | 5 | 7 | 9 | 11 | 13 | 15 | 17 | 19 | 20)
    }

    /// Runs a level procedure from the Pascal source.
    pub(crate) fn level_procedure(&mut self, n: i32) {
        let name = format!("level{n}");
        let body = self
            .source
            .get(&name)
            .unwrap_or_else(|| panic!("{name} is not in the level source"))
            .clone();
        self.run_statements(&body);
    }

    pub(crate) fn run_statements(&mut self, body: &[Stmt]) {
        for st in body {
            match st {
                Stmt::Assign { name, index: Some(i), value } if name == "fp" => {
                    // FP is an array of string[XSize]: longer rows are cut
                    let mut row = value.bytes();
                    row.truncate(XSIZE as usize);
                    self.fp[*i as usize] = row;
                }
                Stmt::Assign { name, index: Some(i), value } if name == "df" => {
                    self.df[*i as usize] = value.bytes();
                }
                Stmt::Assign { name, index: Some(i), value } if name == "t" => {
                    self.t[*i as usize] = value.int();
                }
                Stmt::Assign { name, index: None, value } => match name.as_str() {
                    "slow" => self.slow = value.int() as u8,
                    "medium" => self.medium = value.int() as u8,
                    "fast" => self.fast = value.int() as u8,
                    "hidecreate" => self.hide_create = value.bool(),
                    "hideopenwall" => self.hide_open_wall = value.bool(),
                    "lavaflow" => self.lava_flow = value.bool(),
                    "lavarate" => self.lava_rate = value.int(),
                    other => panic!("level source: unknown variable {other}"),
                },
                Stmt::Call { name, args: _ } if name == "convert_format" => self.convert_format(),
                other => panic!("level source: {other:?}"),
            }
        }
    }
}

impl SaveStuff {
    fn to_text(&self) -> String {
        let found: Vec<String> = self.found.iter().map(|n| n.to_string()).collect();
        format!(
            "level={}\nscore={}\ngems={}\nwhips={}\nteleports={}\nkeys={}\nwhippower={}\ndifficulty={}\npx={}\npy={}\nfound={}\nmixup={}\n",
            self.level,
            self.score,
            self.gems,
            self.whips,
            self.teleports,
            self.keys,
            self.whip_power,
            self.difficulty,
            self.px,
            self.py,
            found.join(","),
            self.mix_up as i32
        )
    }

    fn parse(b: &[u8]) -> Option<SaveStuff> {
        let text = std::str::from_utf8(b).ok()?;
        let mut s = SaveStuff::default();
        let mut seen = 0;
        for line in text.lines() {
            let (k, v) = line.split_once('=')?;
            let n = || v.trim().parse::<i64>().ok();
            match k {
                "level" => s.level = n()?,
                "score" => s.score = n()?,
                "gems" => s.gems = n()?,
                "whips" => s.whips = n()?,
                "teleports" => s.teleports = n()?,
                "keys" => s.keys = n()?,
                "whippower" => s.whip_power = n()?,
                "difficulty" => s.difficulty = n()?,
                "px" => s.px = n()?,
                "py" => s.py = n()?,
                "found" => {
                    s.found = v
                        .split(',')
                        .filter(|t| !t.is_empty())
                        .filter_map(|t| t.parse().ok())
                        .collect()
                }
                "mixup" => s.mix_up = v.trim() == "1",
                _ => continue,
            }
            seen += 1;
        }
        (seen >= 10 && (1..=BOTTOM as i64).contains(&s.level)).then_some(s)
    }
}

/// The whole program on the PC it is given.
pub fn run(d: Dos) {
    let mut g = Temple::new(d);
    play(&mut g);
}

/// Runs the game until it ends, catching the `Halt` that ends it.
pub fn play(game: &mut Temple) -> bool {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.run()));
    match r {
        Ok(()) => true,
        Err(e) if e.is::<Halt>() => true,
        Err(e) => std::panic::resume_unwind(e),
    }
}

#[cfg(test)]
mod tests;
