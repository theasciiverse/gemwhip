//! TEMPLE.MON: the monster movement routines. Move_Slow, Move_Medium and
//! Move_Fast are the same procedure three times over with different
//! arrays, timers, colours, sounds and costs, so they share one body here.

use super::*;

impl Temple {
    pub(crate) fn move_slow(&mut self) {
        self.move_creatures(1);
    }

    pub(crate) fn move_medium(&mut self) {
        self.move_creatures(2);
    }

    pub(crate) fn move_fast(&mut self) {
        self.move_creatures(3);
    }

    fn creature_at(&self, kind: i32, l: usize) -> (i32, i32) {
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

    fn creature_char(&self, kind: i32) -> u8 {
        match kind {
            1 => self.slow,
            2 => self.medium,
            _ => self.fast,
        }
    }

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
        // Slow: red, 400 Hz, one gem; Medium: green, 600, two; Fast: blue, 800, three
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
        for l in 1..=num as usize {
            'cont: {
                let (mut cx, mut cy) = self.creature_at(kind, l);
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
                let glyph = self.creature_char(kind);
                match self.pf(cx, cy) {
                    0 => {
                        self.col(color, 7);
                        self.wc(glyph);
                        self.sound(20);
                        self.nosound();
                        self.set_pf(cx, cy, kind);
                    }
                    1..=3 | 6 | 13 | 14 | 17 | 19..=25 | 28..=37 | 39 | 41 | 42 | 44..=47 | 52..=56
                    | 58..=63 => {
                        cx += self.x_dir;
                        cy += self.y_dir;
                        self.set_pf(cx, cy, kind);
                        self.gotoxy(cx, cy);
                        self.col(color, 7);
                        self.wc(glyph);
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
                    }
                    5 | 7..=12 | 15 | 16 | 18 | 26 | 27 | 48..=51 => {
                        self.col(color, 7);
                        self.wc(glyph);
                        self.set_pf(cx, cy, kind);
                        self.grab_sound();
                    }
                    _ => {
                        cx += self.x_dir;
                        cy += self.y_dir;
                        self.set_pf(cx, cy, kind);
                        self.gotoxy(cx, cy);
                        self.col(color, 7);
                        self.wc(glyph);
                    }
                }
                self.store_creature(kind, l, cx, cy);
            }
            // CONTINUE:
            if self.random(chance) == 1 {
                self.player_move();
            }
        }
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
