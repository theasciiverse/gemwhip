//! The Lost Adventures of Kroz (Scott Miller, 1990), translated from
//! `source/LOSTKROZ/MASTER`: LOST.PAS (this file), LOST1.LEV (`unit1.rs`),
//! LOST3.TIT and LOST4.TIT (`screens.rs`), LOST5.MOV (`moves.rs`). The
//! level layouts (LOST1.LEV's `Define_Levels`, LOST2.LEV and LOST2B.LEV)
//! are read from the Pascal source itself (`crate::pascal`).
//!
//! The translation keeps the Pascal's names, order and quirks; Pascal
//! globals are fields, `random` is Turbo Pascal's, and every write, tone
//! and delay goes through the emulated PC in `crate::dos`.

mod moves;
mod screens;
mod unit1;

use crate::dos::{Dos, Halt};
use crate::pascal::{self, Stmt};
use std::collections::HashMap;

pub const ID: &str = "gemwhip-lost";
pub const TITLE: &str = "Gemwhip: The Lost Adventures";

const LOST1_LEV: &[u8] = include_bytes!("../../source/LOSTKROZ/MASTER/LOST1.LEV");
const LOST2_LEV: &[u8] = include_bytes!("../../source/LOSTKROZ/MASTER/LOST2.LEV");
const LOST2B_LEV: &[u8] = include_bytes!("../../source/LOSTKROZ/MASTER/LOST2B.LEV");

// The objects' characters (LOST1.LEV's constants).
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
pub const FOREST: u8 = 219;
pub const TREE: u8 = 5;
pub const BOMB: u8 = 157;
pub const LAVA: u8 = 178;
pub const PIT: u8 = 176;
pub const TOME: u8 = 254;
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
pub const WALL_C: u8 = 219;
pub const OSPELL1: u8 = 127;
pub const GBLOCK: u8 = 178;
pub const ROCK: u8 = 79;
pub const EWALL: u8 = 88;
pub const ROPE: u8 = 179;
pub const DROP_ROPE: u8 = 25;
pub const AMULET: u8 = 12;
pub const SHOOT_RIGHT: u8 = 26;
pub const SHOOT_LEFT: u8 = 27;

pub const NULL: i32 = 0;
pub const TOT_OBJECTS: usize = 83;
pub const XBOT: i32 = 2;
pub const XTOP: i32 = 65;
pub const YBOT: i32 = 2;
pub const YTOP: i32 = 24;
pub const YSIZE: i32 = 23;
pub const XSIZE: i32 = 64;
pub const TMAX: usize = 9;
pub const GMOVE: bool = false;
pub const PMOVE: bool = true;

#[derive(Clone, Debug, Default)]
pub struct HsEntry {
    pub name: String,
    pub high_score: i64,
    pub high_level: i64,
}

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

/// The game's globals (LOST1.LEV's `var`s) and the PC it runs on.
pub struct Lost {
    pub d: Dos,
    pub parsed: [i32; TOT_OBJECTS + 1],
    pub gems: i32,
    pub whips: i32,
    pub teleports: i32,
    pub keys: i32,
    pub difficulty: i32,
    pub level: i32,
    pub px_old: i32,
    pub py_old: i32,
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
    pub cf1: i32,
    pub cf2: i32,
    pub bf1: i32,
    pub bf2: i32,
    pub mix_up: bool,
    pub done: bool,
    pub restart: bool,
    /// FoundSet: the objects whose message has been shown.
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
    pub tile: u8,
    pub score: i64,
    pub whip_power: i32,
    pub px: i32,
    pub py: i32,
    pub bc: i32,
    pub bb: i32,
    pub rx: i32,
    pub ry: i32,
    pub gen_num: i32,
    pub b_num: i32,
    pub s_num: i32,
    pub m_num: i32,
    pub f_num: i32,
    pub evapo_rate: i32,
    pub grav_rate: i32,
    pub grav_counter: i32,
    pub tree_rate: i32,
    pub lava_rate: i32,
    pub gem_color: i32,
    pub art_color: i32,
    pub fast_pc: bool,
    pub lava_flow: bool,
    pub hide_trap: bool,
    pub hide_rock: bool,
    pub hide_stairs: bool,
    pub hide_open_wall: bool,
    pub hide_create: bool,
    pub hide_mblock: bool,
    pub hide_level: bool,
    pub hide_gems: bool,
    pub grav_on: bool,
    pub sideways: bool,
    pub one_move: bool,
    /// Move left by `exit` (past its JUMP_END).
    pub exit_move: bool,
    pub floor_pattern: bool,
    pub magic_e_walls: bool,
    pub color: bool,
    /// The level procedures of LOST2.LEV and LOST2B.LEV, and Define_Levels.
    pub source: HashMap<String, Vec<Stmt>>,
    /// Tests: called when the game looks for a key and none is waiting.
    pub bot: Option<fn(&mut Lost)>,
}

impl Lost {
    pub fn new(d: Dos) -> Lost {
        let mut source = pascal::procedures(&crate::names::levels(LOST1_LEV));
        source.extend(pascal::procedures(&crate::names::levels(LOST2_LEV)));
        source.extend(pascal::procedures(&crate::names::levels(LOST2B_LEV)));
        Lost {
            d,
            parsed: [0; TOT_OBJECTS + 1],
            gems: 0,
            whips: 0,
            teleports: 0,
            keys: 0,
            difficulty: 0,
            level: 0,
            px_old: 0,
            py_old: 0,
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
            cf1: 0,
            cf2: 0,
            bf1: 0,
            bf2: 0,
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
            df: vec![Vec::new(); 76],
            pf: [[0; 27]; 68],
            fp: vec![Vec::new(); 24],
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
            tile: 0,
            score: 0,
            whip_power: 0,
            px: 0,
            py: 0,
            bc: 0,
            bb: 0,
            rx: 0,
            ry: 0,
            gen_num: 0,
            b_num: 0,
            s_num: 0,
            m_num: 0,
            f_num: 0,
            evapo_rate: 0,
            grav_rate: 0,
            grav_counter: 0,
            tree_rate: 0,
            lava_rate: 0,
            gem_color: 0,
            art_color: 0,
            fast_pc: false,
            lava_flow: false,
            hide_trap: false,
            hide_rock: false,
            hide_stairs: false,
            hide_open_wall: false,
            hide_create: false,
            hide_mblock: false,
            hide_level: false,
            hide_gems: false,
            grav_on: false,
            sideways: false,
            one_move: false,
            exit_move: false,
            floor_pattern: false,
            magic_e_walls: false,
            color: false,
            source,
            bot: None,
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
    pub(crate) fn print(&mut self, x: i32, y: i32, s: &str) {
        self.d.gotoxy(x, y);
        self.d.write(s);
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
        if let Some(bot) = self.bot {
            if self.d.script_empty() {
                bot(self);
            }
        }
        self.d.keypressed()
    }
    pub(crate) fn read_kbd(&mut self) -> u8 {
        if let Some(bot) = self.bot {
            if self.d.script_empty() {
                bot(self);
            }
        }
        self.d.read_kbd()
    }

    /// `Col`: the first colour on a colour screen, the second on mono.
    pub(crate) fn col(&mut self, a: i32, b: i32) {
        if self.color {
            self.d.textcolor(a)
        } else {
            self.d.textcolor(b)
        }
    }

    pub(crate) fn bak(&mut self, a: i32, b: i32) {
        if self.color {
            self.d.textbackground(a)
        } else {
            self.d.textbackground(b)
        }
    }

    pub(crate) fn found(&self, n: i32) -> bool {
        (0..256).contains(&n) && self.found[n as usize]
    }

    pub(crate) fn add_found(&mut self, n: i32) {
        if (0..256).contains(&n) {
            self.found[n as usize] = true;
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

    // ---- LOST.PAS ----------------------------------------------------------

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
            for x in 1..=800 {
                self.gotoxy(self.px, self.py);
                let (a, b) = (self.random(16), self.random(16));
                self.col(a, b);
                let a = self.random(8);
                self.bak(a, 0);
                self.wc(PLAYER);
                self.sound(x / 2);
            }
            self.gotoxy(self.px, self.py);
            self.col(14, 15);
            self.bak(0, 0);
            self.wc(PLAYER);
            self.nosound();
            self.bak(0, 0);
            self.clear_keys();
            self.flash(17, 25, "Press any key to begin this level.");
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
        }
    }

    /// The body of the main loop's `if SkipTime>800`: one tick of the
    /// game's clock.
    fn tick(&mut self) {
        for x in 1..=TMAX {
            self.t[x] -= 1;
        }
        if self.skip_time > 3000 {
            for x in 1..=TMAX {
                self.t[x] -= 5;
            }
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
                    0..=4 | 5 | 7..=11 | 15 | 16 | 18..=21 | 26..=28 | 32..=35 | 37..=39 | 41 | 42..=44
                    | 45 | 47..=51 | 57 | 60 | 64 | 67..=74 | 77..=83)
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

        if self.grav_on && self.replacement != 75 {
            self.grav_counter += 1;
            if self.grav_counter > self.grav_rate {
                self.move_(0, 1, GMOVE);
                self.grav_counter = 0;
            }
        }

        if self.magic_e_walls && self.random(8) == 0 {
            for _ in 1..=100 {
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                if self.pf(x, y) == 55 {
                    self.set_pf(x, y, 66);
                    self.gotoxy(x, y);
                    self.col(12, 0);
                    self.bak(4, 7);
                    self.wc(EWALL);
                    self.bak(0, 0);
                }
            }
            for _ in 1..=100 {
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                if self.pf(x, y) == 66 {
                    self.set_pf(x, y, 55);
                    self.gotoxy(x, y);
                    self.col(0, 0);
                    self.write(" ");
                }
            }
        }

        if self.evapo_rate > 0 && self.random(10) == 0 {
            for _ in 1..=self.evapo_rate {
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                if self.pf(x, y) == 17 {
                    self.gotoxy(x, y);
                    self.col(0, 0);
                    self.write(" ");
                    self.set_pf(x, y, 0);
                    let n = if self.fast_pc { 1000 } else { 250 };
                    for _ in 1..=n {
                        let r = self.random(x * 2 + 200);
                        self.sound(r + x);
                    }
                    self.nosound();
                }
            }
        }

        if self.tree_rate > 0 && self.random(10) == 0 {
            for _ in 1..=self.tree_rate {
                self.done = false;
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                if matches!(self.pf(x, y), 0 | 16 | 27 | 28 | 32 | 33 | 37 | 39) {
                    if matches!(self.pf(x + 1, y), 19 | 20)
                        || matches!(self.pf(x - 1, y), 19 | 20)
                        || matches!(self.pf(x, y + 1), 19 | 20)
                        || matches!(self.pf(x, y - 1), 19 | 20)
                    {
                        self.done = true;
                    }
                    if self.done {
                        let v = if self.random(4) == 0 { 20 } else { 19 };
                        self.set_pf(x, y, v);
                        self.gotoxy(x, y);
                        if v == 19 {
                            self.col(2, 7);
                            self.wc(FOREST);
                        } else {
                            self.col(6, 0);
                            self.bak(2, 7);
                            self.wc(TREE);
                            self.bak(0, 0);
                        }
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
                self.flash(18, 25, " Press any key to resume game. ");
                self.restore_border();
            }
            // Quit
            81 => {
                self.play(600, 600, 100);
                self.play(450, 450, 100);
                self.play(300, 300, 100);
                self.play(99, 99, 99);
                self.clear_keys();
                self.flash(15, 25, " Are you sure you want to quit (Y/N)? ");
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
            172 => self.move_(0, -1, PMOVE),
            180 => self.move_(0, 1, PMOVE),
            177 => self.move_(1, 0, PMOVE),
            175 => self.move_(-1, 0, PMOVE),
            171 => self.move_(-1, -1, PMOVE),
            173 => self.move_(1, -1, PMOVE),
            179 => self.move_(-1, 1, PMOVE),
            181 => self.move_(1, 1, PMOVE),
            _ => {}
        }
    }

    fn restore_game(&mut self) {
        self.flash(14, 25, " Are you sure you want to RESTORE (Y/N)? ");
        self.restore_border();
        self.ch = self.read_kbd();
        if self.ch.to_ascii_uppercase() == b'N' {
            return;
        }
        self.bak(0, 0);
        self.col(15, 15);
        self.clear_keys();
        self.print(8, 25, " Pick which letter to RESTORE from: A, B or C?  A  ");
        self.cur(2);
        self.gotoxy(56, 25);
        self.ch = self.read_kbd();
        self.cur(3);
        self.restore_border();
        self.col(15, 15);
        self.bak(0, 0);
        let letter = match self.ch.to_ascii_uppercase() {
            27 => {
                self.restore_border();
                return;
            }
            b'B' => 'B',
            b'C' => 'C',
            _ => 'A',
        };
        self.print(20, 25, &format!("  Restoring from file {letter}...  "));
        let name = format!("LOST-{letter}.SAV");
        match self.d.files.read(&name).and_then(|b| SaveStuff::parse(&b)) {
            None => {
                self.restore_border();
                self.d.sound(300);
                self.delay(250);
                self.nosound();
                self.flash(14, 25, &format!(" The SAVE file \"{letter}\" is not on this disk. "));
            }
            Some(s) => {
                log::info!("restored {name}: level {}", s.level);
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
                self.sideways = false;
                self.evapo_rate = 0;
                self.gen_num = NULL;
                self.hide_level = false;
                self.hide_create = false;
                self.hide_stairs = false;
                self.hide_trap = false;
                self.hide_rock = false;
                self.hide_gems = false;
                self.hide_mblock = false;
                self.hide_open_wall = false;
                self.bonus = 0;
                self.grav_on = false;
                self.grav_counter = 0;
                self.tree_rate = -1;
                self.t[1] = 5;
                self.t[2] = 6;
                self.t[3] = 7;
                self.t[8] = 7;
                self.t[4] = 0;
                self.t[5] = 0;
                self.t[6] = 0;
                self.replacement = NULL;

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
                for x in 1..=600 {
                    self.gotoxy(self.px, self.py);
                    let (a, b) = (self.random(16), self.random(16));
                    self.col(a, b);
                    let a = self.random(8);
                    self.bak(a, 0);
                    self.wc(PLAYER);
                    self.sound(x / 2);
                }
                self.nosound();
                self.gotoxy(self.px, self.py);
                self.col(14, 15);
                self.bak(0, 0);
                self.wc(PLAYER);
                self.bak(0, 0);
            }
        }
        if self.sideways {
            self.flash(13, 25, "Press any key to begin this SIDEWAYS level.");
        } else {
            self.flash(17, 25, "Press any key to begin this level.");
        }
        self.restore_border();
    }

    /// The "special conditions" lines after Next_Level, in Move's stairs
    /// and in Restore.
    pub(crate) fn special_conditions(&mut self) {
        if self.level == 10 {
            self.tree_rate = 40;
        }
        if self.level == 31 {
            self.tree_rate = 15;
        }
        if self.level == 45 {
            self.lava_flow = true;
            self.lava_rate = 30;
        }
        if self.level == 56 {
            self.add_found(44);
        }
        if self.level == 62 {
            self.hide_mblock = true;
        }
    }

    fn save_game(&mut self) {
        self.flash(15, 25, " Are you sure you want to SAVE (Y/N)? ");
        self.restore_border();
        self.ch = self.read_kbd();
        if self.ch.to_ascii_uppercase() == b'N' {
            return;
        }
        self.bak(0, 0);
        self.col(15, 15);
        self.clear_keys();
        self.print(11, 25, " Pick which letter to SAVE to: A, B or C?  A  ");
        self.cur(2);
        self.gotoxy(54, 25);
        self.ch = self.read_kbd();
        self.cur(3);
        self.restore_border();
        self.col(15, 15);
        self.bak(0, 0);
        let letter = match self.ch.to_ascii_uppercase() {
            27 => {
                self.restore_border();
                return;
            }
            b'B' => 'B',
            b'C' => 'C',
            _ => 'A',
        };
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
        self.print(22, 25, &format!("  Saving to file {letter}...  "));
        let name = format!("LOST-{letter}.SAV");
        self.d.files.write(&name, s.to_text().as_bytes());
        log::info!("saved {name}: level {}", self.level);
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
        if self.replacement == 75 {
            self.bak(0, 0);
            self.col(7, 7);
            self.wc(ROPE);
        } else {
            self.bak(0, 0);
            self.col(0, 0);
            self.write(" ");
        }
        let mut i = 0;
        self.col(14, 15);
        self.sound(20);
        loop {
            i += 1;
            let x = self.random(XSIZE) + XBOT;
            let y = self.random(YSIZE) + YBOT;
            if matches!(self.pf(x, y),
                0 | 32 | 33 | 37 | 39 | 41 | 44 | 47 | 55..=57 | 61..=63 | 67 | 68..=74 | 224..=231)
            {
                self.gotoxy(x, y);
                self.wc(1);
                self.delay(3);
                self.gotoxy(x, y);
                self.write(" ");
            }
            if i > 700 {
                break;
            }
        }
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
        self.replacement = NULL;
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

    /// Move_Slow, Move_Medium and Move_Fast: the three kinds of creature,
    /// which differ only in their arrays, look, score and gem cost.
    fn move_creatures(&mut self, kind: i32) {
        let timer = kind as usize;
        let base = match kind {
            1 => self.s_time,
            2 => self.m_time,
            _ => self.f_time,
        };
        if self.t[6] > 0 {
            self.t[timer] = if self.fast_pc { 3 } else { NULL };
        } else if self.t[4] < 1 {
            self.t[timer] = base;
        } else {
            self.t[timer] = base * 5;
        }
        let num = match kind {
            1 => self.s_num,
            2 => self.m_num,
            _ => self.f_num,
        };
        if num < 1 {
            return;
        }
        let color = match kind {
            1 => 12,
            2 => 10,
            _ => 9,
        };
        let chance = match kind {
            1 => 8,
            2 => 7,
            _ => 6,
        };
        'creatures: for l in 1..=num as usize {
            let (mut cx, mut cy) = match kind {
                1 => (self.sx[l], self.sy[l]),
                2 => (self.mx[l], self.my[l]),
                _ => (self.fx[l], self.fy[l]),
            };
            'cont: {
                if cx == NULL {
                    break 'cont;
                }
                if self.pf(cx, cy) != kind {
                    cx = NULL;
                    self.store_creature(kind, l, cx, cy);
                    break 'cont;
                }
                self.set_pf(cx, cy, NULL);
                self.gotoxy(cx, cy);
                self.write(" ");
                self.x_dir = 0;
                self.y_dir = 0;
                if self.px < cx {
                    cx -= 1;
                    self.x_dir = 1;
                } else if self.px > cx {
                    cx += 1;
                    self.x_dir = -1;
                }
                if !self.sideways {
                    if self.py < cy {
                        cy -= 1;
                        self.y_dir = 1;
                    } else if self.py > cy {
                        cy += 1;
                        self.y_dir = -1;
                    }
                }
                self.gotoxy(cx, cy);
                match self.pf(cx, cy) {
                    0 | 68..=74 => {
                        self.col(color, 7);
                        self.draw_creature(kind);
                        self.sound(20);
                        self.nosound();
                        self.set_pf(cx, cy, kind);
                    }
                    1..=3 | 6 | 13 | 14 | 17 | 19..=25 | 28..=37 | 39 | 41 | 42 | 44..=47 | 52..=56
                    | 58..=63 | 65 | 66 | 67 | 75..=80 | 224..=231 => {
                        cx += self.x_dir;
                        cy += self.y_dir;
                        self.set_pf(cx, cy, kind);
                        self.gotoxy(cx, cy);
                        self.col(color, 7);
                        self.draw_creature(kind);
                    }
                    4 | 38 | 43 | 64 => {
                        self.set_pf(cx, cy, NULL);
                        self.store_creature(kind, l, NULL, cy);
                        self.write(" ");
                        self.score += kind as i64;
                        self.sound(800);
                        self.delay(18);
                        self.sound(400);
                        self.delay(20);
                        self.nosound();
                        self.player_after_creature(kind, chance);
                        continue 'creatures;
                    }
                    40 => {
                        self.sound(200 + 200 * kind);
                        self.delay(25);
                        self.nosound();
                        self.store_creature(kind, l, NULL, cy);
                        self.gems -= kind;
                        if self.gems < 0 {
                            self.dead(true);
                        }
                        if self.gems > 9 {
                            self.col(4, 7);
                        } else {
                            self.col(20, 23);
                        }
                        self.bak(7, 0);
                        self.gotoxy(71, 8);
                        self.write("     ");
                        let s = self.gems.to_string();
                        self.gotoxy(73 - s.len() as i32 / 2, 8);
                        self.write(&s);
                        self.bak(0, 0);
                        self.player_after_creature(kind, chance);
                        continue 'creatures;
                    }
                    5 | 7..=12 | 15 | 16 | 18 | 26 | 27 | 48..=51 | 82 | 83 => {
                        self.col(color, 7);
                        self.draw_creature(kind);
                        self.set_pf(cx, cy, kind);
                        self.grab_sound();
                    }
                    _ => {
                        cx += self.x_dir;
                        cy += self.y_dir;
                        self.set_pf(cx, cy, kind);
                        self.gotoxy(cx, cy);
                        self.col(color, 7);
                        self.draw_creature(kind);
                    }
                }
                self.store_creature(kind, l, cx, cy);
            }
            // CONTINUE:
            self.player_after_creature(kind, chance);
        }
    }

    /// The creature's sound for touching the player differs by kind: the
    /// slow one's is 400, the medium 600, the fast 800 Hz.
    fn store_creature(&mut self, kind: i32, l: usize, x: i32, y: i32) {
        match kind {
            1 => {
                self.sx[l] = x;
                self.sy[l] = y;
            }
            2 => {
                self.mx[l] = x;
                self.my[l] = y;
            }
            _ => {
                self.fx[l] = x;
                self.fy[l] = y;
            }
        }
    }

    fn draw_creature(&mut self, kind: i32) {
        match kind {
            1 => {
                self.slow = if self.random(2) == 0 { 142 } else { 65 };
                self.wc(self.slow);
            }
            2 => {
                self.medium = if self.random(2) == 0 { 148 } else { 153 };
                self.wc(self.medium);
            }
            _ => self.wc(self.fast),
        }
    }

    fn player_after_creature(&mut self, _kind: i32, chance: i32) {
        if self.random(chance) == 1 {
            self.player_move();
        }
    }

    pub(crate) fn move_slow(&mut self) {
        self.move_creatures(1);
    }
    pub(crate) fn move_medium(&mut self) {
        self.move_creatures(2);
    }
    pub(crate) fn move_fast(&mut self) {
        self.move_creatures(3);
    }

    fn move_mblock(&mut self) {
        self.t[8] = self.b_time;
        if self.b_num < 1 {
            return;
        }
        for l in 1..=self.b_num as usize {
            'cont: {
                if self.bx[l] == NULL {
                    break 'cont;
                }
                if self.pf(self.bx[l], self.by[l]) != 38 {
                    self.bx[l] = NULL;
                    break 'cont;
                }
                self.set_pf(self.bx[l], self.by[l], NULL);
                self.x_dir = 0;
                self.y_dir = 0;
                if self.px < self.bx[l] {
                    self.bx[l] -= 1;
                    self.x_dir = 1;
                } else if self.px > self.bx[l] {
                    self.bx[l] += 1;
                    self.x_dir = -1;
                }
                if !self.sideways {
                    if self.py < self.by[l] {
                        self.by[l] -= 1;
                        self.y_dir = 1;
                    } else if self.py > self.by[l] {
                        self.by[l] += 1;
                        self.y_dir = -1;
                    }
                }
                if self.pf(self.bx[l], self.by[l]) == NULL {
                    self.gotoxy(self.bx[l] + self.x_dir, self.by[l] + self.y_dir);
                    self.write(" ");
                    self.gotoxy(self.bx[l], self.by[l]);
                    self.col(6, 7);
                    self.wc(MBLOCK);
                    self.sound(20);
                    self.delay(1);
                    self.nosound();
                    self.set_pf(self.bx[l], self.by[l], 38);
                } else {
                    self.bx[l] += self.x_dir;
                    self.by[l] += self.y_dir;
                    self.set_pf(self.bx[l], self.by[l], 38);
                }
            }
            if self.random(7) == 1 {
                self.player_move();
            }
        }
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
                    self.fp[*i as usize] = value.bytes();
                }
                Stmt::Assign { name, index: Some(i), value } if name == "df" => {
                    self.df[*i as usize] = value.bytes();
                }
                Stmt::Assign { name, index: None, value } => match name.as_str() {
                    "fast" => self.fast = value.int() as u8,
                    "hidestairs" => self.hide_stairs = value.bool(),
                    "hidegems" => self.hide_gems = value.bool(),
                    "hidecreate" => self.hide_create = value.bool(),
                    "hidembloc" | "hidemblock" => self.hide_mblock = value.bool(),
                    "hideopenwall" => self.hide_open_wall = value.bool(),
                    "hidetrap" => self.hide_trap = value.bool(),
                    "hiderock" => self.hide_rock = value.bool(),
                    "hidelevel" => self.hide_level = value.bool(),
                    "gravon" => self.grav_on = value.bool(),
                    "sideways" => self.sideways = value.bool(),
                    "lavaflow" => self.lava_flow = value.bool(),
                    "magicewalls" => self.magic_e_walls = value.bool(),
                    "gravrate" => self.grav_rate = value.int(),
                    "lavarate" => self.lava_rate = value.int(),
                    "treerate" => self.tree_rate = value.int(),
                    "evaporate" => self.evapo_rate = value.int(),
                    other => panic!("level source: unknown variable {other}"),
                },
                Stmt::Call { name, args } => match name.as_str() {
                    "convert_format" => self.convert_format(),
                    "makefloor" => {
                        let a: Vec<i32> = args.iter().map(|v| v.int()).collect();
                        self.make_floor(a[0] as u8, a[1], a[2], a[3], a[4]);
                    }
                    other => panic!("level source: unknown call {other}"),
                },
                other => panic!("level source: {other:?}"),
            }
        }
    }

    /// For the stairs and Restore: the level procedure, or a random level.
    pub(crate) fn has_level_procedure(n: i32) -> bool {
        matches!(
            n,
            1 | 2 | 4 | 6 | 8 | 9 | 11 | 13 | 14 | 15 | 18 | 20 | 22 | 24 | 26 | 28 | 30 | 32 | 33 | 34
                | 35 | 37 | 40 | 42 | 44 | 46 | 48 | 52 | 53 | 54 | 55 | 56 | 59 | 61 | 64 | 66 | 68
                | 70 | 72 | 74 | 75
        )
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
        (seen >= 10 && (1..=75).contains(&s.level)).then_some(s)
    }
}

/// The whole program on the PC it is given.
pub fn run(d: Dos) {
    let mut g = Lost::new(d);
    play(&mut g);
}

/// Runs the game until it ends, catching the `Halt` that ends it.
pub fn play(game: &mut Lost) -> bool {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.run()));
    match r {
        Ok(()) => true,
        Err(e) if e.is::<Halt>() => true,
        Err(e) => std::panic::resume_unwind(e),
    }
}

#[cfg(test)]
mod tests;
