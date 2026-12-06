//! CRUSADE.MON: the keys in play (Player_Move, with Save and Restore) and
//! the creatures and moving walls.

use super::*;

impl Crusade {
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
            172 => self.move_(0, -1), // North
            180 => self.move_(0, 1),  // South
            177 => self.move_(1, 0),  // East
            175 => self.move_(-1, 0), // West
            171 => self.move_(-1, -1), // Northwest
            173 => self.move_(1, -1), // Northeast
            179 => self.move_(-1, 1), // Southwest
            181 => self.move_(1, 1),  // Southeast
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
        match self.d.files.read("CRUSADE.SAV").and_then(|b| SaveStuff::parse(&b)) {
            None => {
                self.restore_border();
                self.sound(300);
                self.delay(250);
                self.nosound();
                self.flash(14, 25, "A SAVE FILE does not exist on this disk.");
            }
            Some(s) => {
                log::info!("restored CRUSADE.SAV: level {}", s.level);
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
                self.keep_i_vars(); // SAVE/RESTORE VARIABLES
                self.update_info();
                self.delay(1000);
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
        if self.level == 20 || self.level == 25 {
            self.flash(8, 25, "You've finally reached the deepest chamber of Gemwhip!");
        } else {
            self.flash(17, 25, "Press any key to begin this level.");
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
        self.d.files.write("CRUSADE.SAV", s.to_text().as_bytes());
        log::info!("saved CRUSADE.SAV: level {}", self.level);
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
        self.gotoxy(self.px, self.py);
        self.bak(0, 0);
        if self.t[5] < 1 {
            self.col(14, 15);
            self.wc(PLAYER);
        } else {
            self.col(0, 0);
            self.write(" ");
        }
    }

    /// Move_Slow, Move_Medium and Move_Fast are the same procedure three
    /// times over, differing only in their timer, arrays, look, score, gem
    /// cost, tone and the odds of a player move after each creature:
    /// written once here with `kind` 1, 2 or 3.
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
            let (mut cx, mut cy) = self.creature(kind, l);
            'cont: {
                if cx == NULL {
                    break 'cont;
                }
                if self.pf(cx, cy) != kind {
                    self.store_creature(kind, l, NULL, cy);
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
                if self.py < cy {
                    cy -= 1;
                    self.y_dir = 1;
                } else if self.py > cy {
                    cy += 1;
                    self.y_dir = -1;
                }
                self.gotoxy(cx, cy);
                match self.pf(cx, cy) {
                    0 => {
                        self.col(color, 7);
                        self.draw_creature(kind);
                        self.sound(20);
                        self.nosound();
                        self.set_pf(cx, cy, kind);
                    }
                    1..=3 | 6 | 13 | 14 | 17 | 19..=25 | 28..=37 | 39 | 41 | 42 | 44..=47 | 52..=56
                    | 58..=63 | 65 | 66 | 67 => {
                        cx += self.x_dir;
                        cy += self.y_dir;
                        self.set_pf(cx, cy, kind);
                        self.gotoxy(cx, cy);
                        self.col(color, 7);
                        self.draw_creature(kind);
                    }
                    4 | 38 | 43 | 64 => {
                        self.set_pf(cx, cy, NULL);
                        cx = NULL;
                        self.write(" ");
                        self.score += kind as i64;
                        self.sound(800);
                        self.delay(18);
                        self.sound(400);
                        self.delay(20);
                        self.nosound();
                    }
                    40 => {
                        self.sound(200 + 200 * kind);
                        self.delay(25);
                        self.nosound();
                        cx = NULL;
                        self.store_creature(kind, l, cx, cy);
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
                        // stored before Dead, as the Pascal does: Dead's
                        // High_Score clears the arrays and nothing after
                        // may undo that
                        self.player_after_creature(chance);
                        continue 'creatures;
                    }
                    5 | 7..=12 | 15 | 16 | 18 | 26 | 27 | 48..=51 => {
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
            self.player_after_creature(chance);
        }
    }

    fn creature(&self, kind: i32, l: usize) -> (i32, i32) {
        match kind {
            1 => (self.sx[l], self.sy[l]),
            2 => (self.mx[l], self.my[l]),
            _ => (self.fx[l], self.fy[l]),
        }
    }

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
        let c = match kind {
            1 => self.slow,
            2 => self.medium,
            _ => self.fast,
        };
        self.wc(c);
    }

    fn player_after_creature(&mut self, chance: i32) {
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

    pub(crate) fn move_mblock(&mut self) {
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
                if self.py < self.by[l] {
                    self.by[l] -= 1;
                    self.y_dir = 1;
                } else if self.py > self.by[l] {
                    self.by[l] += 1;
                    self.y_dir = -1;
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
            // CONTINUE:
            if self.random(7) == 1 {
                self.player_move();
            }
        }
    }
}
