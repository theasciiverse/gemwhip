//! RETURN.PAS's Move (the player's step and everything it can touch) and
//! RETURN.MON (the creatures and the moving walls).

use super::*;

impl Return {
    /// Move's nested Go: the player steps onto the cell.
    fn go(&mut self, xway: i32, yway: i32) {
        self.set_pf(self.px, self.py, self.replacement);
        self.gotoxy(self.px, self.py);
        self.write(" ");
        self.px += xway;
        self.py += yway;
        if matches!(self.pf(self.px, self.py), 55..=57) {
            self.replacement = self.pf(self.px, self.py);
        } else {
            self.replacement = NULL;
        }
        self.set_pf(self.px, self.py, 40);
        if self.t[5] < 1 {
            self.gotoxy(self.px, self.py);
            self.col(14, 15);
            self.bak(0, 0);
            self.wc(PLAYER);
        } else {
            self.gotoxy(self.px, self.py);
            self.write(" ");
        }
        self.foot_step();
        self.skip_one_key();
    }

    /// `if keypressed then begin read(kbd,ch); if ch=#27 then read(kbd,ch); end`
    fn skip_one_key(&mut self) {
        if self.keypressed() {
            self.ch = self.read_kbd();
            if self.ch == 27 {
                self.ch = self.read_kbd();
            }
        }
    }

    /// `for x:=XBot to XTop do for y:=YBot to YTop do if PF[x,y]=v then PF[x,y]:=Null`
    fn clear_all(&mut self, v: i32) {
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == v {
                    self.set_pf(x, y, NULL);
                }
            }
        }
    }

    pub(crate) fn move_(&mut self, xway: i32, yway: i32) {
        let (px, py) = (self.px, self.py);
        if px + xway < XBOT || px + xway > XTOP || py + yway < YBOT || py + yway > YTOP {
            self.static_();
            self.add_score(20);
            self.clear_keys();
            self.one_time(0, 16, 25, "An electrified Wall blocks your way.");
            return;
        }
        let target = self.pf(px + xway, py + yway);
        match target {
            // Null
            0 => self.go(xway, yway),
            // Monsters
            1..=3 => {
                self.gems -= target;
                if self.gems < 0 {
                    self.dead(true);
                }
                self.add_score(target);
                self.sound(200 + 200 * target);
                self.delay(25);
                self.nosound();
                self.go(xway, yway);
                self.skip_one_key();
            }
            // Block
            4 | 43 | 64 => {
                self.block_sound();
                self.add_score(4);
                self.clear_keys();
                self.one_time(4, 18, 25, "A Crumbled Wall blocks your way.");
            }
            // Whip
            5 => {
                self.go(xway, yway);
                self.grab_sound();
                self.whips += 1;
                self.add_score(5);
                self.one_time(5, 26, 25, "You found a Whip.");
            }
            6 => self.stairs(xway, yway),
            // Chest
            7 => {
                self.go(xway, yway);
                for xb in 3..=42 {
                    for yb in 3..=42 {
                        self.sound(xb * yb);
                        self.delay(1);
                    }
                }
                self.nosound();
                let x = self.random(3) + 2; // Whips
                let i = self.random(self.difficulty) + 2; // Gems
                self.whips += x;
                self.gems += i;
                self.add_score(7);
                self.bak(0, 0);
                self.clear_keys();
                loop {
                    let r = self.random(2);
                    self.col(r + 14, 15);
                    self.gotoxy(10, 25);
                    self.write(&format!("You found {i} gems and {x} whips inside the chest!"));
                    if self.keypressed() {
                        break;
                    }
                }
                self.restore_border();
            }
            // SlowTime
            8 => {
                self.go(xway, yway);
                self.add_score(5);
                for x in (1..=7).rev() {
                    self.sound(x * 50 + 300);
                    self.delay(x * 10 + 40);
                }
                self.nosound();
                self.t[4] = if self.fast_pc { 100 } else { 70 };
                self.t[6] = 0;
                self.one_time(8, 16, 25, "You activated a Slow Creature spell.");
            }
            // Gem
            9 => {
                self.go(xway, yway);
                self.grab_sound();
                self.gems += 1;
                self.add_score(9);
                self.one_time(9, 15, 25, "Gems give you both points and strength.");
            }
            // Invisible
            10 => {
                self.go(xway, yway);
                self.add_score(10);
                for _ in 1..=4 {
                    self.sound(600);
                    self.delay(50);
                    self.nosound();
                    self.delay(50);
                }
                self.nosound();
                self.gotoxy(self.px, self.py);
                self.write(" ");
                self.t[5] = if self.fast_pc { 120 } else { 35 };
                self.one_time(10, 16, 25, "Oh no, a temporary Blindness Potion!");
            }
            // Teleport
            11 => {
                self.go(xway, yway);
                self.grab_sound();
                self.teleports += 1;
                self.add_score(11);
                self.one_time(11, 20, 25, "You found a Teleport scroll.");
            }
            // Key
            12 => {
                self.go(xway, yway);
                self.keys += 1;
                self.grab_sound();
                self.update_info();
                self.one_time(12, 22, 25, "Use Keys to unlock doors.");
            }
            // Door
            13 => {
                if self.keys < 1 {
                    for _ in 1..=15 {
                        let r = self.random(99);
                        self.sound(r + 30);
                        self.delay(15);
                        self.nosound();
                        self.delay(15);
                    }
                    self.clear_keys();
                    self.one_time(13, 18, 25, "To pass the Door you need a Key.");
                } else {
                    self.keys -= 1;
                    self.add_score(11);
                    for x in 10..=90 {
                        self.sound(x);
                        self.delay(15);
                    }
                    self.clear_keys();
                    self.go(xway, yway);
                    if self.level == 30 && self.px == 53 && self.py == 13 {
                        self.flash(17, 25, "You have found the magical Staff!");
                    }
                }
            }
            // Wall/River
            14 | 17 => {
                if target == 14 {
                    self.block_sound();
                } else {
                    let n = self.fs(2000, 500);
                    for x in 1..=n {
                        let r = self.random(x * 2 + 200);
                        self.sound(r + x);
                    }
                    self.nosound();
                }
                self.add_score(14);
                self.clear_keys();
                if !self.found(target) {
                    self.add_found(target);
                    match target {
                        14 => self.flash(20, 25, "A Solid Wall blocks your way."),
                        _ => self.flash(18, 25, "You cannot travel through Water."),
                    }
                }
            }
            // SpeedTime
            15 => {
                self.go(xway, yway);
                self.add_score(15);
                for x in 1..=7 {
                    self.sound(x * 50 + 300);
                    self.delay(x * 10 + 40);
                }
                self.nosound();
                self.t[6] = if self.fast_pc { 80 } else { 50 };
                self.t[4] = 0;
                self.one_time(15, 16, 25, "You activated a Speed Creature spell.");
            }
            16 => self.trap(xway, yway),
            // Power
            18 => {
                self.go(xway, yway);
                self.whip_power += 1;
                self.add_score(15);
                for x in 3..=35 {
                    for y in 45..=52 {
                        self.sound(x * y);
                        self.delay(7);
                        self.nosound();
                        self.delay(15);
                        let (a, b) = (self.random(8), self.random(8));
                        self.col(a, b);
                        self.gotoxy(self.px, self.py);
                        self.wc(PLAYER);
                    }
                }
                self.bak(0, 0);
                self.col(14, 15);
                self.gotoxy(self.px, self.py);
                self.wc(PLAYER);
                self.bak(0, 0);
                self.flash(22, 25, "An increase Whip Power Ring!");
            }
            // Forest/Tree
            19 | 20 => {
                self.block_sound();
                self.add_score(4);
                self.clear_keys();
                if !self.found(target) {
                    self.add_found(target);
                    match target {
                        19 => self.flash(14, 25, "You cannot travel through forest terrain."),
                        _ => self.flash(24, 25, "A tree blocks your way."),
                    }
                }
            }
            21 => self.bomb(xway, yway),
            // Lava
            22 => {
                self.go(xway, yway);
                self.gems -= 10;
                let mut x = self.fs(2000, 1400);
                while x >= 20 {
                    for y in (2..=9).rev() {
                        let r = self.random(y * x + 100);
                        self.sound(r + y * x);
                    }
                    x -= 1;
                }
                self.nosound();
                if self.gems < 0 {
                    self.gems = 0;
                    self.add_score(22);
                    self.dead(true);
                } else {
                    self.add_score(22);
                }
                self.clear_keys();
                self.one_time(22, 8, 25, "Oooooooooooooooooooh!  Lava hurts!  (Lose 10 Gems.)");
            }
            23 => self.pit(xway, yway),
            24 => self.crown(xway, yway),
            25 => self.tunnel(xway, yway),
            // Freeze
            26 => {
                self.go(xway, yway);
                self.add_score(11);
                self.grab_sound();
                let n = self.fs(8000, 5000);
                for x in 1..=n {
                    let r = self.random(1000);
                    self.sound(r + x + 200);
                }
                self.nosound();
                self.t[7] = if self.fast_pc { 60 } else { 55 };
                self.one_time(26, 13, 25, "You have activated a Freeze Creature spell!");
            }
            // Nugget
            27 => {
                self.go(xway, yway);
                self.add_score(27);
                self.grab_sound();
                self.one_time(27, 15, 25, "You found a Gold Nugget...500 points!");
            }
            28 => self.quake(xway, yway),
            // IBlock
            29 => {
                self.gotoxy(px + xway, py + yway);
                self.col(6, 7);
                self.wc(BLOCK);
                self.set_pf(px + xway, py + yway, 4);
                self.block_sound();
                self.clear_keys();
                self.one_time(29, 13, 25, "An Invisible Crumbled Wall blocks your way.");
            }
            // IWall
            30 => {
                self.gotoxy(px + xway, py + yway);
                self.col(6, 7);
                self.wc(WALL);
                self.set_pf(px + xway, py + yway, 14);
                self.block_sound();
                self.clear_keys();
                self.one_time(30, 17, 25, "An Invisible Wall blocks your way.");
            }
            // IDoor
            31 => {
                self.gotoxy(px + xway, py + yway);
                self.col(3, 0);
                self.bak(5, 7);
                self.wc(DOOR);
                self.bak(0, 0);
                self.set_pf(px + xway, py + yway, 13);
                self.block_sound();
                self.clear_keys();
                self.one_time(31, 17, 25, "An Invisible Door blocks your way.");
            }
            // Stop
            32 => self.go(xway, yway),
            // Trap2, Trap3, Trap4
            33 | 37 | 39 => {
                self.go(xway, yway);
                self.clear_all(target);
            }
            34 => self.zap(xway, yway),
            35 => self.create(xway, yway),
            // Generator
            36 => {
                self.block_sound();
                self.one_time(36, 14, 25, "You have discovered a Creature Generator!");
            }
            // MBlock
            38 => {
                self.block_sound();
                self.add_score(4);
                self.clear_keys();
                self.one_time(38, 19, 25, "A Moving Wall blocks your way.");
            }
            41 => self.show_gems(xway, yway),
            42 => self.tablet(xway, yway),
            // BlockSpell
            44 => {
                self.go(xway, yway);
                for x in XBOT..=XTOP {
                    for y in YBOT..=YTOP {
                        if self.pf(x, y) == 43 {
                            self.sound(200);
                            self.set_pf(x, y, NULL);
                            for _ in 1..=20 {
                                self.gotoxy(x, y);
                                let r = self.random(16);
                                self.col(r, 15);
                                self.wc(BLOCK);
                                self.delay(3);
                            }
                            self.gotoxy(x, y);
                            self.col(0, 0);
                            self.write(" ");
                            self.nosound();
                        }
                    }
                }
                self.clear_keys();
                self.flash(19, 25, "You've triggered a secret area.");
            }
            // Chance
            45 => {
                self.go(xway, yway);
                self.grab_sound();
                self.score += 100;
                self.gems += 25;
                self.update_info();
                self.clear_keys();
                self.flash(15, 25, "You found a Pouch containing 25 Gems!");
            }
            // Statue
            46 => {
                self.block_sound();
                self.clear_keys();
                self.flash(9, 25, "Statues are very dangerous...they drain your Gems!");
            }
            47 => self.wall_vanish(xway, yway),
            // K R O Z
            48..=51 => {
                self.go(xway, yway);
                self.grab_sound();
                match target {
                    48 => {
                        if self.bonus == 0 {
                            self.bonus = 1;
                        }
                    }
                    49 => {
                        if self.bonus == 1 {
                            self.bonus = 2;
                        }
                    }
                    50 => {
                        if self.bonus == 2 {
                            self.bonus = 3;
                        }
                    }
                    _ => {
                        if self.bonus == 3 {
                            self.clear_keys();
                            for x in 10..=45 {
                                for y in 1..=13 {
                                    self.sound(x * x * y);
                                    self.delay(y + 1);
                                }
                            }
                            self.nosound();
                            self.score += 1000;
                            self.update_info();
                            self.flash(17, 25, "Super Kroz Bonus -- 10,000 points!");
                        }
                    }
                }
            }
            // OWalls
            52..=54 => {
                self.block_sound();
                self.add_score(14);
                self.clear_keys();
                self.one_time(14, 20, 25, "A Solid Wall blocks your way.");
            }
            // CWalls
            55..=57 => self.go(xway, yway),
            // OSpells
            58..=60 => self.open_spell(xway, yway, target),
            // CSpells
            61..=63 => self.close_spell(xway, yway, target),
            _ => self.block_sound(),
        }
    }

    /// Move's Stairs.
    fn stairs(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        self.clear_keys();
        if self.level == 20 {
            self.foot_step();
            self.delay(300);
            self.foot_step();
            self.delay(300);
            self.foot_step();
            let n = self.fs(2650, 250);
            for x in 1..=n {
                let r = self.random(3000);
                self.sound(r + x);
                self.gotoxy(self.px, self.py);
                let r = self.random(8);
                self.bak(r, 0);
                self.col(14, 15);
                self.wc(PLAYER);
                let (a, b) = (self.random(16), self.random(16));
                self.col(a, b);
                self.bak(0, 0);
                self.print(15, 25, "Oh no, something strange is happening!");
            }
            // ord(FastPC)*9000+ord(FastPC)*2200: nothing on a slow PC
            let n = self.fast_pc as i32 * 9000 + self.fast_pc as i32 * 2200;
            self.noise_down(n);
            self.col(14, 15);
            self.bak(0, 0);
            let n = self.fs(3500, 650);
            for x in 1..=n {
                self.sound(x * 3);
                self.gotoxy(self.px, self.py);
                let r = self.random(4);
                self.wc(220 + r as u8);
            }
            self.nosound();
            self.gotoxy(self.px, self.py);
            self.col(16, 16);
            self.bak(2, 7);
            self.wc(STAIRS);
            self.restore_border();
            self.flash(14, 25, "You are magically transported from Kroz!");
            self.clear_keys();
            self.col(15, 15);
            self.bak(0, 0);
            self.print(15, 25, "Your Gems are worth 100 points each...");
            for i in 1..=self.gems {
                self.sound(i * 8 + 100);
                self.score += 10;
                self.update_info();
                self.delay(20);
            }
            self.nosound();
            self.ch = self.read_kbd();
            self.restore_border();
            self.clear_keys();
            self.col(15, 15);
            self.bak(0, 0);
            self.print(15, 25, "Your Whips are worth 100 points each...");
            for i in 1..=self.whips {
                self.sound(i * 10 + 200);
                self.score += 10;
                self.update_info();
                self.delay(20);
            }
            self.nosound();
            self.ch = self.read_kbd();
            self.restore_border();
            self.clear_keys();
            self.col(15, 15);
            self.bak(0, 0);
            self.print(9, 25, "Your Teleport Scrolls are worth 200 points each...");
            for i in 1..=self.teleports {
                self.sound(i * 12 + 300);
                self.score += 20;
                self.update_info();
                self.delay(30);
            }
            self.nosound();
            self.ch = self.read_kbd();
            self.restore_border();
            self.clear_keys();
            self.col(15, 15);
            self.bak(0, 0);
            self.print(14, 25, "Your Keys are worth 10,000 points each...");
            for i in 1..=self.keys {
                self.sound(i * 30 + 100);
                self.score += 1000;
                self.update_info();
                self.delay(50);
            }
            self.nosound();
            self.ch = self.read_kbd();
            self.restore_border();
            self.clear_keys();
            self.won();
        }
        if self.mix_up {
            self.level = self.random(17) + 2;
        } else {
            self.level += 1;
        }
        if self.level == 12 {
            // remind player of registration fee
            self.bak(1, 0);
            self.d.window(2, 2, 65, 24);
            self.d.clrscr();
            self.cur(3);
            self.col(14, 9);
            self.gotoxy(26, 2);
            self.write("RETURN TO KROZ");
            self.col(11, 7);
            self.gotoxy(1, 4);
            for l in REMINDER {
                self.writeln(l);
            }
            self.col(15, 15);
            self.d.writeln();
            self.write("  Please hit any key to continue your journey, Adventurer.");
            loop {
                self.random(32767);
                if self.keypressed() {
                    break;
                }
            }
            self.d.window(1, 1, 80, 25);
            self.cur(3);
        }
        self.add_score(6);
        if !self.found(6) {
            self.add_found(6);
            self.flash(14, 25, "Stairs take you to the next lower level.");
            self.clear_keys();
        }
        self.foot_step();
        self.t[1] = 5;
        self.t[2] = 6;
        self.t[3] = 7;
        self.t[8] = 7;
        self.t[4] = 0; // restore SlowTime
        self.t[5] = 0; // restore visibility
        self.t[6] = 0; // restore SpeedTime
        for n in [8, 13, 15, 17, 19, 20, 21, 22, 26, 28, 36] {
            self.found[n] = false;
        }
        self.gen_num = 0;
        self.lava_flow = false;
        self.bonus = 0;
        self.next_level();
        self.foot_step();
        self.bak(self.gem_color, 7);
        for x in 1..=30 {
            self.d.window(32 - x, 12 - (x / 3), 35 + x, 14 + (x / 3));
            self.d.clrscr();
        }
        self.bak(0, 0);
        for x in 1..=30 {
            self.d.window(32 - x, 12 - (x / 3), 35 + x, 14 + (x / 3));
            self.d.clrscr();
            self.sound(x * 45);
        }
        self.nosound();
        self.d.window(1, 1, 80, 25);
        self.cur(3);
        self.d.window(2, 2, 65, 24);
        self.d.clrscr();
        self.d.window(1, 1, 80, 25);
        self.cur(3);
        self.border();
        self.foot_step();
        self.display_playfield();
        self.foot_step();
        for x in 1..=600 {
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
        self.keep_i_vars();
        if self.level == 20 {
            self.flash(10, 25, "You've finally reached the deepest level of Kroz!");
        } else {
            self.flash(16, 25, "Press any key to begin this level.");
        }
    }

    /// Move's Trap.
    fn trap(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        self.add_score(16);
        for _ in 1..=500 {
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
        for yb in (1..=60).rev() {
            for x in (20..=550).rev() {
                self.sound(yb * x);
            }
        }
        self.nosound();
        self.set_pf(self.px, self.py, NULL);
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
        let n = self.fs(3000, 500);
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
            self.bak(0, 0);
        } else {
            self.gotoxy(self.px, self.py);
            self.bak(0, 0);
            self.write(" ");
        }
        self.clear_keys();
        self.one_time(16, 19, 25, "You activated a Teleport trap!");
    }

    /// Move's Bomb.
    fn bomb(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        self.xr = 0;
        self.xl = 0;
        self.yr = 0;
        self.yl = 0;
        for i in 70..=600 {
            self.sound(i * 2);
            self.delay(3);
        }
        self.bor(14);
        let n = self.fs(8230, 5000);
        self.noise_down(n);
        for width in 1..=4 {
            self.sound(30);
            self.bomb_reach(width);
            for x in self.px - self.xl..=self.px + self.xr {
                for y in self.py - self.yl..=self.py + self.yr {
                    if matches!(self.pf(x, y),
                        0..=4 | 13 | 16 | 19 | 28..=32 | 35 | 36..=39 | 42 | 43 | 45 | 48..=51 | 64)
                    {
                        self.gotoxy(x, y);
                        self.col(12, 15);
                        self.wc(219);
                    }
                }
            }
        }
        self.delay(100);
        for width in 1..=4 {
            self.bomb_reach(width);
            for x in self.px - self.xl..=self.px + self.xr {
                for y in self.py - self.yl..=self.py + self.yr {
                    let v = self.pf(x, y);
                    if matches!(v, 0..=4 | 13 | 16 | 19 | 28..=32 | 35 | 36..=39 | 43) {
                        self.gotoxy(x, y);
                        self.col(0, 0);
                        self.write(" ");
                        if (1..=3).contains(&v) {
                            self.score += v as i64;
                        }
                        self.set_pf(x, y, NULL);
                    }
                }
            }
        }
        self.nosound();
        self.bor(4);
        self.update_info();
        self.clear_keys();
        self.one_time(21, 20, 25, "You activated a Magic Bomb!");
    }

    fn bomb_reach(&mut self, width: i32) {
        if self.px - width > 1 {
            self.xl = width;
        }
        if self.px + width < 66 {
            self.xr = width;
        }
        if self.py - width > 1 {
            self.yl = width;
        }
        if self.py + width < 25 {
            self.yr = width;
        }
    }

    /// Move's Pit.
    fn pit(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        self.clear_keys();
        self.flash(22, 25, "Oh no, a Bottomless Pit!");
        self.bak(6, 7);
        self.d.window(2, 2, 65, 24);
        self.d.clrscr();
        self.bak(0, 0);
        self.d.window(32, 2, 36, 24);
        self.d.clrscr();
        self.d.window(1, 1, 80, 25);
        self.cur(3);
        let mut x = 3000;
        self.col(14, 15);
        for i in 1..=16 {
            for y in 2..=24 {
                x -= 8;
                self.sound(x);
                self.gotoxy(34, y);
                self.wc(PLAYER);
                self.delay(52 - (3 * i));
                self.gotoxy(34, y);
                self.write(" ");
            }
        }
        self.nosound();
        self.gotoxy(34, 24);
        self.write("_");
        self.noise_down(8000);
        self.nosound();
        self.clear_keys();
        self.flash(29, 1, "* SPLAT! *");
        self.dead(false);
    }

    /// Move's Crown.
    fn crown(&mut self, xway: i32, yway: i32) {
        for x in 1..=24 {
            for y in (1..=5).rev() {
                self.sound(x * 45 + y * 10);
                self.delay(y * 3);
                self.nosound();
                self.delay(40);
                self.gotoxy(18, 8);
                let (a, b) = (self.random(16), self.random(16));
                self.col(a, b);
                self.wc(CROWN);
            }
        }
        self.gotoxy(18, 8);
        self.col(16, 16);
        self.bak(4, 7);
        self.wc(STAIRS);
        self.bak(0, 0);
        self.set_pf(self.px + xway, self.py + yway, 6);
        self.score += 2500;
        self.update_info();
        self.clear_keys();
        self.flash(13, 25, "The Crown is finally yours--25,000 points!");
    }

    /// Move's Tunnel.
    fn tunnel(&mut self, xway: i32, yway: i32) {
        self.px_old = self.px;
        self.py_old = self.py;
        self.go(xway, yway);
        self.delay(350);
        self.foot_step();
        self.delay(500);
        self.foot_step();
        self.set_pf(self.px, self.py, 25);
        self.gotoxy(self.px, self.py);
        self.col(15, 7);
        self.wc(TUNNEL);
        let (mut x, mut y);
        loop {
            let r = self.random(3000);
            self.sound(r + 100);
            x = self.random(XSIZE) + XBOT;
            y = self.random(YSIZE) + YBOT;
            if self.pf(x, y) == 25 && (self.px_old + xway != x || self.py_old + yway != y) {
                break;
            }
        }
        self.done = false;
        for _ in 1..=100 {
            let r = self.random(3000);
            self.sound(r + 100);
            let a = self.random(3) - 1;
            let b = self.random(3) - 1;
            if matches!(self.pf(x + a, y + b), 0 | 32 | 55..=57)
                && !self.done
                && !(x + a < XBOT || x + a > XTOP || y + b < YBOT || y + b > YTOP)
            {
                self.done = true;
                x += a;
                y += b;
            }
        }
        self.nosound();
        if !self.done {
            x = self.px_old;
            y = self.py_old;
        }
        self.px = x;
        self.py = y;
        if matches!(self.pf(self.px, self.py), 55..=57) {
            self.replacement = self.pf(self.px, self.py);
        } else {
            self.replacement = NULL;
        }
        self.set_pf(self.px, self.py, 40);
        let n = self.fs(2100, 400);
        for _ in 1..=n {
            let r = self.random(1000);
            self.sound(r);
            self.gotoxy(self.px, self.py);
            let (a, b) = (self.random(16), self.random(16));
            self.col(a, b);
            let a = self.random(8);
            self.bak(a, 0);
            self.wc(PLAYER);
        }
        self.nosound();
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
        self.clear_keys();
        self.one_time(25, 16, 25, "You passed through a secret Tunnel!");
    }

    /// Move's Quake.
    fn quake(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        let n = self.fs(5500, 2500);
        for i in 1..=n {
            let r = self.random(i);
            self.sound(r);
        }
        self.nosound();
        for _ in 1..=50 {
            self.done = false;
            loop {
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                if matches!(self.pf(x, y), 0..=3 | 5 | 7..=11 | 15..=16 | 26 | 32) {
                    self.done = true;
                    self.set_pf(x, y, 4);
                    self.gotoxy(x, y);
                    self.col(6, 7);
                    self.wc(BLOCK);
                }
                if self.random(100) == 0 || self.done {
                    break;
                }
            }
            let n = self.fs(700, 400);
            for _ in 1..=n {
                let r = self.random(200);
                self.sound(r);
            }
            self.nosound();
        }
        self.noise_down(2500);
        self.nosound();
        if !self.found(28) {
            self.add_found(28);
            self.clear_keys();
            self.flash(15, 25, "Oh no, you set off an Earthquake trap!");
        }
    }

    /// Move's Zap.
    fn zap(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        self.grab_sound();
        let mut killed = 0;
        let mut try_counter = 0;
        loop {
            try_counter += 1;
            let kind = self.random(3) + 1;
            let num = match kind {
                1 => self.s_num,
                2 => self.m_num,
                _ => self.f_num,
            };
            if num > 1 {
                let i = (self.random(num) + 1) as usize;
                let (cx, cy) = match kind {
                    1 => (self.sx[i], self.sy[i]),
                    2 => (self.mx[i], self.my[i]),
                    _ => (self.fx[i], self.fy[i]),
                };
                if cx != NULL {
                    killed += 1;
                    let glyph = match kind {
                        1 => self.slow,
                        2 => self.medium,
                        _ => self.fast,
                    };
                    let mut x = self.fs(230, 80);
                    while x >= 3 {
                        self.sound(x * 5);
                        self.gotoxy(cx, cy);
                        let r = self.random(16);
                        self.col(r, 15);
                        self.wc(glyph);
                        x -= 1;
                    }
                    self.nosound();
                    self.col(0, 0);
                    self.gotoxy(cx, cy);
                    self.write(" ");
                    self.set_pf(cx, cy, NULL);
                    match kind {
                        1 => self.sx[i] = NULL,
                        2 => self.mx[i] = NULL,
                        _ => self.fx[i] = NULL,
                    }
                }
            }
            if killed == 40 || try_counter == 500 {
                break;
            }
        }
        self.clear_keys();
        self.score += (killed / 3) as i64 + 2;
        self.update_info();
        if !self.found(34) {
            self.clear_keys();
            self.flash(25, 25, "A Creature Zap Spell!");
            self.add_found(34);
        }
    }

    /// Move's Create.
    fn create(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        if self.s_num < 945 {
            for _ in 1..=45 {
                self.done = false;
                loop {
                    let x = self.random(XSIZE) + XBOT;
                    let y = self.random(YSIZE) + YBOT;
                    if self.pf(x, y) == NULL {
                        self.done = true;
                        self.set_pf(x, y, 1);
                        self.gotoxy(x, y);
                        self.col(12, 7);
                        self.wc(self.slow);
                        self.s_num += 1;
                        let n = self.s_num as usize;
                        self.sx[n] = x;
                        self.sy[n] = y;
                        for x in 5..=100 {
                            self.sound(x * 8);
                            self.delay(1);
                        }
                        self.nosound();
                    }
                    if self.random(120) == 0 || self.done {
                        break;
                    }
                }
            }
        }
        self.add_score(35);
        self.clear_keys();
        if !self.found(35) {
            self.flash(21, 25, "A Creature Creation Trap!");
            self.add_found(35);
        }
    }

    /// Move's ShowGems.
    fn show_gems(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        self.grab_sound();
        let n = self.fs(120, 70);
        for i in 1..=n {
            for x in (1..=7).rev() {
                self.sound(i * x);
            }
        }
        self.nosound();
        for _ in 1..=(self.difficulty * 2) + 5 {
            self.done = false;
            loop {
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                if self.pf(x, y) == NULL {
                    let r = self.random(1200);
                    self.sound(r + 110);
                    self.done = true;
                    self.set_pf(x, y, 9);
                    self.gotoxy(x, y);
                    self.col(self.gem_color, 7);
                    self.wc(GEM);
                    self.delay(7);
                    self.nosound();
                    self.delay(99);
                }
                if self.random(100) == 0 || self.done {
                    break;
                }
            }
        }
        self.clear_keys();
        self.flash(8, 25, "Yah Hoo! You discovered a hidden Reveal Gems Scroll!");
    }

    /// Move's Tablet.
    fn tablet(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        self.grab_sound();
        self.score += self.level as i64 + 100;
        self.update_info();
        if !self.found(42) {
            self.add_found(42);
            self.flash(4, 25, "You found an ancient Tablet with writing on it...huge points!");
        }
        self.clear_keys();
        match self.level {
            1 => self.flash(6, 25, "Remember to experiment with every new object on a level."),
            3 => self.flash(5, 25, "Only use your valuable Teleports for last chance escapes!"),
            5 => self.flash(6, 25, "You're right in the middle of a Lava Flow!  Run for it!"),
            7 => self.flash(10, 25, "You'll need the two keys from the previous level!"),
            9 => self.flash(5, 25, "The two chests can be yours if you find the hidden spell!"),
            11 => self.flash(17, 25, "You learn from successful failures."),
            13 => self.flash(4, 25, "A Creature Generator exists within this chamber--destroy it!"),
            15 => self.flash(9, 25, "By throwing dirt at someone you only lose ground."),
            17 => self.flash(6, 25, "The Bubble Creatures knock off three Gems when touched!"),
            19 => self.flash(3, 25, "Be vigilant Adventurer, the Crown is near, but well protected."),
            20 => self.flash(8, 25, "You've survived so far, Adventurer.  Can you succeed?"),
            _ => {}
        }
    }

    /// Move's WallVanish.
    fn wall_vanish(&mut self, xway: i32, yway: i32) {
        self.go(xway, yway);
        for _ in 1..=75 {
            self.done = false;
            loop {
                let x = self.random(XSIZE) + XBOT;
                let y = self.random(YSIZE) + YBOT;
                let v = self.pf(x, y);
                if v == 4 || v == 14 {
                    let r = self.random(2500);
                    self.sound(r + 999);
                    self.done = true;
                    self.gotoxy(x, y);
                    self.col(0, 0);
                    self.write(" ");
                    self.set_pf(x, y, if v == 4 { 29 } else { 30 });
                    self.delay(5);
                    self.nosound();
                }
                if self.random(200) == 0 || self.done {
                    break;
                }
            }
        }
        self.clear_keys();
        self.flash(5, 25, "Yikes!  A trap has made many of the wall sections invisible!");
    }

    /// Move's OSpells: the matching OWalls vanish.
    fn open_spell(&mut self, xway: i32, yway: i32, original: i32) {
        let spot = original - 6; // 58:52, 59:53, 60:54
        self.go(xway, yway);
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == spot {
                    self.set_pf(x, y, NULL);
                    for _ in 1..=30 {
                        self.gotoxy(x, y);
                        let r = self.random(15);
                        self.col(r, 15);
                        let r = self.random(4);
                        self.wc(220 + r as u8);
                    }
                    for a in (1..=60).rev() {
                        self.sound(a * 40);
                        self.delay(1);
                    }
                    self.nosound();
                    self.col(15, 15);
                    self.gotoxy(x, y);
                    self.wc(WALL);
                    self.delay(8);
                    self.gotoxy(x, y);
                    self.col(0, 0);
                    self.write(" ");
                }
            }
        }
        self.clear_original(original);
        self.clear_keys();
        self.flash(16, 25, "Magic has been released is this chamber!");
    }

    /// Move's CSpells: the matching CWalls appear.
    fn close_spell(&mut self, xway: i32, yway: i32, original: i32) {
        let spot = original - 6; // 61:55, 62:56, 63:57
        self.go(xway, yway);
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == spot {
                    self.set_pf(x, y, 14);
                    for _ in 1..=30 {
                        self.gotoxy(x, y);
                        let r = self.random(15);
                        self.col(r, 15);
                        let r = self.random(4);
                        self.wc(220 + r as u8);
                    }
                    for a in 20..=80 {
                        self.sound(a * 50);
                        self.delay(1);
                    }
                    self.nosound();
                    self.col(15, 15);
                    self.gotoxy(x, y);
                    self.wc(WALL);
                    self.delay(8);
                    self.gotoxy(x, y);
                    self.col(6, 7);
                    self.wc(WALL);
                }
            }
        }
        self.clear_original(original);
        self.clear_keys();
        self.flash(14, 25, "Oh no, new Walls have magically appeared!");
    }

    fn clear_original(&mut self, original: i32) {
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == original {
                    self.set_pf(x, y, NULL);
                    self.gotoxy(x, y);
                    self.write(" ");
                }
            }
        }
    }

    // ---- RETURN.MON ---------------------------------------------------------

    pub(crate) fn move_slow(&mut self) {
        self.move_creatures(1);
    }
    pub(crate) fn move_medium(&mut self) {
        self.move_creatures(2);
    }
    pub(crate) fn move_fast(&mut self) {
        self.move_creatures(3);
    }

    /// Move_Slow, Move_Medium and Move_Fast, which differ only in their
    /// arrays, timer, colour, character, score, sound, gem cost and how
    /// often the player gets a move in.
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
        for l in 1..=num as usize {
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
                    | 58..=63 => {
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
            if self.random(chance) == 1 {
                self.player_move();
            }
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

const REMINDER: &[&str] = &[
    "  This is Volume I of a set of three games that explore the",
    "  depths of Kroz, an underground kingdom so vast and perilous",
    "  that no one but you dares venture in its chambers.",
    "",
    "  The other two games that continue this adventure are:",
    "",
    "          ■ Temple of Kroz",
    "          ■ The Final Crusade of Kroz",
    "",
    "  Also available are three more Kroz games that took place",
    "  in a time before Return to Kroz:",
    "",
    "          ■ Kingdom of Kroz  (a national contest winner)",
    "          ■ Caverns of Kroz",
    "          ■ Dungeons of Kroz",
    "",
    "  Registered players receive a hint sheet and \"Domain\" map.",
];
