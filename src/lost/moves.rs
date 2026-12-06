//! LOST5.MOV: the tablets' messages, the next level, and Move, where the
//! player meets every object in Kroz.

use super::*;

impl Lost {
    fn prayer(&mut self) {
        self.flash(8, 25, "On the Ancient Tablet is a short Mantra, a prayer...");
        self.flash(8, 25, "You take a deep breath and speak the words aloud...");
    }

    /// Every cell holding `from` becomes `to`, drawn with `draw`, with a
    /// tone and a pause per cell: the tablets' transformations.
    fn transform(&mut self, from: i32, to: Option<i32>, pause: i32, draw: fn(&mut Lost)) {
        self.bak(0, 0);
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == from {
                    self.sound(x * y);
                    if let Some(t) = to {
                        self.set_pf(x, y, t);
                    }
                    self.gotoxy(x, y);
                    draw(self);
                    if pause > 0 {
                        self.delay(pause);
                    }
                }
            }
        }
        self.nosound();
    }

    pub(crate) fn tablet_message(&mut self, level: i32) {
        match level {
            1 => self.flash(4, 25, "Once again you uncover the hidden tunnel leading to Gemwhip!"),
            2 => self.flash(6, 25, "Warning to all Adventurers:  No one returns from Gemwhip!"),
            4 => self.flash(8, 25, "Adventurer, try the top right corner if you desire."),
            6 => self.flash(6, 25, "A strange magical gravity force is tugging you downward!"),
            8 => self.flash(10, 25, "Play this level as if viewing it from the side."),
            9 => self.flash(10, 25, "Explorer, you fell into a trap with no way out!"),
            10 => self.flash(2, 25, "A magical forest grows out of control in this region of Gemwhip!"),
            11 => self.flash(14, 25, "The tunnel below contains a magic spell."),
            18 => self.flash(14, 25, "Adventurer, check the \"Valley of the M\"!"),
            22 => self.flash(16, 25, "These walls will seek to entrap you!"),
            24 => self.flash(12, 25, "You have choosen the greedy path Adventurer!"),
            26 => {
                self.flash(13, 25, "No one has ever made it to the 26th level!");
                self.flash(7, 25, "You have shown exceptional skills to reach this far...");
                self.flash(13, 25, "Therefore I grant you the power to see...");
                self.transform(30, Some(54), 0, |g| {
                    g.col(7, 7);
                    g.wc(WALL);
                });
                self.flash(20, 25, "Behold...your path awaits...");
            }
            30 => {
                self.prayer();
                self.flash(6, 25, "\"If goodness is in my heart, that which flows shall...\"");
                self.transform(17, Some(27), 1, |g| {
                    g.art_color = 14;
                    g.col(g.art_color, 7);
                    g.wc(NUGGET);
                });
                self.flash(25, 25, "\"...Turn to Gold!\"");
            }
            32 => {
                self.flash(14, 25, "Adventurer, your path will be cleared...");
                self.set_pf(self.px, self.py, 44);
                self.move_(0, 0, GMOVE);
            }
            37 => {
                self.prayer();
                self.flash(4, 25, "\"Useless bits of rock, rubble and boulders, shall become...\"");
                self.transform(65, Some(9), 4, |g| {
                    g.col(g.gem_color, 7);
                    g.wc(GEM);
                });
                self.flash(20, 25, "\"...Precious Gems of value!\"");
            }
            40 => self.flash(5, 25, "You'll need two keys from level 38 to complete this level!"),
            42 => {
                self.prayer();
                self.flash(4, 25, "\"Barriers of water, like barriers in life, can always be...\"");
                self.transform(17, Some(43), 4, |g| {
                    g.col(6, 7);
                    g.wc(BLOCK);
                });
                self.flash(26, 25, "\"...Overcome!\"");
            }
            46 => self.flash(9, 25, "Follow the sequence if you wish to be successful."),
            48 => {
                self.prayer();
                self.flash(9, 25, "\"A gift can be granted to those who are worthy...\"");
                self.transform(55, Some(9), 4, |g| {
                    g.col(g.gem_color, 7);
                    g.wc(GEM);
                });
                self.flash(13, 25, "\"...And you are found worthy, Adventurer!\"");
            }
            52 => self.flash(18, 25, "Up 4 steps, then left 16 steps."),
            54 => self.flash(23, 25, "G stands from Gemwhip!"),
            56 => {
                self.transform(17, Some(32), 4, |g| {
                    g.col(7, 7);
                    g.write(" ");
                });
                self.flash(17, 25, "The Lava parts to give you access!");
            }
            61 => {
                self.flash(9, 25, "Walls that block your progress shall be removed...");
                self.set_pf(self.px, self.py, 58);
                self.move_(0, 0, GMOVE);
            }
            64 => {
                self.prayer();
                self.flash(10, 25, "\"Tnarg yna rerutnevda ohw sevivrus siht raf...\"");
                self.transform(55, Some(27), 6, |g| {
                    g.art_color = 14;
                    g.col(g.art_color, 7);
                    g.wc(NUGGET);
                });
                self.flash(29, 25, "\"...Dlog!\"");
            }
            66 => self.flash(5, 25, "\"Figurit's Revenge\" appeared in the popular game Jumpman!"),
            68 => {
                self.flash(11, 25, "Suddendly, the lava begins to bubble and flow!");
                self.lava_flow = true;
                self.lava_rate = 75;
            }
            71 => {
                self.prayer();
                self.flash(19, 25, "\"Those not blinded by hate...\"");
                self.transform(4, None, 0, |g| {
                    g.col(6, 7);
                    g.wc(BLOCK);
                });
                self.flash(20, 25, "\"...will be allowed to see!\"");
            }
            72 => {
                self.flash(6, 25, "You feel the entire chamber shiver for a brief moment...");
                self.flash(9, 25, "then a message magically appears on the tablet...");
                self.flash(2, 25, "\"Find the Sacred Tome of Gemwhip, use it's wisdom to free us...\"");
                for _ in 1..=25000 {
                    let r = self.random(5000);
                    self.sound(r + 3000);
                }
                self.nosound();
                self.flash(12, 25, "The the tablet disentagrates in your hands!");
                self.flash(9, 25, "You wonder for a moment what the message meant...");
                self.flash(6, 25, "And resume you journey no more enlightened than before.");
            }
            74 => {
                self.evapo_rate = 30;
                self.flash(4, 25, "Suddenly an intense heat sweeps over this entire chamber...");
                self.flash(5, 25, "You begin to sweat profusely and drink some of your water!");
            }
            75 => {
                self.prayer();
                self.flash(18, 25, "\"Ttocs Rellim Setalutargnoc Uoy!\"");
                self.flash(5, 25, "Your palms sweat as the words echo through the chamber...");
                self.transform(23, Some(65), 7, |g| {
                    g.col(7, 7);
                    g.wc(ROCK);
                });
                self.flash(16, 25, "...Your eyes widen with anticipation!");
            }
            _ => {}
        }
    }

    /// 41 pre-defined levels, 34 random levels.
    pub(crate) fn next_level(&mut self) {
        log::info!("level {}", self.level);
        if Lost::has_level_procedure(self.level) {
            self.level_procedure(self.level);
        } else {
            self.create_playfield();
        }
    }

    fn one_time(&mut self, obj: i32, x: i32, y: i32, msg: &str) {
        if !self.found(obj) {
            self.add_found(obj);
            self.flash(x, y, msg);
        }
    }

    /// Move: the player (or gravity, `human` false) tries a step.
    pub(crate) fn move_(&mut self, xway: i32, yway: i32, human: bool) {
        self.exit_move = false;
        self.move_inner(xway, yway, human);
        if self.exit_move {
            return;
        }
        // JUMP_END:
        self.one_move = false;
    }

    fn move_inner(&mut self, xway: i32, yway: i32, human: bool) {
        let (px, py) = (self.px, self.py);
        if self.sideways
            && yway == -1
            && self.replacement != 75
            && !matches!(self.pf(px + xway, py + yway), 75..=80)
        {
            return;
        }
        if px + xway < XBOT || px + xway > XTOP || py + yway < YBOT || py + yway > YTOP {
            if human {
                self.static_();
                self.add_score(20);
                self.clear_keys();
                self.one_time(0, 16, 25, "An Electrified Wall blocks your way.");
            }
            // `exit` leaves Move without its JUMP_END: OneMove stays as it is
            self.exit_move = true;
            return;
        }
        let target = self.pf(px + xway, py + yway);
        match target {
            0 => self.go(xway, yway, human),
            1..=3 => {
                self.gems -= target;
                if self.gems < 0 {
                    self.dead(true);
                }
                self.add_score(target);
                self.sound(200 + 200 * target);
                self.delay(25);
                self.nosound();
                self.go(xway, yway, human);
                if self.keypressed() {
                    self.ch = self.read_kbd();
                    if self.ch == 27 {
                        self.ch = self.read_kbd();
                    }
                }
            }
            4 | 43 | 64 => {
                if human {
                    self.block_sound();
                    self.add_score(4);
                    self.clear_keys();
                    self.one_time(4, 17, 25, "A Breakable Wall blocks your way.");
                }
            }
            5 => {
                self.go(xway, yway, human);
                self.grab_sound();
                self.whips += 1;
                self.add_score(5);
                self.one_time(5, 26, 25, "You found a Whip.");
            }
            6 => self.stairs(xway, yway, human),
            7 => {
                self.go(xway, yway, human);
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
                    self.gotoxy(11, 25);
                    self.write(&format!("You found {i} gems and {x} whips inside the chest!"));
                    if self.keypressed() {
                        break;
                    }
                }
                self.restore_border();
            }
            8 => {
                self.go(xway, yway, human);
                self.add_score(5);
                let mut x = 7;
                while x >= 1 {
                    self.sound(x * 50 + 300);
                    self.delay(x * 10 + 40);
                    x -= 1;
                }
                self.nosound();
                self.t[4] = if self.fast_pc { 100 } else { 70 };
                self.t[6] = 0;
                self.one_time(8, 18, 25, "You activated a Slow Creature spell.");
            }
            9 => {
                self.go(xway, yway, human);
                self.grab_sound();
                self.gems += 1;
                self.add_score(9);
                self.one_time(9, 15, 25, "Gems give you both points and strength.");
            }
            10 => {
                self.go(xway, yway, human);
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
            11 => {
                self.go(xway, yway, human);
                self.grab_sound();
                self.teleports += 1;
                self.add_score(11);
                self.one_time(11, 20, 25, "You found a Teleport scroll.");
            }
            12 => {
                self.go(xway, yway, human);
                self.keys += 1;
                self.grab_sound();
                self.update_info();
                self.one_time(12, 22, 25, "Use Keys to unlock doors.");
            }
            13 => {
                if human {
                    if self.keys < 1 {
                        for _ in 1..=15 {
                            let r = self.random(99);
                            self.sound(r + 30);
                            self.delay(15);
                            self.nosound();
                            self.delay(15);
                        }
                        self.flash(18, 25, "To pass the Door you need a Key.");
                    } else {
                        self.keys -= 1;
                        self.add_score(11);
                        for x in 10..=90 {
                            self.sound(x);
                            self.delay(15);
                        }
                        self.go(xway, yway, human);
                        self.clear_keys();
                        if !self.found(13) {
                            self.add_found(13);
                            self.flash(12, 25, "The Door opens!  (One of your Keys is used.)");
                        } else {
                            self.clear_keys();
                        }
                        if self.level == 75 && self.px == 33 && self.py == 14 {
                            self.flash(13, 25, "You unlock the door to the Sacred Temple!");
                        }
                    }
                }
            }
            14 | 17 => {
                if human {
                    if target == 14 {
                        self.block_sound();
                    } else {
                        let n = if self.fast_pc { 2000 } else { 500 };
                        for x in 1..=n {
                            let r = self.random(x * 2 + 200);
                            self.sound(r + x);
                        }
                        self.nosound();
                    }
                    self.add_score(14);
                    self.clear_keys();
                    let t = self.pf(px + xway, py + yway);
                    if !self.found(t) {
                        self.add_found(t);
                        match t {
                            14 => self.flash(20, 25, "A Solid Wall blocks your way."),
                            17 => self.flash(18, 25, "You cannot travel through Water."),
                            _ => {}
                        }
                    }
                }
            }
            15 => {
                self.go(xway, yway, human);
                self.add_score(15);
                for x in 1..=7 {
                    self.sound(x * 50 + 300);
                    self.delay(x * 10 + 40);
                }
                self.nosound();
                self.t[6] = if self.fast_pc { 80 } else { 50 };
                self.t[4] = 0;
                self.one_time(15, 18, 25, "You activated a Speed Creature spell.");
            }
            16 => self.trap(xway, yway, human),
            18 => {
                self.go(xway, yway, human);
                self.whip_power += 1;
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
                self.add_score(15);
                self.flash(9, 25, "A Power Ring--your whip is now a little stronger!");
            }
            19 | 20 => {
                if human {
                    self.block_sound();
                    self.add_score(4);
                    self.clear_keys();
                    let t = self.pf(px + xway, py + yway);
                    if !self.found(t) {
                        self.add_found(t);
                        match t {
                            19 => self.flash(14, 25, "You cannot travel through forest terrain."),
                            20 => self.flash(24, 25, "A tree blocks your way."),
                            _ => {}
                        }
                    }
                }
            }
            21 => self.bomb(xway, yway, human),
            22 => {
                self.go(xway, yway, human);
                self.gems -= 10;
                let mut x = if self.fast_pc { 2000 } else { 1400 };
                while x >= 20 {
                    let mut y = 9;
                    while y >= 2 {
                        let r = self.random(y * x + 100);
                        self.sound(r + y * x);
                        y -= 1;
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
            23 => self.pit(xway, yway, human),
            24 => self.tome(xway, yway),
            25 => self.tunnel(xway, yway, human),
            26 => {
                self.go(xway, yway, human);
                self.add_score(11);
                self.grab_sound();
                let n = if self.fast_pc { 8000 } else { 5000 };
                for x in 1..=n {
                    let r = self.random(1000);
                    self.sound(r + x + 200);
                }
                self.nosound();
                self.t[7] = if self.fast_pc { 60 } else { 55 };
                self.one_time(26, 13, 25, "You have activated a Freeze Creature spell!");
            }
            27 => {
                self.go(xway, yway, human);
                self.add_score(27);
                self.grab_sound();
                self.one_time(27, 15, 25, "You found a Gold Nugget...500 points!");
            }
            28 => self.quake(xway, yway, human),
            29 => {
                self.gotoxy(px + xway, py + yway);
                self.col(6, 7);
                self.wc(BLOCK);
                self.set_pf(px + xway, py + yway, 4);
                self.block_sound();
                self.clear_keys();
                self.one_time(29, 13, 25, "An Invisible Crumbled Wall blocks your way.");
            }
            30 => {
                self.gotoxy(px + xway, py + yway);
                self.col(6, 7);
                self.wc(WALL);
                self.set_pf(px + xway, py + yway, 14);
                self.block_sound();
                self.clear_keys();
                self.one_time(30, 17, 25, "An Invisible Wall blocks your way.");
            }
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
            32 => self.go(xway, yway, human),
            33 | 37 | 39 => {
                self.go(xway, yway, human);
                self.clear_all(target);
            }
            34 => self.zap(xway, yway, human),
            35 => self.create(xway, yway, human),
            36 => {
                if human {
                    self.block_sound();
                    if !self.found(36) {
                        self.flash(14, 25, "You have discovered a Creature Generator!");
                        self.add_found(36);
                    }
                }
            }
            38 => {
                if human {
                    self.block_sound();
                    self.add_score(4);
                    self.clear_keys();
                    self.one_time(38, 19, 25, "A Moving Wall blocks your way.");
                }
            }
            41 => {
                self.go(xway, yway, human);
                self.grab_sound();
                let n = if self.fast_pc { 120 } else { 70 };
                for i in 1..=n {
                    let mut x = 7;
                    while x >= 1 {
                        self.sound(i * x);
                        x -= 1;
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
                self.flash(11, 25, "Yah Hoo! You discovered a Reveal Gems Scroll!");
            }
            42 => {
                self.go(xway, yway, human);
                self.grab_sound();
                self.score += self.level as i64 + 250;
                self.update_info();
                if !self.found(42) {
                    self.add_found(42);
                    self.flash(7, 25, "You found an Ancient Tablet of Wisdom...2,500 points!");
                }
                self.clear_keys();
                self.tablet_message(self.level);
            }
            44 => {
                self.go(xway, yway, human);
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
                self.clear_all(44);
                self.clear_keys();
                if !self.found(44) {
                    self.add_found(44);
                    self.flash(19, 25, "You triggered Exploding Walls!");
                } else {
                    self.clear_keys();
                }
            }
            45 => {
                let a = self.random(self.difficulty) + 13;
                self.go(xway, yway, human);
                self.grab_sound();
                self.score += 100;
                self.gems += a;
                self.update_info();
                self.clear_keys();
                let mut b = 14;
                loop {
                    b += 1;
                    if b > 15 {
                        b = 13;
                    }
                    self.col(b, 15);
                    self.delay(20);
                    self.gotoxy(15, 25);
                    self.write(&format!("You found a Pouch containing {a} Gems!"));
                    if self.keypressed() {
                        break;
                    }
                }
                self.restore_border();
            }
            46 => {
                if human {
                    self.block_sound();
                    self.clear_keys();
                    self.flash(9, 25, "Statues are very dangerous...they drain your Gems!");
                }
            }
            47 => {
                self.go(xway, yway, human);
                for _ in 1..=75 {
                    self.done = false;
                    loop {
                        let x = self.random(XSIZE) + XBOT;
                        let y = self.random(YSIZE) + YBOT;
                        if matches!(self.pf(x, y), 4 | 14) {
                            let r = self.random(2500);
                            self.sound(r + 999);
                            self.done = true;
                            let v = self.pf(x, y);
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
                self.flash(4, 25, "Yikes!  A trap has made many of the wall sections invisible!");
            }
            48..=50 => {
                self.go(xway, yway, human);
                self.grab_sound();
                if self.bonus == target - 48 {
                    self.bonus = target - 47;
                }
            }
            51 => {
                self.go(xway, yway, human);
                self.grab_sound();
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
                    self.flash(16, 25, "Super Gemwhip Bonus -- 10,000 points!");
                }
            }
            52..=54 => {
                if human {
                    self.block_sound();
                    self.add_score(14);
                    self.clear_keys();
                    self.one_time(14, 20, 25, "A Solid Wall blocks your way.");
                }
            }
            55..=57 => self.go(xway, yway, human),
            58..=60 => self.open_spell(xway, yway, human, target),
            61..=63 => self.close_spell(xway, yway, human, target),
            65 => {
                if human {
                    self.push_rock(xway, yway, human);
                }
            }
            66 => {
                if human {
                    self.gems -= 1;
                    if self.gems < 0 {
                        self.dead(true);
                    }
                    self.add_score(20);
                    self.static_();
                    if !self.found(66) {
                        self.add_found(66);
                        self.clear_keys();
                        self.flash(11, 25, "You hit a Electrified Wall!  You lose one Gem.");
                    } else {
                        self.clear_keys();
                    }
                }
            }
            67 | 224..=231 => {
                self.go(xway, yway, human);
                self.clear_all(target);
            }
            68..=74 => {
                self.go(xway, yway, human);
                let (i, ch): (i32, u8) = match target {
                    68 => {
                        self.col(6, 7);
                        (4, BLOCK)
                    }
                    69 => {
                        self.col(7, 7);
                        (65, ROCK)
                    }
                    70 => {
                        self.col(self.gem_color, 7);
                        (9, GEM)
                    }
                    71 => {
                        self.col(2, 7);
                        (10, INVISIBLE)
                    }
                    72 => {
                        self.col(15, 7);
                        (5, WHIP)
                    }
                    73 => {
                        self.col(self.art_color, 7);
                        (27, NUGGET)
                    }
                    _ => {
                        self.col(6, 7);
                        self.bak(2, 7);
                        (20, TREE)
                    }
                };
                for b in 1..=10 {
                    let (r1, r2) = (self.random(8), self.random(8));
                    self.bak(r1, r2);
                    self.sound((b + 25) * b * 2);
                    self.trigger_trap(false, i, ch);
                    self.delay(5);
                }
                self.nosound();
                if i == 20 {
                    self.bak(2, 7);
                } else {
                    self.bak(0, 0);
                }
                self.trigger_trap(true, i, ch);
                self.bak(0, 0);
                self.clear_keys();
            }
            75 => {
                if human {
                    self.one_move = true;
                    self.go(xway, yway, human);
                    if !self.found(75) {
                        self.add_found(75);
                        self.clear_keys();
                        self.flash(24, 25, "You grabbed a Rope.");
                    }
                }
            }
            252 => self.secret_message(),
            82 => self.shoot(xway, yway, human, true),
            83 => self.shoot(xway, yway, human, false),
            76..=80 => self.drop_rope(xway, yway, human, target),
            81 => self.got_amulet(xway, yway, human),
            _ => {
                if human {
                    self.block_sound();
                }
            }
        }
    }

    /// Every cell holding `v` becomes empty (the hidden triggers).
    fn clear_all(&mut self, v: i32) {
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == v {
                    self.set_pf(x, y, NULL);
                }
            }
        }
    }

    fn stairs(&mut self, xway: i32, yway: i32, human: bool) {
        self.go(xway, yway, human);
        self.clear_keys();

        if self.level == 75 {
            self.end_routine();
        }

        if self.mix_up {
            self.level = self.random(73) + 2;
        } else {
            self.level += 1;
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
        for n in [0, 8, 15, 17, 19, 20, 21, 22, 26, 28, 36, 66] {
            self.found[n] = false;
        }
        self.gen_num = 0;
        self.tree_rate = -1;
        self.lava_flow = false;
        self.evapo_rate = 0;
        self.magic_e_walls = false;
        self.hide_level = false;
        self.hide_open_wall = false;
        self.hide_rock = false;
        self.hide_stairs = false;
        self.hide_gems = false;
        self.hide_mblock = false;
        self.hide_trap = false;
        self.hide_create = false;
        self.grav_on = false;
        self.grav_rate = 0;
        self.grav_counter = 0;
        self.bonus = 0;
        self.sideways = false;
        self.replacement = NULL;

        self.next_level();

        // NOTE: The lines below are special conditions
        self.special_conditions();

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
        if self.level == 75 {
            self.flash(8, 25, "You've finally reached the deepest chamber of Gemwhip!");
        } else if self.sideways {
            self.flash(13, 25, "Press any key to begin this SIDEWAYS level.");
        } else {
            self.flash(17, 25, "Press any key to begin this level.");
        }
    }

    fn trap(&mut self, xway: i32, yway: i32, human: bool) {
        self.go(xway, yway, human);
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
        let mut yb = 60;
        while yb >= 1 {
            let mut x = 550;
            while x >= 20 {
                self.sound(yb * x);
                x -= 1;
            }
            yb -= 1;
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
            self.bak(0, 0);
        } else {
            self.gotoxy(self.px, self.py);
            self.bak(0, 0);
            self.write(" ");
        }
        self.clear_keys();
        self.one_time(16, 19, 25, "You activated a Teleport trap!");
    }

    fn bomb(&mut self, xway: i32, yway: i32, human: bool) {
        self.go(xway, yway, human);
        self.xr = 0;
        self.xl = 0;
        self.yr = 0;
        self.yl = 0;
        for i in 70..=600 {
            self.sound(i * 2);
            self.delay(3);
        }
        self.bor(15);
        self.noise_down(if self.fast_pc { 8230 } else { 5000 });
        let hit = |v: i32| {
            matches!(v,
                0..=4 | 13 | 16 | 19 | 28..=32 | 33 | 35 | 36..=39 | 43 | 45 | 48..=51 | 64 | 67
                | 68..=74 | 224..=231)
        };
        for width in 1..=4 {
            self.sound(30);
            self.bomb_reach(width);
            for x in self.px - self.xl..=self.px + self.xr {
                for y in self.py - self.yl..=self.py + self.yr {
                    if hit(self.pf(x, y)) {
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
                    if hit(self.pf(x, y)) {
                        self.gotoxy(x, y);
                        self.col(0, 0);
                        self.write(" ");
                        let v = self.pf(x, y);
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

    fn pit(&mut self, xway: i32, yway: i32, human: bool) {
        self.go(xway, yway, human);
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
            if i == 8 {
                self.col(15, 15);
                self.bak(6, 7);
                self.gotoxy(38, 12);
                self.write("<--- HALF WAY!!!");
                self.bak(0, 0);
                self.col(14, 15);
            } else if i == 9 {
                self.bak(6, 7);
                self.gotoxy(38, 12);
                self.write("                ");
                self.bak(0, 0);
                self.col(14, 15);
            }
            for y in 2..=24 {
                x -= 8;
                self.sound(x);
                self.gotoxy(34, y);
                self.wc(PLAYER);
                self.delay(52 - (3 * i));
                self.gotoxy(34, y);
                self.write(" ");
            }
            self.nosound();
        }
        self.gotoxy(34, 24);
        self.write("_");
        self.noise_down(8000);
        self.nosound();
        self.clear_keys();
        self.flash(29, 1, "* SPLAT!! *");
        self.dead(false);
    }

    fn tome(&mut self, xway: i32, yway: i32) {
        log::info!("the Tome of Gemwhip");
        self.tome_message();
        for _ in 1..=3 {
            self.tome_effects();
        }
        self.bak(0, 0);
        for x in 1..=24 {
            let mut y = 5;
            while y >= 1 {
                self.sound(x * 45 + y * 10);
                self.delay(y * 3);
                self.nosound();
                self.delay(40);
                self.gotoxy(33, 8);
                let (a, b) = (self.random(16), self.random(16));
                self.col(a, b);
                self.wc(TOME);
                y -= 1;
            }
        }
        self.gotoxy(33, 8);
        self.col(16, 16);
        self.bak(2, 7);
        self.wc(STAIRS);
        self.bak(0, 0);
        self.set_pf(self.px + xway, self.py + yway, 6);
        self.score += 5000;
        self.update_info();
        self.clear_keys();
        self.flash(5, 25, "The Sacred Tome of Gemwhip is finally yours--50,000 points!");
        self.flash(9, 25, "Congratualtions, Adventurer, you finally did it!!!");
    }

    fn tunnel(&mut self, xway: i32, yway: i32, human: bool) {
        self.px_old = self.px;
        self.py_old = self.py;
        self.go(xway, yway, human);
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
            if matches!(self.pf(x + a, y + b), 0 | 32 | 33 | 37 | 39 | 55..=57 | 67 | 224..=231)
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
        if matches!(self.pf(x, y), 55..=57) {
            self.replacement = self.pf(x, y);
        } else {
            self.replacement = NULL;
        }
        self.set_pf(x, y, 40);
        let n = if self.fast_pc { 2100 } else { 400 };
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

    fn quake(&mut self, xway: i32, yway: i32, human: bool) {
        self.go(xway, yway, human);
        let n = if self.fast_pc { 5500 } else { 2500 };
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
                if matches!(self.pf(x, y), 0..=3 | 5 | 7..=11 | 15..=16 | 26 | 32 | 33 | 37 | 39 | 67 | 224..=231)
                {
                    self.done = true;
                    self.set_pf(x, y, 65);
                    self.gotoxy(x, y);
                    self.col(7, 7);
                    self.wc(ROCK);
                }
                if self.random(100) == 0 || self.done {
                    break;
                }
            }
            let n = if self.fast_pc { 700 } else { 400 };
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

    fn zap(&mut self, xway: i32, yway: i32, human: bool) {
        self.go(xway, yway, human);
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
                    let mut x = if self.fast_pc { 230 } else { 80 };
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

    fn create(&mut self, xway: i32, yway: i32, human: bool) {
        if !self.sideways {
            self.go(xway, yway, human);
            if self.s_num < 945 {
                for _ in 1..=45 {
                    self.done = false;
                    loop {
                        let x = self.random(XSIZE) + XBOT;
                        let y = self.random(YSIZE) + YBOT;
                        if matches!(self.pf(x, y), 0 | 224) {
                            self.done = true;
                            self.set_pf(x, y, 1);
                            self.gotoxy(x, y);
                            self.col(12, 7);
                            self.wc(self.slow);
                            self.s_num += 1;
                            let n = self.s_num as usize;
                            self.sx[n] = x;
                            self.sy[n] = y;
                            for x in 5..=50 {
                                self.sound(x * 12);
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
        } else if self.gems > 13 {
            // is a Sideways level
            self.go(xway, yway, human);
            self.gems -= 3;
            let mut x = 6000;
            while x >= 3000 {
                let r = self.random(x);
                self.sound(r + 999);
                x -= 1;
            }
            self.nosound();
            self.update_info();
            if self.random(2) == 0 {
                self.flash(12, 25, "A strong wind blows away three of your Gems!");
            } else {
                self.flash(11, 25, "Three of your Gems dissolve before your eyes!");
            }
        } else {
            self.flash(4, 25, "You find nothing here!");
        }
    }

    fn open_spell(&mut self, xway: i32, yway: i32, human: bool, original: i32) {
        let spot = original - 6; // 58..60 open 52..54
        self.go(xway, yway, human);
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
                    let mut a = 60;
                    while a >= 1 {
                        self.sound(a * 40);
                        self.delay(1);
                        a -= 1;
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
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == original {
                    self.set_pf(x, y, NULL);
                    self.gotoxy(x, y);
                    self.write(" ");
                }
            }
        }
        self.clear_keys();
        if !self.found(original) {
            self.add_found(original);
            self.flash(14, 25, "Magic has been released is this chamber!");
        }
    }

    fn close_spell(&mut self, xway: i32, yway: i32, human: bool, original: i32) {
        let spot = original - 6; // 61..63 close 55..57
        self.go(xway, yway, human);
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
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == original {
                    self.set_pf(x, y, NULL);
                    self.gotoxy(x, y);
                    self.write(" ");
                }
            }
        }
        self.clear_keys();
        if !self.found(original) {
            self.add_found(original);
            self.flash(18, 25, "New Walls have magically appeared!");
        }
    }

    fn push_rock(&mut self, xway: i32, yway: i32, human: bool) {
        let mut rxway = 0;
        let mut ryway = 0;
        let mut no_go = false;
        if xway == 1 {
            rxway = 2;
        }
        if xway == -1 {
            rxway = -2;
        }
        if yway == 1 {
            ryway = 2;
        }
        if yway == -1 {
            ryway = -2;
        }
        self.rx = self.px + rxway;
        self.ry = self.py + ryway;
        if xway == 1 && self.rx > 65 {
            no_go = true;
        }
        if xway == -1 && self.rx < 2 {
            no_go = true;
        }
        if yway == 1 && self.ry > 24 {
            no_go = true;
        }
        if yway == -1 && self.ry < 2 {
            no_go = true;
        }
        self.clear_keys();
        if !no_go {
            let v = self.pf(self.rx, self.ry);
            match v {
                0 | 32 | 33 | 37 | 39 | 41 | 44 | 47 | 55..=57 | 61..=63 | 67 | 68..=74 | 224..=231 => {
                    if self.replacement != 75 || yway == 0 {
                        self.move_rock(xway, yway);
                    } else {
                        self.block_sound();
                    }
                }
                1..=3 => {
                    self.score += v as i64;
                    self.move_rock(xway, yway);
                    self.sound(600);
                    self.delay(20);
                    self.nosound();
                }
                4 | 13 | 14 | 17 | 19 | 20 | 22 | 24 | 25 | 29..=31 | 36 | 38 | 43 | 46 | 52..=54 | 64
                | 65 | 75 => self.block_sound(),
                5 | 7..=12 | 16 | 18 | 21 | 26 | 27 | 34 | 35 | 42 | 45 | 48..=51 | 58..=60 | 76..=80
                | 82 | 83 => {
                    self.move_rock(xway, yway);
                    self.grab_sound();
                }
                66 => {
                    self.move_rock(xway, yway);
                    self.set_pf(self.rx, self.ry, NULL);
                    self.sound(90);
                    self.clear_keys();
                    for _ in 1..=20 {
                        self.gotoxy(self.rx, self.ry);
                        let r = self.random(15);
                        self.col(r + 1, 15);
                        let r = self.random(8);
                        self.bak(r, 0);
                        self.wc(EWALL);
                        let r = self.random(15);
                        self.bor(r + 1);
                    }
                    self.bor(4);
                    self.bak(0, 0);
                    self.gotoxy(self.rx, self.ry);
                    self.col(0, 0);
                    self.write(" ");
                    self.noise_down(30000);
                    self.nosound();
                    if !self.found(0) {
                        self.add_found(0);
                        self.clear_keys();
                        self.flash(21, 25, "The Boulder is vaporized!");
                    }
                }
                6 | 23 => {
                    let n = if self.fast_pc { 500 } else { 330 };
                    for _ in 1..=n {
                        let r = self.random(100);
                        self.sound(r + 20);
                        self.delay(1);
                    }
                    self.nosound();
                    self.gotoxy(self.px + xway, self.py + yway);
                    self.col(0, 0);
                    self.write(" ");
                    self.go(xway, yway, human);
                    let mut i = 130;
                    while i >= 5 {
                        self.sound(i * 8);
                        self.delay(3);
                        i -= 1;
                    }
                    self.nosound();
                }
                _ => {}
            }
        } else {
            self.block_sound();
        }
        if !self.found(65) {
            self.add_found(65);
            self.clear_keys();
            self.flash(21, 25, "You pushed a big Boulder!");
        }
    }

    fn drop_rope(&mut self, xway: i32, yway: i32, human: bool, a: i32) {
        if human {
            self.one_move = true;
        }
        self.go(xway, yway, human);
        for x in XBOT..=XTOP {
            for y in YBOT..=YTOP {
                if self.pf(x, y) == a {
                    let mut i = y;
                    loop {
                        if self.pf(x, i) == 40 {
                            self.replacement = 75;
                        } else {
                            self.set_pf(x, i, 75);
                        }
                        for b in 20..=40 {
                            self.gotoxy(x, i);
                            let r = self.random(16);
                            self.col(r, 7);
                            self.wc(DROP_ROPE);
                            self.sound(i * b * 3);
                            self.delay(4);
                        }
                        self.nosound();
                        if self.pf(x, i) != 75 {
                            self.gotoxy(x, i);
                            self.col(14, 15);
                            self.wc(PLAYER);
                        } else {
                            self.gotoxy(x, i);
                            self.col(7, 7);
                            self.wc(ROPE);
                        }
                        i += 1;
                        if i > 23
                            || matches!(self.pf(x, i + 1),
                                4 | 13 | 14 | 17 | 19..=25 | 29..=31 | 42 | 43 | 52..=60 | 64..=66
                                | 75 | 100..=223 | 232..=254)
                        {
                            break;
                        }
                    }
                }
            }
        }
    }
}
