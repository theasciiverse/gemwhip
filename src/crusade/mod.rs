//! The Final Crusade of Kroz (Scott Miller, 1990), translated from
//! `source/SUPERKZ/FINAL`: CRUSADE.PAS (this file and `moves.rs`, its
//! Move), CRUSADE.LEV (`unit.rs`), CRUSADE.TIT (`screens.rs`) and
//! CRUSADE.MON (`monsters.rs`). The level layouts (CRUSADE.LEV's level
//! procedures and `Define_Levels`) are read from the Pascal source itself
//! (`crate::pascal`).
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

pub const ID: &str = "gemwhip-crusade";
pub const TITLE: &str = "Gemwhip: The Final Crusade";

const CRUSADE_LEV: &[u8] = include_bytes!("../../source/SUPERKZ/FINAL/CRUSADE.LEV");

// The objects' characters (CRUSADE.PAS's constants). The invisible ones
// (Quake, IBlock's twin IWall, Stop, the traps and spells) are #0 and
// never drawn.
pub const BLOCK: u8 = 178; // X  4
pub const WHIP: u8 = 244; // W  5
pub const STAIRS: u8 = 240; // L  6
pub const CHEST: u8 = 67; // C  7
pub const SLOW_TIME: u8 = 232; // S  8
pub const GEM: u8 = 4; // +  9
pub const INVISIBLE: u8 = 173; // I 10
pub const TELEPORT: u8 = 24; // T 11
pub const KEY: u8 = 140; // K 12
pub const DOOR: u8 = 236; // D 13
pub const WALL: u8 = 219; // # 14
pub const SPEED_TIME: u8 = 233; // F 15
pub const TRAP: u8 = 249; // . 16
pub const RIVER: u8 = 247; // R 17
pub const POWER: u8 = 9; // Q 18
pub const FOREST: u8 = 176; // / 19
pub const TREE: u8 = 177; // \ 20
pub const BOMB: u8 = 157; // B 21
pub const LAVA: u8 = 178; // V 22
pub const PIT: u8 = 176; // = 23
pub const YOUTH: u8 = 3; // A 24
pub const TUNNEL: u8 = 239; // U 25
pub const FREEZE: u8 = 159; // Z 26
pub const NUGGET: u8 = 15; // * 27
pub const ZAP: u8 = 30; // % 34
pub const CREATE: u8 = 31; // ] 35
pub const GENERATOR: u8 = 6; // G 36
pub const MBLOCK: u8 = 178; // M 38
pub const PLAYER: u8 = 2; // P 40
pub const TABLET: u8 = 254; // ! 42
pub const ZBLOCK: u8 = 178; // O 43
pub const CHANCE: u8 = 63; // ? 45
pub const STATUE: u8 = 1; // > 46
pub const OSPELL1: u8 = 127; // ± 58
pub const GBLOCK: u8 = 178; // Y 64
pub const ROCK: u8 = 79; // 0 65
pub const EWALL: u8 = 88; // ~ 66

pub const NULL: i32 = 0;
pub const TOT_OBJECTS: usize = 67;
pub const XBOT: i32 = 2;
pub const XTOP: i32 = 65;
pub const YBOT: i32 = 2;
pub const YTOP: i32 = 24;
pub const YSIZE: i32 = 23;
pub const XSIZE: i32 = 64;
pub const TMAX: usize = 9;
/// CRUSADE.LEV's `Bottom`: the number of levels.
pub const BOTTOM: usize = 25;

#[derive(Clone, Debug, Default)]
pub struct HsEntry {
    pub name: String,
    pub high_score: i64,
    pub high_level: i64,
}

/// SaveType, kept as text in CRUSADE.SAV.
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

/// The game's globals (CRUSADE.LEV's and CRUSADE.PAS's `var`s) and the PC
/// it runs on.
pub struct Crusade {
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
    pub hide_trap: bool,
    pub hide_rock: bool,
    pub hide_stairs: bool,
    pub hide_open_wall: bool,
    pub hide_create: bool,
    pub hide_mblock: bool,
    pub hide_level: bool,
    pub hide_gems: bool,
    pub color: bool,
    /// The level procedures and Define_Levels of CRUSADE.LEV.
    pub source: HashMap<String, Vec<Stmt>>,
    /// Tests: called when the game looks for a key and none is waiting.
    pub bot: Option<fn(&mut Crusade)>,
}

impl Crusade {
    pub fn new(d: Dos) -> Crusade {
        Crusade {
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
            hide_trap: false,
            hide_rock: false,
            hide_stairs: false,
            hide_open_wall: false,
            hide_create: false,
            hide_mblock: false,
            hide_level: false,
            hide_gems: false,
            color: false,
            source: pascal::procedures(&crate::names::levels(CRUSADE_LEV)),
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

    pub(crate) fn found(&self, n: i32) -> bool {
        (0..256).contains(&n) && self.found[n as usize]
    }

    pub(crate) fn add_found(&mut self, n: i32) {
        if (0..256).contains(&n) {
            self.found[n as usize] = true;
        }
    }

    /// `if not(n in FoundSet) then begin FoundSet:=FoundSet+[n]; Flash(..) end`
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

    // ---- CRUSADE.PAS ---------------------------------------------------------

    pub(crate) fn tablet_message(&mut self, level: i32) {
        match level {
            1 => self.flash(12, 25, "Search carefully the room below, Adventurer!"),
            3 => self.flash(7, 25, "Use the \"Boulder\", Luke!  (Creatures don't like them!)"),
            5 => self.flash(7, 25, "Be wary, Adventurer, for not all creatures can be seen!"),
            7 => self.flash(10, 25, "Adventurer, sometimes Gems can be crystal clear!"),
            9 => self.flash(9, 25, "Ah ha, Adventurer, you fell for the obvious trap!"),
            11 => self.flash(7, 25, "You've done well..so far.  But you shall not succeed!"),
            13 => self.flash(8, 25, "Invisible creatures patrol this area...stay guarded!"),
            15 => self.flash(9, 25, "Cross the lava if you dare:  you'll lose 20 Gems!"),
            17 => self.flash(7, 25, "Things are never as they appear--look for the hidden."),
            19 => self.flash(7, 25, "Stay on the trail, Adventurer, if you wish to succeed!"),
            20 => self.flash(9, 25, "You've finally discovered \"The Fountain of Youth!\""),
            21 => self.flash(7, 25, "Follow the secret passage, Adventurer--or die trying!"),
            22 => self.flash(7, 25, "Are you sure you kwow where you're going, Adventurer?"),
            24 => self.flash(11, 25, "Act quickly, or be forever trapped in Lava!!!"),
            25 => self.flash(6, 25, "So close, Adventurer.  (The top, left corner might help.)"),
            _ => {}
        }
    }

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
            self.keep_i_vars(); // SAVE/RESTORE VARIABLES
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
                    | 45 | 47..=51 | 57 | 60 | 64)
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
                    "slow" => self.slow = value.int() as u8,
                    "medium" => self.medium = value.int() as u8,
                    "fast" => self.fast = value.int() as u8,
                    "hidestairs" => self.hide_stairs = value.bool(),
                    "hidegems" => self.hide_gems = value.bool(),
                    "hidecreate" => self.hide_create = value.bool(),
                    "hidemblock" => self.hide_mblock = value.bool(),
                    "hideopenwall" => self.hide_open_wall = value.bool(),
                    "hidetrap" => self.hide_trap = value.bool(),
                    "hiderock" => self.hide_rock = value.bool(),
                    "hidelevel" => self.hide_level = value.bool(),
                    "lavaflow" => self.lava_flow = value.bool(),
                    "lavarate" => self.lava_rate = value.int(),
                    other => panic!("level source: unknown variable {other}"),
                },
                Stmt::Call { name, .. } => match name.as_str() {
                    "convert_format" => self.convert_format(),
                    other => panic!("level source: unknown call {other}"),
                },
                other => panic!("level source: {other:?}"),
            }
        }
    }

    /// The levels with a procedure in CRUSADE.LEV; the rest are random.
    pub(crate) fn has_level_procedure(n: i32) -> bool {
        matches!(n, 1 | 3 | 5 | 7 | 9 | 11 | 13 | 15 | 17 | 19 | 20..=25)
    }

    /// `case Level of 1:Level1; ... else Create_PlayField; end`
    pub(crate) fn next_level(&mut self) {
        log::info!("level {}", self.level);
        if Crusade::has_level_procedure(self.level) {
            self.level_procedure(self.level);
        } else {
            self.create_playfield();
        }
    }

    /// The "special conditions" lines after the level is made, in Move's
    /// stairs and in Restore.
    pub(crate) fn special_conditions(&mut self) {
        if self.level == 2 {
            self.hide_trap = true;
        }
        if self.level == 6 {
            self.slow = 142;
        }
        if self.level == 8 {
            self.hide_level = true;
        }
        if self.level == 10 {
            self.lava_flow = true;
            self.lava_rate = 50;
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
                        .filter(|&n: &u8| (n as usize) <= TOT_OBJECTS)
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
    let mut g = Crusade::new(d);
    play(&mut g);
}

/// Runs the game until it ends, catching the `Halt` that ends it.
pub fn play(game: &mut Crusade) -> bool {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game.run()));
    match r {
        Ok(()) => true,
        Err(e) if e.is::<Halt>() => true,
        Err(e) => std::panic::resume_unwind(e),
    }
}

#[cfg(test)]
mod tests;
