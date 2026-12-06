//! LOST3.TIT (the title and menu) and LOST4.TIT (the opening questions,
//! the side panel, random levels, drawing the field, the keyboard, the
//! whip, spears and the Tome).

use super::*;

impl Lost {
    // ---- LOST4.TIT ----------------------------------------------------------

    pub(crate) fn screen(&mut self) {
        self.clear_keys();
        self.color = true;
        self.bak(0, 0);
        self.d.clrscr();
        self.bor(3);
        self.cur(3);
        self.col(9, 9);
        self.gotoxy(26, 2);
        self.write("THE LOST ADVENTURES OF KROZ");
        self.gotoxy(18, 10);
        self.col(15, 7);
        self.write("Is your screen Color or Monochrome (C/M)? C");
        let (x, y) = (self.d.wherex(), self.d.wherey());
        self.gotoxy(x - 1, y);
        self.cur(2);
        self.ch = self.read_kbd();
        self.sound(500);
        self.delay(30);
        self.nosound();
        if self.ch.to_ascii_uppercase() == b'M' {
            self.d.textmode_bw80();
            self.color = false;
        } else {
            self.color = true;
        }
        self.bak(0, 0);
        self.gotoxy(18, 10);
        self.d.delline();
        self.gotoxy(9, 17);
        self.d.textcolor(7);
        self.write("If you have an older PC (like an XT model) choose \"S\" for Slow.");
        self.gotoxy(10, 19);
        self.write("If you have a PC AT, 80386 chip, etc., choose \"F\" for Fast.");
        self.gotoxy(32, 21);
        self.write("(Default = Slow)");
        self.col(15, 15);
        self.gotoxy(28, 14);
        self.write("Slow or Fast PC (S/F)? S");
        let (x, y) = (self.d.wherex(), self.d.wherey());
        self.gotoxy(x - 1, y);
        self.ch = self.read_kbd();
        self.sound(300);
        self.delay(30);
        self.nosound();
        self.fast_pc = self.ch.to_ascii_uppercase() == b'F';
        self.d.machine = if self.fast_pc { crate::dos::AT386 } else { crate::dos::XT };
        log::info!("colour {} fast PC {}", self.color, self.fast_pc);
        self.d.clrscr();
    }

    pub(crate) fn init_screen(&mut self) {
        self.slow = 142;
        self.medium = 153;
        self.fast = 234;
        self.restart = false;
        self.score = 0;
        self.level = 1;
        self.whips = 0;
        self.teleports = 0;
        self.keys = 0;
        self.whip_power = 2;
        match self.difficulty {
            9 => {
                self.gems = 250;
                self.whips = 100;
                self.teleports = 50;
                self.keys = 1;
                self.whip_power = 3;
            }
            8 => self.gems = 20,
            5 => self.gems = 15,
            2 => self.gems = 10,
            _ => {}
        }
        self.floor_pattern = false;
        self.replacement = NULL;
        self.bonus = 0;
        self.lava_flow = false;
        self.lava_rate = 0;
        self.evapo_rate = 0;
        self.magic_e_walls = false;
        self.grav_on = false;
        self.grav_rate = 20;
        self.grav_counter = 0;
        self.tree_rate = -1;
        self.hide_rock = false;
        self.hide_stairs = false;
        self.hide_level = false;
        self.hide_create = false;
        self.hide_open_wall = false;
        self.hide_trap = false;
        self.hide_gems = false;
        self.hide_mblock = false;
        self.found = [false; 256];
        if matches!(self.difficulty, 2 | 9) {
            self.found = [true; 256];
        }
        self.gen_num = 0;
        self.sideways = false;
        self.one_move = false;
        self.gen_factor = if self.fast_pc { 28 } else { 17 };
        if self.mix_up {
            self.gems = 60;
            self.whips = 30;
            self.teleports = 15;
            self.keys = 2;
            self.found = [false; 256];
            for n in 0..=TOT_OBJECTS {
                self.found[n] = true;
            }
        }
        self.px = self.random(XSIZE) + XBOT;
        self.py = self.random(YSIZE) + YBOT;
        self.b_time = if self.fast_pc { 9 } else { 2 };
        self.s_time = if self.fast_pc { 10 } else { 3 };
        self.m_time = if self.fast_pc { 8 } else { 2 };
        self.f_time = if self.fast_pc { 6 } else { 1 };
        self.skip_time = 0;
        for x in 1..=TMAX {
            self.t[x] = -1;
        }
        self.t[1] = 5;
        self.t[2] = 6;
        self.t[3] = 7;
        self.t[8] = 6;
        if self.color {
            self.d.window(67, 1, 80, 25);
            self.bak(1, 0);
            self.d.clrscr();
            self.d.window(1, 1, 80, 25);
        }
        self.col(14, 7);
        self.print(71, 1, "Score");
        self.print(71, 4, "Level");
        self.print(71, 7, "Gems");
        self.print(71, 10, "Whips");
        self.print(69, 13, "Teleports");
        self.print(71, 16, "Keys");
        self.col(11, 7);
        self.bak(4, 0);
        self.print(70, 19, "OPTIONS");
        self.bak(1, 0);
        for (y, k, rest) in [
            (20, "W", "hip"),
            (21, "T", "eleport"),
            (22, "P", "ause"),
            (23, "Q", "uit"),
            (24, "S", "ave"),
            (25, "R", "estore"),
        ] {
            self.gotoxy(70, y);
            self.col(15, 15);
            self.write(k);
            self.col(7, 7);
            self.write(rest);
        }
    }

    pub(crate) fn parse_field(&mut self) {
        let df = self.df[self.level as usize].clone();
        let mut slot = 1usize;
        for counter in 1..=TOT_OBJECTS {
            // copy(DF[Level],Slot,3) without its leading spaces, then Val
            let fetch: Vec<u8> = df.iter().skip(slot - 1).take(3).copied().collect();
            let mut f: &[u8] = &fetch;
            if f.first() == Some(&b' ') {
                f = &f[1..];
            }
            if f.first() == Some(&b' ') {
                f = &f[1..];
            }
            self.parsed[counter] = val(f);
            slot += 3;
        }
    }

    pub(crate) fn create_playfield(&mut self) {
        self.s_num = 0;
        self.m_num = 0;
        self.f_num = 0;
        self.b_num = 0;
        self.gen_num = 0;
        self.lava_flow = false;
        self.t[9] = -1;
        for x in 1..=999 {
            self.sx[x] = 0;
            self.sy[x] = 0;
            self.mx[x] = 0;
            self.my[x] = 0;
            self.fx[x] = 0;
            self.fy[x] = 0;
        }
        for x in 1..=1300 {
            self.bx[x] = 0;
            self.by[x] = 0;
        }
        self.new_gem_color();
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                self.set_pf(x, y, 0);
            }
        }
        self.set_pf(self.px, self.py, 40);
        self.parse_field();
        for obj in 1..=TOT_OBJECTS as i32 {
            let n = self.parsed[obj as usize];
            for _ in 1..=n {
                self.done = false;
                loop {
                    let xs = self.random(XSIZE) + XBOT;
                    let ys = self.random(YSIZE) + YBOT;
                    if self.pf(xs, ys) == 0 {
                        self.set_pf(xs, ys, obj);
                        self.done = true;
                        match obj {
                            1 => {
                                self.s_num += 1;
                                self.sx[self.s_num as usize] = xs;
                                self.sy[self.s_num as usize] = ys;
                            }
                            2 => {
                                self.m_num += 1;
                                self.mx[self.m_num as usize] = xs;
                                self.my[self.m_num as usize] = ys;
                            }
                            3 => {
                                self.f_num += 1;
                                self.fx[self.f_num as usize] = xs;
                                self.fy[self.f_num as usize] = ys;
                            }
                            36 => self.gen_num += 1,
                            38 => {
                                self.b_num += 1;
                                self.bx[self.b_num as usize] = xs;
                                self.by[self.b_num as usize] = ys;
                            }
                            46 => self.t[9] = 32000,
                            _ => {}
                        }
                    }
                    if self.done {
                        break;
                    }
                }
            }
        }
    }

    pub(crate) fn display_playfield(&mut self) {
        for xl in XBOT..=XTOP {
            for yl in YBOT..=YTOP {
                let v = self.pf(xl, yl);
                if (v > 0 || self.floor_pattern) && !self.hide_level {
                    self.gotoxy(xl, yl);
                    self.draw_object(v, xl, yl);
                }
            }
        }
        self.floor_pattern = false;
    }

    fn chance_or(&mut self, odds: i32) -> bool {
        if self.random(odds) == 0 {
            self.col(15, 7);
            self.wc(CHANCE);
            true
        } else {
            false
        }
    }

    /// One cell of Display_Playfield's big case.
    fn draw_object(&mut self, v: i32, xl: i32, yl: i32) {
        match v {
            0 => {
                self.col(self.cf1, self.cf2);
                self.bak(self.bf1, self.bf2);
                self.wc(self.tile);
                self.bak(0, 0);
            }
            1 => {
                self.col(12, 7);
                self.wc(self.slow);
            }
            2 => {
                self.col(10, 7);
                self.wc(self.medium);
            }
            3 => {
                self.col(9, 7);
                self.wc(self.fast);
            }
            4 => {
                if self.level != 71 {
                    self.col(6, 7);
                    self.wc(BLOCK);
                }
            }
            5 => {
                self.col(15, 7);
                self.wc(WHIP);
            }
            6 => {
                if !self.hide_stairs {
                    self.bak(7, 7);
                    self.col(16, 16);
                    self.wc(STAIRS);
                    self.bak(0, 0);
                }
            }
            7 => {
                if !self.chance_or(20) {
                    self.col(14, 7);
                    self.bak(4, 0);
                    self.wc(CHEST);
                    self.bak(0, 0);
                }
            }
            8 => {
                if !self.chance_or(35) {
                    self.col(11, 7);
                    self.wc(SLOW_TIME);
                }
            }
            9 => {
                if !self.hide_gems {
                    self.col(self.gem_color, 7);
                    self.wc(GEM);
                }
            }
            10 => {
                self.col(2, 7);
                self.wc(INVISIBLE);
            }
            11 => {
                self.col(13, 7);
                self.wc(TELEPORT);
            }
            12 => {
                if !self.chance_or(25) {
                    self.col(12, 15);
                    self.wc(KEY);
                }
            }
            13 => {
                self.bak(5, 7);
                self.col(3, 0);
                self.wc(DOOR);
                self.bak(0, 0);
            }
            14 => {
                self.col(6, 7);
                self.wc(WALL);
            }
            15 => {
                if !self.chance_or(10) {
                    self.col(11, 7);
                    self.wc(SPEED_TIME);
                }
            }
            16 => {
                if !self.hide_trap {
                    self.col(7, 7);
                    self.wc(TRAP);
                }
            }
            17 => {
                if self.level == 56 {
                    self.col(12, 16);
                    self.bak(4, 7);
                    self.wc(LAVA);
                    self.bak(0, 0);
                } else {
                    self.col(9, 0);
                    self.bak(1, 7);
                    self.wc(RIVER);
                    self.bak(0, 0);
                }
            }
            18 => {
                if !self.chance_or(15) {
                    self.col(15, 7);
                    self.wc(POWER);
                }
            }
            19 => {
                self.col(2, 7);
                self.wc(FOREST);
                self.bak(0, 0);
            }
            20 | 252 => {
                self.col(6, 0);
                self.bak(2, 7);
                self.wc(TREE);
                self.bak(0, 0);
            }
            21 => {
                if !self.chance_or(40) {
                    self.col(15, 7);
                    self.wc(BOMB);
                }
            }
            22 => {
                self.col(12, 16);
                self.bak(4, 7);
                self.wc(LAVA);
                self.bak(0, 0);
            }
            23 => {
                self.col(7, 7);
                self.wc(PIT);
            }
            24 => {
                self.col(31, 31);
                self.bak(5, 0);
                self.wc(TOME);
                self.bak(0, 0);
            }
            25 => {
                self.col(15, 7);
                self.wc(TUNNEL);
            }
            26 => {
                self.col(11, 7);
                self.wc(FREEZE);
            }
            27 => {
                self.col(self.art_color, 7);
                self.wc(NUGGET);
            }
            28 => {
                self.chance_or(15);
            }
            29..=32 => {}
            34 => {
                self.col(12, 7);
                self.wc(ZAP);
            }
            35 => {
                if !self.hide_create {
                    self.col(15, 7);
                    self.wc(CHANCE);
                }
            }
            36 => {
                self.col(30, 31);
                self.wc(GENERATOR);
            }
            38 => {
                if !self.hide_mblock {
                    self.col(6, 7);
                    self.wc(MBLOCK);
                }
            }
            33 | 37 | 39 | 67 | 224..=231 => {}
            40 => {
                self.bak(7, 7);
                self.col(16, 16);
                self.wc(STAIRS);
                self.bak(0, 0);
            }
            41 => {}
            42 => {
                self.col(9, 7);
                self.wc(TABLET);
            }
            43 => {
                self.col(6, 7);
                self.wc(ZBLOCK);
            }
            44 => {}
            45 => {
                self.col(15, 7);
                self.wc(CHANCE);
            }
            46 => {
                self.col(31, 23);
                self.wc(STATUE);
            }
            48 => {
                self.col(14, 15);
                self.write("K");
            }
            49 => {
                self.col(14, 15);
                self.write("R");
            }
            50 => {
                self.col(14, 15);
                self.write("O");
            }
            51 => {
                self.col(14, 15);
                self.write("Z");
            }
            52 | 53 => {
                self.col(6, 7);
                self.wc(WALL);
            }
            54 => {
                self.col(7, 7);
                self.wc(WALL);
            }
            55..=57 => {}
            58..=60 => {
                if !self.hide_open_wall {
                    self.col(11, 7);
                    self.wc(OSPELL1);
                }
            }
            61..=63 => {}
            68..=74 => {}
            64 => {
                self.col(7, 7);
                self.wc(GBLOCK);
            }
            65 => {
                if !self.hide_rock {
                    self.col(7, 7);
                    self.wc(ROCK);
                }
            }
            66 => {
                self.col(12, 0);
                self.bak(4, 7);
                self.wc(EWALL);
                self.bak(0, 0);
            }
            47 => {
                self.chance_or(20);
            }
            75 => {
                self.col(7, 7);
                self.wc(ROPE);
            }
            76..=80 => {
                self.col(7, 7);
                self.wc(DROP_ROPE);
            }
            82 => {
                self.col(7, 7);
                self.wc(SHOOT_RIGHT);
            }
            83 => {
                self.col(7, 7);
                self.wc(SHOOT_LEFT);
            }
            81 => {
                self.col(31, 31);
                self.wc(AMULET);
            }
            180 => self.punct(b'.'),
            181 => self.punct(b'?'),
            182 => self.punct(b'\''),
            183 => self.punct(b','),
            184 => self.punct(b':'),
            195 => self.punct(b'!'),
            _ => {
                let c = self.pf(xl, yl) as u8;
                self.punct(c.to_ascii_uppercase());
            }
        }
    }

    fn punct(&mut self, c: u8) {
        self.col(15, 0);
        self.bak(6, 7);
        self.wc(c);
        self.bak(0, 0);
    }

    pub(crate) fn get_key(&mut self) -> i32 {
        if !self.keypressed() {
            return 0;
        }
        let key = self.read_kbd();
        if key == 27 {
            if self.keypressed() {
                // key must be an extended character
                let key = self.read_kbd();
                if matches!(key, 72 | 80 | 77 | 75 | 71 | 79 | 73 | 81) {
                    log::debug!("key: scan {key}");
                    key as i32 + 100
                } else {
                    self.bad_key_sound();
                    0
                }
            } else {
                81
            }
        } else {
            log::debug!("key: {:?}", key as char);
            match key {
                40 => {
                    if self.difficulty == 9 {
                        self.set_pf(self.px + 1, self.py, 6);
                        self.sound(2000);
                        self.delay(40);
                        self.nosound();
                    }
                    0
                }
                41 => {
                    if self.difficulty == 9 {
                        self.gems = 150;
                        self.whips = 99;
                        self.teleports = 99;
                        self.keys = 9;
                        self.update_info();
                    }
                    0
                }
                43 => {
                    self.found = [false; 256];
                    self.flash(13, 25, "Newly found object desciptions are reset.");
                    0
                }
                45 => {
                    self.found = [true; 256];
                    self.flash(10, 25, "References to new objects will not be displayed.");
                    0
                }
                119 | 87 => 87,
                116 | 84 => 84,
                112 | 80 => 80,
                113 | 81 => 81,
                115 | 83 => 83,
                114 | 82 => 82,
                117 | 85 => 171,
                105 | 73 => 172,
                111 | 79 => 173,
                106 | 74 => 175,
                107 | 75 => 177,
                110 | 78 => 179,
                109 | 77 => 180,
                44 => 181,
                _ => {
                    self.bad_key_sound();
                    0
                }
            }
        }
    }

    fn bad_key_sound(&mut self) {
        self.sound(540);
        self.delay(40);
        for _ in 1..=4 {
            self.sound(100);
            self.delay(15);
            self.nosound();
            self.delay(15);
        }
        self.nosound();
    }

    /// The whip at one cell around the player.
    pub(crate) fn hit(&mut self, x: i32, y: i32, ch: u8) {
        let mut thing = self.pf(x, y);
        self.bak(0, 0);
        let n = if self.fast_pc { 150 } else { 45 };
        for _ in 1..=n {
            let r = self.random(16);
            self.col(r, 15);
            self.gotoxy(x, y);
            self.wc(ch);
        }
        self.gotoxy(x, y);
        match thing {
            1..=3 => {
                self.set_pf(x, y, 0);
                self.write(" ");
                self.score += thing as i64;
                self.sound(400);
                self.delay(20);
                self.sound(90);
            }
            4 | 19 | 20 | 252 => {
                let mut i = self.whip_power;
                if thing == 19 {
                    i = 8;
                }
                let glyph = match thing {
                    4 => BLOCK,
                    19 => FOREST,
                    _ => TREE,
                };
                // Thing now holds the character: Block, Forest and Tree
                thing = glyph as i32;
                if self.random(7) < i {
                    self.write(" ");
                    self.set_pf(x, y, 0);
                    self.noise_down(if self.fast_pc { 5700 } else { 3300 });
                    self.sound(90);
                } else {
                    self.sound(130);
                    self.delay(25);
                    self.sound(90);
                    self.col(6, 7);
                    if thing == TREE as i32 {
                        self.col(6, 0);
                        self.bak(2, 7);
                    } else if thing == FOREST as i32 {
                        // Forest is the same character as Block (#219 is
                        // Wall, #178 Block); Forest's colour only when
                        // the character matches
                        self.col(2, 7);
                    }
                    self.wc(thing as u8);
                    if thing == TREE as i32 {
                        self.bak(0, 0);
                    }
                }
            }
            6 => {
                self.col(16, 16);
                self.bak(7, 7);
                self.wc(STAIRS);
                self.bak(0, 0);
            }
            10 | 15 | 16 | 18 | 36 | 48..=51 => {
                self.set_pf(x, y, NULL);
                self.write(" ");
                self.sound(400);
                self.delay(20);
                self.sound(90);
                if thing == 36 {
                    self.noise_down(if self.fast_pc { 5700 } else { 3300 });
                    self.sound(90);
                    self.add_score(36);
                    self.gen_num -= 1;
                }
            }
            5 => {
                self.col(15, 7);
                self.wc(WHIP);
            }
            7 => {
                self.col(14, 7);
                self.bak(4, 0);
                self.wc(CHEST);
                self.bak(0, 0);
            }
            8 => {
                self.col(11, 7);
                self.wc(SLOW_TIME);
            }
            9 => {
                self.col(self.gem_color, 7);
                self.wc(GEM);
            }
            11 => {
                self.col(13, 7);
                self.wc(TELEPORT);
            }
            12 => {
                self.col(12, 15);
                self.wc(KEY);
            }
            13 => {
                self.col(3, 0);
                self.bak(5, 7);
                self.wc(DOOR);
                self.bak(0, 0);
            }
            14 | 52 | 53 => {
                self.col(6, 7);
                self.wc(WALL);
            }
            54 => {
                self.col(7, 7);
                self.wc(WALL);
            }
            17 => {
                self.col(9, 0);
                self.bak(1, 7);
                self.wc(RIVER);
                self.bak(0, 0);
            }
            21 => {
                self.col(15, 7);
                self.wc(BOMB);
            }
            22 => {
                self.col(12, 16);
                self.bak(4, 7);
                self.wc(LAVA);
                self.bak(0, 0);
            }
            23 => {
                self.col(7, 7);
                self.wc(PIT);
            }
            24 => {
                self.col(31, 31);
                self.bak(5, 0);
                self.wc(TOME);
                self.bak(0, 0);
            }
            25 => {
                self.col(15, 7);
                self.wc(TUNNEL);
            }
            26 => {
                self.col(11, 7);
                self.wc(FREEZE);
            }
            27 => {
                self.col(self.art_color, 7);
                self.wc(NUGGET);
            }
            28..=31 | 33 | 37 | 39 | 41 | 44 | 67 | 224..=231 => {
                self.col(0, 0);
                self.bak(0, 0);
                self.write(" ");
            }
            32 => {
                self.set_pf(x, y, NULL);
                self.write(" ");
            }
            34 => {
                self.col(12, 7);
                self.wc(ZAP);
            }
            35 => {
                self.col(14, 7);
                self.wc(CREATE);
            }
            42 => {
                self.col(9, 7);
                self.wc(TABLET);
            }
            45 => {
                self.col(15, 7);
                self.wc(CHANCE);
            }
            58..=60 => {
                self.col(11, 7);
                self.wc(OSPELL1);
            }
            66 => {
                self.col(12, 0);
                self.bak(4, 7);
                self.wc(EWALL);
                self.bak(0, 0);
            }
            47 | 55..=57 | 61..=63 | 68..=74 => self.write(" "),
            76..=80 => {
                self.col(7, 7);
                self.wc(DROP_ROPE);
            }
            75 => {
                self.col(7, 7);
                self.wc(ROPE);
            }
            81 => {
                self.col(31, 31);
                self.wc(AMULET);
            }
            82 => {
                self.col(7, 7);
                self.wc(SHOOT_RIGHT);
            }
            83 => {
                self.col(7, 7);
                self.wc(SHOOT_LEFT);
            }
            46 => {
                self.noise_down(if self.fast_pc { 5700 } else { 3300 });
                self.sound(90);
                if self.random(50) < self.whip_power {
                    self.write(" ");
                    self.set_pf(x, y, 0);
                    for _ in 1..=32000 {
                        let r = self.random(5000);
                        self.sound(r);
                    }
                    self.noise_down(18900);
                    self.nosound();
                    self.score += 10;
                    self.t[9] = -1;
                    self.update_info();
                    self.clear_keys();
                    self.flash(7, 25, "You've destroyed the Statue!  Your Gems are now safe.");
                    self.sound(90);
                } else {
                    self.col(31, 23);
                    self.wc(STATUE);
                }
            }
            65 => {
                if self.random(30) < self.whip_power {
                    self.write(" ");
                    self.set_pf(x, y, 0);
                    self.noise_down(if self.fast_pc { 8700 } else { 5300 });
                    self.sound(90);
                    self.score += 100;
                    self.update_info();
                } else {
                    self.noise_down(if self.fast_pc { 4700 } else { 2300 });
                    self.sound(90);
                    self.col(7, 7);
                    self.wc(ROCK);
                }
            }
            38 | 43 | 64 => {
                if self.random(7) < self.whip_power {
                    self.write(" ");
                    self.set_pf(x, y, NULL);
                    self.noise_down(if self.fast_pc { 5700 } else { 3300 });
                    self.sound(90);
                    self.add_score(38);
                } else {
                    self.sound(130);
                    self.delay(25);
                    self.sound(90);
                    if thing == 64 {
                        self.col(7, 7);
                    } else {
                        self.col(6, 7);
                    }
                    self.wc(BLOCK);
                }
            }
            0 => self.write(" "),
            _ => {
                self.col(15, 0);
                self.bak(6, 7);
                let c = self.pf(x, y) as u8;
                self.wc(c.to_ascii_uppercase());
                self.bak(0, 0);
            }
        }
    }

    /// `for i:=n downto 20 do sound(random(i))`: the crumbling noise.
    pub(crate) fn noise_down(&mut self, n: i32) {
        let mut i = n;
        while i >= 20 {
            let r = self.random(i);
            self.sound(r);
            i -= 1;
        }
    }

    pub(crate) fn secret_message(&mut self) {
        for x in 20..=8000 {
            self.sound(x);
        }
        self.nosound();
        self.clear_keys();
        self.flash(4, 25, "You notice a secret message carved into the old tree...");
        self.flash(14, 25, "\"Goodness of Heart Overcomes Adversity.\"");
        self.flash(7, 25, "Reveal that you found this message to Scott Miller...");
        self.flash(3, 25, "And receive a \"MASTER KROZ CERTIFICATE\" to hang on your wall!!");
        self.flash(12, 25, "Only the first 100 players to report this...");
        self.flash(9, 25, "Will be awarded the certificate.  Congratulations!");
    }

    pub(crate) fn shoot(&mut self, xway: i32, yway: i32, human: bool, right: bool) {
        self.go(xway, yway, human);
        let mut x = self.px;
        let py = self.py;
        self.sound(x + 30);
        let step = if right { 1 } else { -1 };
        x += step; // flies over pits!!!!
        let stops = |v: i32| {
            matches!(v, 4 | 6 | 13 | 14 | 22 | 25 | 31 | 36 | 38 | 42 | 43 | 46 | 52..=54 | 64..=66 | 81)
        };
        loop {
            let inside = if right { x < 66 } else { x > 1 };
            if !(inside && !stops(self.pf(x, py))) {
                break;
            }
            for _ in 1..=60 {
                self.gotoxy(x, py);
                let r = self.random(15 + 1);
                self.col(r, 15);
                self.wc(196);
            }
            self.gotoxy(x, py);
            self.col(15, 15);
            self.wc(196);
            // these objects are ignored
            if !matches!(self.pf(x, py),
                0 | 17 | 23 | 28..=30 | 32 | 33 | 37 | 39 | 41 | 44 | 47 | 55..=57 | 61..=63 | 67..=75)
            {
                self.sound(300);
                self.delay(10);
                if matches!(self.pf(x, py), 1..=3) {
                    self.set_pf(x, py, 32);
                } else {
                    self.set_pf(x, py, NULL);
                }
            }
            self.sound(x + 30);
            self.gotoxy(x, py);
            self.col(7, 7);
            match self.pf(x, py) {
                17 => {
                    self.col(9, 0);
                    self.bak(1, 7);
                    self.wc(RIVER);
                    self.bak(0, 0);
                }
                23 => self.wc(PIT),
                75 => self.wc(ROPE),
                _ => self.write(" "),
            }
            x += step;
        }
        self.nosound();
        let obj = if right { 82 } else { 83 };
        if !self.found(obj) {
            self.add_found(obj);
            self.flash(20, 25, "You triggered a Magic Spear!");
        } else {
            self.clear_keys();
        }
    }

    pub(crate) fn tome_message(&mut self) {
        self.flash(9, 25, "You reach out to grab the Tome--an ancient book...");
        self.flash(8, 25, "that you hope will reveal the many secrets of Kroz.");
        self.flash(5, 25, "Suddenly, you feel a surge of electricity as you grasp...");
        self.flash(8, 25, "the Tome.  Your skin crawls and your vision blurrs!");
        self.flash(17, 25, "You decide to put the Tome back...");
        self.flash(11, 25, "You slowly raise it over it's pedestal and...");
        self.flash(7, 25, "tenderly place it on the sacred resting place, then...");
        self.flash(5, 25, "saddened, you slowly turn to walk away.......forever......");
        self.flash(30, 25, " BUT... ");
        self.flash(6, 25, "then you remember why you came here in the first place!");
        self.flash(7, 25, "So you grab the book and stick it in you duffel bag...");
    }

    pub(crate) fn tome_effects(&mut self) {
        self.bak(0, 0);
        let mut b = 7;
        while b >= 0 {
            for x in XBOT..=XTOP {
                for y in YBOT..=YTOP {
                    if self.pf(x, y) == NULL {
                        self.sound(x * y * (b + 1));
                        self.gotoxy(x, y);
                        let odd = b % 2 == 1;
                        self.col(b * 2, if odd { 7 } else { 0 });
                        self.wc(WALL);
                    }
                }
            }
            b -= 1;
        }
        self.nosound();
    }

    // ---- LOST3.TIT ----------------------------------------------------------

    pub(crate) fn title(&mut self) {
        self.nosound();
        self.clear_keys();
        self.cur(3);
        self.col(15, 15);
        self.bak(0, 0);
        self.d.clrscr();
        self.cur(3);
        self.gotoxy(28, 2);
        self.writeln("Apogee Software Presents");
        self.clear_keys();
        loop {
            self.gotoxy(1, 5);
            let r = self.random(15);
            self.col(r + 1, 7);
            for line in LOGO {
                self.writeln(line);
            }
            self.d.writeln();
            self.d.writeln();
            self.col(14, 15);
            let y = self.d.wherey();
            self.gotoxy(9, y);
            self.writeln("THE LOST ADVENTURES OF KROZ -- VOLUME SEVEN OF THE KROZ SERIES");
            self.d.writeln();
            let y = self.d.wherey();
            self.gotoxy(24, y);
            self.col(14, 7);
            self.writeln("Copyright (C) 1990 Scott Miller");
            self.d.writeln();
            self.d.writeln();
            self.col(11, 7);
            self.gotoxy(27, 25);
            self.write("Press any key to continue.");
            self.delay(300);
            if self.keypressed() {
                break;
            }
        }
        self.clear_keys();
        self.bak(1, 0);
        self.bor(4);
        self.d.clrscr();
        self.cur(3);
        self.gotoxy(25, 1);
        self.col(4, 7);
        self.bak(1, 0);
        self.write("▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄");
        self.gotoxy(25, 3);
        self.write("▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀");
        self.gotoxy(25, 5);
        self.col(15, 15);
        self.write("An Apogee Software Production");
        self.gotoxy(28, 7);
        self.write("Created by Scott Miller");
        self.gotoxy(1, 9);
        self.col(11, 7);
        self.writeln("  Revitalized from the Fountain of Youth you uncovered in your last adventure");
        self.writeln("  through Kroz,  you decide it's time once again to explore the vast mystical");
        self.writeln("  kingdom.  From your last journey through the underground world of Kroz, you");
        self.writeln("  noticed a new tunnel that requires further investigation.  What new mystery");
        self.writeln("  awaits below?  Your adrenaline level rises as you decend the secret tunnels");
        self.writeln("               that lead into the heart of Kroz.  One more time...");
        self.gotoxy(1, 17);
        self.col(10, 7);
        self.write("         Use the cursor keys to move yourself (");
        self.col(14, 15);
        self.wc(2);
        self.col(10, 7);
        self.writeln(") through the kingdom.");
        self.writeln("            Use your whip (press W) to destroy all nearby creatures.");
        self.writeln("       You are on your own to discover what other mysteries await--some");
        self.writeln("                           helpful, others deadly...");
        self.col(14, 7);
        self.gotoxy(13, 22);
        self.write("Are you a ");
        self.col(15, 15);
        self.write("N");
        self.col(14, 7);
        self.write("ovice, an ");
        self.col(15, 15);
        self.write("E");
        self.col(14, 7);
        self.write("xperienced or an ");
        self.col(15, 15);
        self.write("A");
        self.col(14, 7);
        self.write("dvanced player?");
        self.col(28, 16);
        self.wc(219);
        self.sound(220);
        self.delay(100);
        self.nosound();
        self.bak(4, 7);
        loop {
            loop {
                self.gotoxy(25, 2);
                let r = self.random(16);
                self.col(r, 0);
                self.write(" THE LOST ADVENTURES OF KROZ ");
                self.delay(50);
                if self.keypressed() {
                    break;
                }
            }
            self.ch = self.read_kbd();
            self.sound(300);
            self.delay(100);
            self.nosound();
            if matches!(self.ch.to_ascii_uppercase(), 13 | b'N' | b' ' | b'E' | b'A' | b'!') {
                break;
            }
        }
        self.sound(700);
        self.delay(100);
        self.nosound();
        self.gotoxy(13, 22);
        self.col(0, 0);
        self.bak(1, 0);
        for _ in 1..=28 {
            self.write("  ");
        }
        self.col(30, 31);
        self.bak(1, 0);
        match self.ch.to_ascii_uppercase() {
            b'E' => {
                self.difficulty = 5;
                self.gotoxy(34, 22);
                self.write("EXPERIENCED");
            }
            b'A' => {
                self.difficulty = 2;
                self.gotoxy(36, 22);
                self.write("ADVANCED");
            }
            b'!' => {
                self.difficulty = 9;
                self.gotoxy(34, 22);
                self.write("SECRET MODE");
            }
            _ => {
                self.difficulty = 8;
                self.gotoxy(37, 22);
                self.write("NOVICE");
            }
        }
        self.clear_keys();
        self.gotoxy(33, 25);
        self.col(7, 7);
        self.write("Press any key.");
        self.bak(4, 7);
        loop {
            self.gotoxy(25, 2);
            let r = self.random(16);
            self.col(r, 0);
            self.write(" THE LOST ADVENTURES OF KROZ ");
            self.delay(50);
            if self.keypressed() {
                break;
            }
        }
        self.clear_keys();

        self.shareware(true);

        // New menu screen starts here.
        let mut start_game = false;
        while !start_game {
            self.bor(1);
            self.bak(0, 0);
            self.d.clrscr();
            self.cur(3);
            self.col(15, 9);
            self.gotoxy(26, 2);
            self.write("THE LOST ADVENTURES OF KROZ");
            self.gotoxy(17, 4);
            self.col(6, 7);
            self.write("Copyright (c) 1990 Apogee Software Productions");
            self.gotoxy(25, 6);
            self.write("Version 1.0 -- by Scott Miller");
            self.gotoxy(4, 8);
            self.col(2, 7);
            self.writeln("THIS GAME MAY NOT BE DISTRIBUTED BY SHAREWARE OR PUBLIC DOMAIN LIBRARIES,");
            self.gotoxy(6, 9);
            self.write("NOR BULLETIN BOARD SYSTEMS.  ONLY ");
            self.col(10, 15);
            self.write("RETURN TO KROZ");
            self.col(2, 7);
            self.writeln(" MAY BE FREELY SHARED.");
            self.gotoxy(1, 10);
            self.col(4, 7);
            for _ in 1..=80 {
                self.wc(196);
            }
            for (y, k, rest) in [
                (12, "B", "egin your descent into Kroz..."),
                (14, "I", "nstructions"),
                (16, "M", "arketing Kroz"),
                (18, "S", "tory Behind Kroz"),
                (20, "O", "riginal Kroz Games"),
                (22, "A", "bout the Author"),
            ] {
                self.col(14, 15);
                self.gotoxy(28, y);
                self.write(k);
                self.col(11, 7);
                self.write(rest);
            }
            self.gotoxy(26, 24);
            self.col(15, 0);
            self.bak(1, 7);
            self.write("Your choice (B/I/M/S/O/A)? B");
            let (x, y) = (self.d.wherex(), self.d.wherey());
            self.gotoxy(x - 1, y);
            self.cur(2);
            self.clear_keys();
            self.ch = self.read_kbd();
            self.mix_up = self.ch.to_ascii_uppercase() == b'R';
            self.clear_keys();
            self.cur(3);
            match self.ch.to_ascii_uppercase() {
                b'I' => self.instructions(),
                b'M' => self.page(
                    10,
                    29,
                    "THE MARKETING OF KROZ",
                    "─────────────────────",
                    MARKETING,
                ),
                b'S' => {
                    self.page(13, 29, "THE STORY BEHIND KROZ", "─────────────────────", STORY1);
                    self.page_again(29, "THE STORY BEHIND KROZ", "─────────────────────", STORY2);
                }
                b'O' => self.page(
                    15,
                    28,
                    "THE ORIGINAL KROZ GAMES",
                    "───────────────────────",
                    ORIGINAL,
                ),
                b'A' => self.page_no_gap(6, 32, "ABOUT THE AUTHOR", "────────────────", AUTHOR),
                _ => {
                    // 'B', and anything else: DESCENT
                    let mut x = 100;
                    while x >= 20 {
                        let mut y = 10;
                        while y >= 1 {
                            self.sound(x * y * y);
                            self.delay(y / 2);
                            y -= 1;
                        }
                        x -= 1;
                    }
                    self.nosound();
                    start_game = true;
                }
            }
        }
        self.bak(0, 0);
        self.d.clrscr();
        self.bor(4);
    }

    /// A menu page: border colour, heading, a blank line, the text, then
    /// "Press any key to continue."
    fn page(&mut self, border: i32, hx: i32, head: &str, rule: &str, text: &[&str]) {
        self.bor(border);
        self.bak(1, 0);
        self.d.clrscr();
        self.clear_keys();
        self.cur(3);
        self.heading(hx, head, rule);
        self.d.writeln();
        self.col(15, 7);
        for l in text {
            self.writeln(l);
        }
        self.flash(27, 25, "Press any key to continue.");
    }

    /// The second page of a menu item: the same heading, no border change.
    fn page_again(&mut self, hx: i32, head: &str, rule: &str, text: &[&str]) {
        self.bak(1, 0);
        self.d.clrscr();
        self.cur(3);
        self.clear_keys();
        self.heading(hx, head, rule);
        self.d.writeln();
        self.col(15, 7);
        for l in text {
            self.writeln(l);
        }
        self.flash(27, 25, "Press any key to continue.");
    }

    /// About the Author has no blank line under its heading.
    fn page_no_gap(&mut self, border: i32, hx: i32, head: &str, rule: &str, text: &[&str]) {
        self.bor(border);
        self.bak(1, 0);
        self.d.clrscr();
        self.clear_keys();
        self.cur(3);
        self.heading(hx, head, rule);
        self.col(15, 7);
        for l in text {
            self.writeln(l);
        }
        self.flash(27, 25, "Press any key to continue.");
    }

    fn heading(&mut self, hx: i32, head: &str, rule: &str) {
        self.gotoxy(hx, 2);
        self.col(14, 7);
        self.writeln(head);
        self.gotoxy(hx, 3);
        self.writeln(rule);
    }

    fn instructions(&mut self) {
        self.bak(1, 0);
        self.bor(4);
        self.d.clrscr();
        self.cur(3);
        self.clear_keys();
        self.heading(32, "THE INSTRUCTIONS", "────────────────");
        self.d.writeln();
        self.col(15, 7);
        for l in INSTRUCTIONS1 {
            self.writeln(l);
        }
        self.flash(27, 25, "Press any key to continue.");
        self.page_again(32, "THE INSTRUCTIONS", "────────────────", INSTRUCTIONS2);

        // the third page shows the objects in their colours
        self.bak(1, 0);
        self.d.clrscr();
        self.cur(3);
        self.clear_keys();
        self.heading(32, "THE INSTRUCTIONS", "────────────────");
        self.col(15, 7);
        self.writeln("   Here are some brief descriptions of the most common objects that you are");
        self.writeln(" likely to find in the kingdom of Kroz:");
        self.d.writeln();
        self.write("      ");
        self.col(14, 15);
        self.wc(PLAYER);
        self.col(15, 7);
        self.writeln(" - this is you, a dauntless archaeologist without peer");
        self.write("      ");
        self.col(12, 7);
        self.wc(142);
        self.col(15, 7);
        self.writeln(" - red creatures move slow and only knock off 1 gem when touched");
        self.write("      ");
        self.col(10, 7);
        self.wc(153);
        self.col(15, 7);
        self.writeln(" - green creatures move faster and knock off 2 gems when touched");
        self.write("      ");
        self.col(9, 7);
        self.wc(234);
        self.col(15, 7);
        self.writeln(" - blue creatures move fastest and knock off 3 gems when touched");
        self.write("      ");
        let r = self.random(13);
        self.col(r + 2, 7);
        self.wc(GEM);
        self.col(15, 7);
        self.writeln(" - collect all the gems you can to survive creature attacks");
        self.write("      ");
        self.wc(WHIP);
        self.writeln(" - whips are used to wipe out creatures and smash certain walls");
        self.write("      ");
        self.col(13, 7);
        self.wc(TELEPORT);
        self.col(15, 7);
        self.writeln(" - teleport spells will magically transport you to a random place");
        self.write("      ");
        self.col(14, 7);
        self.bak(4, 0);
        self.wc(CHEST);
        self.bak(1, 0);
        self.col(15, 7);
        self.writeln(" - chests contain a random number of gems and whips");
        self.write("      ");
        self.col(12, 15);
        self.wc(KEY);
        self.col(15, 7);
        self.write(" - collect keys to go through doors (");
        self.col(3, 0);
        self.bak(5, 7);
        self.wc(DOOR);
        self.col(15, 7);
        self.bak(1, 0);
        self.writeln(")");
        self.write("      ");
        self.wc(POWER);
        self.writeln(" - collect these power rings to make your whips more powerful");
        self.write("      ");
        self.col(9, 7);
        self.wc(TABLET);
        self.col(15, 7);
        self.writeln(" - these tablets will give you clues, advice and warnings");
        self.write("      ");
        self.wc(CHANCE);
        self.writeln(" - this might be anything, including a big pouch of gems!");
        self.write("      ");
        self.col(16, 16);
        self.bak(7, 7);
        self.wc(STAIRS);
        self.col(15, 7);
        self.bak(1, 0);
        self.writeln(" - stairs take you to the next level deeper in Kroz");
        self.d.writeln();
        self.writeln("   There are dozens and dozens of other objects to discover.  The best way");
        self.writeln(" to learn the usefulness of any new object is to touch it and read the brief");
        self.writeln(" message that appears at the bottom of the screen.");
        self.flash(27, 25, "Press any key to continue.");
        self.page_again(33, "MISCELLANEOUS", "─────────────", MISCELLANEOUS);
    }
}

/// Turbo Pascal's `Val` into an integer: 0 when the text is not a number.
fn val(s: &[u8]) -> i32 {
    if s.is_empty() || !s.iter().all(|c| c.is_ascii_digit()) {
        return 0;
    }
    std::str::from_utf8(s).ok().and_then(|t| t.parse().ok()).unwrap_or(0)
}

const LOGO: [&str; 13] = [
    "     ███     ███     ██████████         ███████████        █████████████  (R)",
    "     ███▒▒  ███▒▒▒   ███▒▒▒▒▒███▒      ███▒▒▒▒▒▒▒███▒        ▒▒▒▒▒▒████▒▒▒",
    "     ███▒▒ ███▒▒▒    ███▒▒   ███▒▒     ███▒▒     ███▒▒            ███▒▒▒▒",
    "     ███▒▒███▒▒▒     ███▒▒   ███▒▒    ███▒▒▒      ███▒           ███▒▒▒",
    "     ███▒███▒▒▒      ██████████▒▒▒    ███▒▒       ███▒▒         ███▒▒▒",
    "     ██████▒▒▒       ███▒▒███▒▒▒▒     ███▒▒       ███▒▒        ███▒▒▒",
    "     ███▒███▒        ███▒▒ ███▒        ███▒      ███▒▒▒       ███▒▒▒",
    "     ███▒▒███▒       ███▒▒  ███▒       ███▒▒     ███▒▒      ████▒▒▒",
    "     ███▒▒ ███▒      ███▒▒   ███▒       ███████████▒▒▒     █████████████",
    "     ███▒▒  ███▒       ▒▒▒     ▒▒▒        ▒▒▒▒▒▒▒▒▒▒▒        ▒▒▒▒▒▒▒▒▒▒▒▒▒",
    "     ███▒▒   ███▒",
    "     ███▒▒    ███████████████████████████████████████████████████████████",
    "       ▒▒▒      ▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒",
];

const INSTRUCTIONS1: &[&str] = &[
    "   Lost Adventures is a game of exploration and survival.  Your journey will",
    " take you through 75 very dangerous chambers, each riddled with diabolical",
    " traps and hideous creatures.   Hidden in the deepest chamber lies a hidden",
    " treasure of immense value. Use the cursor pad to move 8 directions.",
    "   The chambers contain dozens of treasures, spells, traps and other unknowns.",
    " Touching an object for the first time will reveal a little of its identity,",
    " but it will be left to you to decide how best to use it--or avoid it.",
    "   When a creature touches you it will vanish, taking with it a few of your",
    " gems that you have collected. If you have no gems then the creature will",
    " instead take your life!  Whips can be used to kill nearby creatures, but",
    " they're better used to smash through \"breakable walls\" and other terrain.",
    "   PCjr players can use",
    " the alternate cursor                 U I O      ( NW N NE )",
    " pad instead of the cursor             J K       (   W E   )",
    " keys to move your man, and           N M ,      ( SW S SE )",
    " the four normal cursor keys.",
    "   It's a good idea to save your game at every new level, therefore, if you die",
    " you can easily restore the game at that level and try again.",
    "   Registered users will receive a \"Hidden Tricks and Hints\" sheet.",
];

const INSTRUCTIONS2: &[&str] = &[
    "   Lost Adventures will present you with many challenges. You will venture deep",
    " underground and probably not make it out alive!",
    "",
    " Hints:  ■ Don't forget to use the Home, End, PgUp, and PgDn keys to move your",
    "           on-screen character diagonally (along with the marked cursor keys).",
    "         ■ Use your player to touch each new object to find out about it.  When",
    "           you first touch an object a message appears at the bottom of the",
    "           screen that describes it.",
    "         ■ Collect keys to unlock doors, which usually block the stairs.",
    "         ■ The faster monsters are the most dangerous to touch--they will knock",
    "           off three of your valuable gems.  The slowest creatures only take a",
    "           single gem from you, and the medium speed monsters take two.",
    "",
    "   Some levels have a Magical Gravity that will pull you downward!  On these",
    " \"gravity\" levels only YOU are affected, not creatures!  Also, some levels will",
    " be played as if viewed from the side. On these levels you can only move upward",
    " by using a rope, tunnel or teleportation.  \"Sideways\" levels are similar to",
    " levels with gravity except that you cannot move upward.  At the beginning of",
    " \"sideways\" level a message at the bottom of the screen will notify you.",
];

const MISCELLANEOUS: &[&str] = &[
    "  ■ Hidden in many locations throughout this game is a secret message that",
    "    you might find.  If you are one of the first 100 players to find this",
    "    message you can report it to Apogee Software (attention:  Scott Miller)",
    "    for a \"Master Kroz Adventurer\" certificate.  Only registered players can",
    "    qualify for this contest.  The message will be obvious if you find it!",
    "",
    "  ■ You can now save three different levels during a single game.  When you",
    "    select the \"save\" command you will also be asked to enter a letter, either",
    "    A, B or C.  If you just hit the space bar then A is the default selection.",
    "    These letters do not refer to disk drives!  They actually refer to the file",
    "    names used by the game.  The restore command lets use pick from A, B or C.",
    "",
    "  ■ Sideways levels can be recognized by the pause message that appears at",
    "    the bottom of the screen, which states that it's a \"sideways\" level.",
    "",
    "  ■ If you are tired of seeing the descriptions at the bottom of the screen",
    "    that appear whenever you touch a new object, you can disable most of the",
    "    messages by pressing the minus (-) key.  The plus key (+) resets messages.",
];

const MARKETING: &[&str] = &[
    "   Lost Adventures is a user-supported game.  This means that the creator of",
    " this program relies on the appreciation of honest players to pay the game's",
    " registration fee--$20.",
    "   Payment of this fee entitles you to all the free help and hints you might",
    " need to enjoy the game.  All letters from registered users are answered",
    " within two days.  (Try to get this kind of support from commercial games!)",
    "   Also, players can order the other Kroz sequels ONLY if this registration",
    " fee is paid.  ($7.50 each or $35 for all six other Kroz games.)",
    "   Everyone who orders (or registers) any of the other six Kroz games will also",
    " get a \"Hints, Tricks and Scoring Secrets\" guide, and \"The Domain of Kroz\" map.",
    "   A single Kroz game takes several months to create, up to 200 hours per game!",
    " I can't afford to devote this much time without receiving something in return.",
    " That is why I ask for this small fee, which is only necessary if you enjoy",
    " this game.  In other words, try before you buy.",
    "   Even if you buy this game from a public domain or shareware library, I don't",
    " receive any of that money.  You're simply paying for \"storage, distribution,",
    " disk, and handling.\"",
    "   Note:  The current Apogee Software address will ALWAYS BE VALID.  Foreign",
    " orders are always welcome, please send U.S. funds/money orders only.",
];

const STORY1: &[&str] = &[
    "   The original Kroz Trilogy (consisting of Caverns of Kroz, Dungeons of Kroz,",
    " and Kingdom of Kroz) was developed after I spent many hours playing another",
    " explore-the-levels type game titled Rogue.  I never could finish Rogue,",
    " though, because the game relied too much on luck and random occurrences.",
    "   The name \"Kroz\" is actually Zork (an Infocom text adventure) spelled in",
    " reverse.  Many players still inquire about this bit of trivia.  The game was",
    " first designed without predefined level layouts, meaning every level was a",
    " random placement of creatures and play field objects.  New objects, like",
    " spells, lava, doors, etc., were added quickly as the first Kroz game took",
    " shape, including the ability to have predefined level floor plans.",
    "   My main objective was to create a game that wasn't all fast paced action,",
    " but also included strategy and puzzle solving.  Kingdom of Kroz was entered",
    " in a national programming contest in 1988 and took top honors in the game",
    " category, and number two overall (beaten by a spreadsheet program.)",
    "   The latest Kroz games have been greatly re-designed and re-programmed, but",
    " the familiar appearance has been mostly maintained.  You will discover new",
    " dangers, creatures and objects in your adventures below.",
    "   Thanks to all the players of Kroz who contributed dozens of suggestions,",
    " ideas and improvements that were incorporated in later versions of Kroz.",
];

const STORY2: &[&str] = &[
    "   Kroz is a hobby that's gotten out of control!",
    "   Kroz is truly a phenomenon in the user-supported software market.  The",
    " overwhelming success of the original Kroz games was completely unexpected.",
    " Most (probably 99%) of all \"shareware\" games are not profitable for their",
    " creator.  This is a well-known fact among the community of shareware game",
    " authors, and one that I've verified by speaking to many other games de-",
    " signers.  Most people simply don't register games.",
    "   Through my research the Kroz games are the only user-supported games that",
    " generate a substantial amount of registrations and orders for it's creator,",
    " namely, Scott Miller (me).  I don't know what cord I've struck with players,",
    " but everyday I receive fascinating and appreciative letters from players",
    " telling me how much they enjoy the Kroz games.",
    "   Thanks to Kroz I now know what a mutual fund is, but on the downside my",
    " taxes require a book two inches thick to figure out.",
    "   Will Kroz ever end?  I thought that THE FINAL CRUSADE would be the closing",
    " chapter--but a flood of letters demanding more proved that I'm a pushover.",
    " I guess as long as the letters keep coming, I'll continue to make Kroz games.",
    " After all, Kroz is like my second home now, one that I like to visit often...",
    "                                                        -- Scott Miller",
];

const ORIGINAL: &[&str] = &[
    "   The Lost Adventures of Kroz is the latest addition to the Kroz family of",
    " games.  Before this game there are six more Kroz volumes, separated into two",
    " triligies:  The Kroz Trilogy and The Super Kroz Trilogy.",
    "   The original Kroz Trilogy was such a surprising success that I decided to",
    " created a second \"Super Kroz\" trilogy.  The first three original Kroz",
    " games are:   ■ Kingdom of Kroz  ■ Caverns of Kroz  ■ Dungeons of Kroz.",
    " All three are still available and are constantly being updated and improved.",
    "   The original Kroz Trilogy games can be purchased for $7.50 each, or all 3",
    " for $20 (these prices include postage, disks, and handling).",
    "   Only Kingdom of Kroz can be placed in a shareware library for distribution,",
    " and the other two can only be ordered from Apogee Software Productions.",
    "   The Super Kroz Trilogy volumes are revamped and greatly improved.  They are",
    " ■ Return to Kroz  ■ Temple of Kroz  ■ The Final Crusade of Kroz.  The last",
    " three volumes were supposed to be the end of Kroz, but the mail kept coming",
    " and again I was impelled to create another Kroz adventure.",
    "   All Kroz games work on all monitors, either graphics or monochrome systems.",
    " Plus, they only rely on keyboard control, and have slow-down routines that",
    " permit them to function correctly on any speed IBM PC compatible computer.",
];

const AUTHOR: &[&str] = &[
    "   Scott Miller, the creator of all the Kroz games, along with Supernova, Trek",
    " Trivia and Beyond the Titanic (all shareware games) began programming in high",
    " school in 1975.  Since then he's created over 100 games and has had dozens",
    " publishered by BIG BLUE DISK, I.B.Magazette and Keypunch Software.",
    "",
    "   For over three years he wrote two weekly computer columns for the Dallas",
    " Morning News, one of the nation's largest newspapers.  He also co-authored",
    " a video game strategy book titled, \"Shootout: Beating the Video Games.\"",
    " Scott has written articles for COMPUTE!'s PC and PCjr Magazine and is a",
    " software reviewer with COMPUTE! Publications.",
    "",
    "   Hobbies include softball, running, tennis, karate (1st degree black belt),",
    " drumming, rock music, science fiction, and creating new computer games.",
    " Favorite computer games are M.U.L.E., Jumpman, Planetfall, Enchanter, Zork,",
    " Spelunker, and Archon.  All are games of strategy, with action secondary.",
    "",
    "   Scott creates all Apogee Software programs on an AST Premium 80386 (20 Mhz)",
    " equipped with VGA graphics, a NEC MultiSync II and an HP LaserJet series II.",
    " The cost to market each Kroz game to the many shareware libraries and BBS's",
    " is over $2000 per game.  All of the appreciative letters make it worth it!",
];
