//! RETURN.TIT: printing, the side panel, the opening questions, the title
//! and its menu, high scores, death, random levels, drawing the field, the
//! keyboard and the whip.

use super::*;

impl Return {
    pub(crate) fn print(&mut self, xpos: i32, ypos: i32, message: &str) {
        self.gotoxy(xpos, ypos);
        self.write(message);
    }

    pub(crate) fn print_num(&mut self, ypos: i32, num: i64) {
        self.gotoxy(70, ypos);
        self.write("       ");
        let mut s = num.to_string();
        if ypos == 2 && self.score > 0 {
            s.push('0');
        }
        if ypos == 11 {
            match self.whip_power {
                0..=3 => {}
                4..=5 => s.push('+'),
                _ => s.push_str("++"),
            }
        }
        self.gotoxy(73 - s.len() as i32 / 2, ypos);
        self.write(&s);
    }

    pub(crate) fn flash(&mut self, xpos: i32, ypos: i32, message: &str) {
        let mut counter = 14;
        self.clear_keys();
        loop {
            counter += 1;
            if counter > 15 {
                counter = 13;
            }
            self.col(counter, 15);
            self.delay(20);
            self.print(xpos, ypos, message);
            if self.keypressed() {
                break;
            }
        }
        self.restore_border();
    }

    pub(crate) fn play(&mut self, start: i32, stop: i32, speed: i32) {
        if start <= stop {
            for x in start..=stop {
                self.sound(x);
                self.delay(speed);
            }
        } else {
            let mut x = start;
            while x >= stop {
                self.sound(x);
                self.delay(speed);
                x -= 1;
            }
        }
        self.nosound();
    }

    pub(crate) fn update_info(&mut self) {
        self.bak(7, 0);
        self.col(4, 7);
        self.print_num(2, self.score);
        self.print_num(5, self.level as i64);
        if self.gems > 9 {
            self.print_num(8, self.gems as i64);
        } else {
            self.col(20, 23);
            self.print_num(8, self.gems as i64);
            self.col(4, 7);
        }
        self.print_num(11, self.whips as i64);
        self.print_num(14, self.teleports as i64);
        self.print_num(17, self.keys as i64);
        self.bak(0, 0);
    }

    pub(crate) fn add_score(&mut self, what: i32) {
        let level = self.level as i64;
        match what {
            1..=3 => self.score += what as i64, // Monsters
            4 | 14 => {
                // Block
                if self.score > 2 {
                    self.score -= 2
                }
            }
            5 => self.score += 1,     // Whip
            6 => self.score += level, // Stairs
            7 => self.score += 5,     // Chest
            9 => self.score += 1,     // Gem
            10 => self.score += 10,   // Invisible
            11 => self.score += 1,    // Teleport
            15 => self.score += 2,    // SpeedTime
            16 => {
                // Trap
                if self.score > 5 {
                    self.score -= 5
                }
            }
            22 => self.score += 25, // Lava
            20 => {
                // Border
                if self.score > level {
                    self.score -= level / 2
                }
            }
            27 => self.score += 50,        // Nugget
            35 => self.score += level * 2, // Create
            36 => self.score += 50,        // Generator
            38 => self.score += 1,         // MBlock
            _ => {}
        }
        self.update_info();
    }

    pub(crate) fn screen(&mut self) {
        self.clear_keys();
        self.color = true;
        self.bak(0, 0);
        self.d.clrscr();
        self.bor(3);
        self.cur(3);
        self.col(9, 9);
        self.gotoxy(33, 3);
        self.write("RETURN TO KROZ");
        self.gotoxy(18, 10);
        self.col(15, 7);
        self.write("Is your screen Color or Monochrome (C/M)? C");
        let (x, y) = (self.d.wherex(), self.d.wherey());
        self.gotoxy(x - 1, y);
        self.cur(2);
        self.ch = self.read_kbd();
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
        self.fast_pc = self.ch.to_ascii_uppercase() == b'F';
        self.d.machine = if self.fast_pc { crate::dos::AT386 } else { crate::dos::XT };
        log::info!("colour {} fast PC {}", self.color, self.fast_pc);
        self.d.clrscr();
    }

    pub(crate) fn border(&mut self) {
        self.gotoxy(1, 24);
        self.bc = self.random(8) + 8;
        self.bb = self.random(7) + 1;
        self.col(self.bc, 0);
        self.bak(self.bb, 7);
        for i in 1..=66 {
            self.gotoxy(i, 25);
            self.wc(BLOCK);
            self.gotoxy(i, 1);
            self.wc(BLOCK);
        }
        for i in 2..=24 {
            self.gotoxy(1, i);
            self.wc(BLOCK);
            self.gotoxy(66, i);
            self.wc(BLOCK);
        }
        self.bak(0, 0);
    }

    /// Restores the bottom line of the border.
    pub(crate) fn restore_border(&mut self) {
        self.gotoxy(2, 25);
        self.col(self.bc, 0);
        self.bak(self.bb, 7);
        for _ in 1..=64 {
            self.wc(BLOCK);
        }
        self.bak(0, 0);
    }

    pub(crate) fn init_screen(&mut self) {
        self.slow = 142;
        self.medium = 153;
        self.fast = 234;
        self.restart = false;
        self.score = 0;
        self.level = 1;
        self.whips = 5;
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
            8 => {
                self.gems = 25;
                self.whips = 10;
            }
            5 => self.gems = 18,
            2 => self.gems = 10,
            _ => {}
        }
        self.replacement = NULL;
        self.bonus = 0;
        self.lava_flow = false;
        self.found = [false; 256];
        self.gen_num = 0;
        self.gen_factor = if self.fast_pc { 28 } else { 17 };
        if self.mix_up {
            self.gems = 40;
            self.whips = 20;
            self.teleports = 5;
            self.keys = 1;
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
            self.t[x] = -1; // reset timers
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

    pub(crate) fn title(&mut self) {
        self.nosound();
        self.clear_keys();
        self.bak(1, 0);
        self.bor(4);
        self.d.clrscr();
        self.cur(3);
        self.gotoxy(32, 1);
        self.col(4, 7);
        self.bak(1, 0);
        self.write("▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄");
        self.gotoxy(32, 3);
        self.write("▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀");
        self.gotoxy(25, 5);
        self.col(15, 15);
        self.write("An Apogee Software Production");
        self.gotoxy(28, 7);
        self.write("Created by Scott Miller");
        self.gotoxy(1, 9);
        self.col(11, 7);
        self.writeln("  In your search for the precious Crown within the mysterious kingdom of Kroz");
        self.writeln("  you have blundered upon a secret passage leading deep into the Earth.  With");
        self.writeln("  your worn lantern you journey downward void of fear,  sweat beading on your");
        self.writeln("  forehead as you anticipate great treasures.  Undoubtedly, the Crown must be");
        self.writeln("  guarded by unspeakable dangers.  Still, armed with a whip and great courage");
        self.writeln("           you decide to continue your quest, and journey downward...");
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
                self.gotoxy(32, 2);
                let r = self.random(16);
                self.col(r, 0);
                self.write(" RETURN TO KROZ ");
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
                // 'N', ' ', #13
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
            self.gotoxy(32, 2);
            let r = self.random(16);
            self.col(r, 0);
            self.write(" RETURN TO KROZ ");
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
            self.gotoxy(33, 2);
            self.write("RETURN TO KROZ");
            self.gotoxy(17, 4);
            self.col(6, 7);
            self.write("Copyright (c) 1990 Apogee Software Productions");
            self.gotoxy(7, 6);
            self.write("Version 1.2 -- Volume I of the Super Kroz Trilogy by Scott Miller");
            self.gotoxy(1, 8);
            self.col(4, 7);
            for _ in 1..=80 {
                self.wc(196);
            }
            for (y, k, rest) in [
                (12, "B", "egin your descent into Kroz..."),
                (14, "I", "nstructions"),
                (16, "M", "arketing Kroz"),
                (18, "S", "tory Behind Kroz"),
                (20, "O", "riginal Kroz Trilogy"),
            ] {
                self.col(14, 15);
                self.gotoxy(28, y);
                self.write(k);
                self.col(11, 7);
                self.write(rest);
            }
            self.gotoxy(27, 23);
            self.col(15, 0);
            self.bak(1, 7);
            self.write("Your choice (B/I/M/S/O)? B");
            let (x, y) = (self.d.wherex(), self.d.wherey());
            self.gotoxy(x - 1, y);
            self.cur(2);
            self.clear_keys();
            self.ch = self.read_kbd();
            self.mix_up = self.ch.to_ascii_uppercase() == b'R';
            self.clear_keys();
            self.cur(3);
            match self.ch.to_ascii_uppercase() {
                b'I' => {
                    self.page(4, 32, "THE INSTRUCTIONS", "────────────────", INSTRUCTIONS1);
                    self.page_again(32, "THE INSTRUCTIONS", "────────────────", INSTRUCTIONS2);
                }
                b'M' => self.page(10, 29, "THE MARKETING OF KROZ", "─────────────────────", MARKETING),
                b'S' => self.page(13, 29, "THE STORY BEHIND KROZ", "─────────────────────", STORY),
                b'O' => self.page(15, 27, "THE ORIGINAL KROZ TRILOGY", "─────────────────────────", ORIGINAL),
                _ => {
                    // 'B', and anything else (goto DESCENT)
                    let mut x = 40;
                    while x >= 4 {
                        let mut y = 100;
                        while y >= 20 {
                            self.sound(x * y);
                            self.delay(1);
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
    /// "Press any key to continue." (The instructions set the border
    /// before the background, the others after; both before any drawing.)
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

    /// The second page of the instructions: no border change.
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

    fn heading(&mut self, hx: i32, head: &str, rule: &str) {
        self.gotoxy(hx, 2);
        self.col(14, 7);
        self.writeln(head);
        self.gotoxy(hx, 3);
        self.writeln(rule);
    }

    /// RETURN.HS: read it, or write the starting table when it is missing.
    pub(crate) fn load_high_scores(&mut self) {
        let parsed = self.d.files.read("RETURN.HS").and_then(|b| {
            let text = String::from_utf8(b).ok()?;
            let list: Vec<HsEntry> = text
                .lines()
                .filter_map(|l| {
                    let mut p = l.splitn(3, '\t');
                    let score = p.next()?.parse().ok()?;
                    let level = p.next()?.parse().ok()?;
                    let name = p.next().unwrap_or("").to_string();
                    Some(HsEntry { name, high_score: score, high_level: level })
                })
                .collect();
            (list.len() == 15).then_some(list)
        });
        match parsed {
            Some(list) => {
                for (i, e) in list.into_iter().enumerate() {
                    self.hs_list[i + 1] = e;
                }
            }
            None => {
                for x in 1..=15 {
                    let (name, s, l) = match x {
                        1 => ("Scott Miller", 10963, 11),
                        2 => ("I. Jones", 4281, 5),
                        _ => ("-----", 0, 0),
                    };
                    self.hs_list[x] = HsEntry { name: name.to_string(), high_score: s, high_level: l };
                }
                self.save_high_scores();
            }
        }
    }

    fn save_high_scores(&mut self) {
        let text: String = (1..=15)
            .map(|x| {
                let e = &self.hs_list[x];
                format!("{}\t{}\t{}\n", e.high_score, e.high_level, e.name)
            })
            .collect();
        self.d.files.write("RETURN.HS", text.as_bytes());
    }

    pub(crate) fn high_score(&mut self, play_again: bool) {
        self.clear_keys();
        self.d.window(2, 2, XSIZE + 1, YSIZE + 1);
        self.bak(0, 0);
        self.d.clrscr();
        self.d.window(1, 1, 80, 25);
        self.cur(3);
        self.load_high_scores();
        self.col(9, 9);
        self.gotoxy(28, 3);
        self.write("RETURN TO KROZ");
        self.col(11, 7);
        self.gotoxy(16, 5);
        self.write("NAME");
        self.gotoxy(33, 5);
        self.write("HIGH SCORE");
        self.gotoxy(49, 5);
        self.write("LEVEL");
        let mut place = 1usize;
        let mut stop = false;
        loop {
            if self.score > self.hs_list[place].high_score {
                stop = true;
            }
            place += 1;
            if !stop && place > 15 {
                place = 100;
            }
            if stop || place > 15 {
                break;
            }
        }
        place -= 1;
        // The Pascal also fills in HSList[99] when the score makes no
        // place (past the end of the array); that write is left out.
        if place < 16 {
            let mut x = 15;
            while x >= place.max(2) {
                self.hs_list[x] = self.hs_list[x - 1].clone();
                x -= 1;
            }
            self.hs_list[place] = HsEntry {
                name: String::new(),
                high_score: self.score,
                high_level: self.level as i64,
            };
        }
        for x in 1..=15 {
            if x % 2 == 1 {
                self.col(12, 7);
            } else {
                self.col(13, 7);
            }
            let e = self.hs_list[x].clone();
            self.gotoxy(13, x as i32 + 6);
            self.write(&format!("{x:2}"));
            self.gotoxy(16, x as i32 + 6);
            self.write(&e.name);
            self.gotoxy(36, x as i32 + 6);
            self.d.write_num(e.high_score);
            if e.high_score > 0 {
                self.write("0");
            }
            self.gotoxy(50, x as i32 + 6);
            self.d.write_num(e.high_level);
        }
        self.clear_keys();
        if place < 16 {
            self.bak(4, 7);
            self.gotoxy(16, place as i32 + 6);
            self.write("               ");
            self.col(4, 0);
            self.bak(7, 7);
            self.gotoxy(15, 23);
            self.write("Enter your name then press <enter>.");
            self.col(15, 15);
            self.bak(4, 7);
            self.gotoxy(16, place as i32 + 6);
            self.cur(2);
            let name = self.d.readln(15);
            log::info!("high score {} entered as {:?}", self.score, name);
            self.hs_list[place].name = name;
            self.cur(3);
            self.save_high_scores();
        }
        self.bak(0, 0);
        self.gotoxy(15, 23);
        self.write("                                   ");
        for x in 1..=999 {
            self.sx[x] = 0;
            self.sy[x] = 0;
            self.mx[x] = 0;
            self.my[x] = 0;
            self.fx[x] = 0;
            self.fy[x] = 0;
            self.bx[x] = 0;
            self.by[x] = 0;
        }
        if play_again {
            self.flash(14, 25, "Do you want to play another game (Y/N)?");
        } else {
            self.ch = b'N';
            self.flash(21, 25, "Press any key to continue.");
        }
        if play_again {
            self.ch = self.read_kbd();
        }
        if self.ch.to_ascii_uppercase() != b'N' {
            self.restart = true;
        } else {
            self.bak(0, 0);
            self.col(15, 15);
            self.bor(0);
            self.cur(1);
            self.d.clrscr();
            if !play_again {
                self.gotoxy(1, 2);
                self.writeln("Congratulations for completing RETURN TO KROZ!");
            } else {
                self.gotoxy(16, 2);
                self.writeln("RETURN TO KROZ");
            }
            self.sign_off();
        }
    }

    pub(crate) fn won(&mut self) {
        log::info!("won with score {}", self.score);
        self.border();
        self.clear_keys();
        self.col(16, 31);
        self.bak(self.bb, 0);
        self.print(10, 1, "YOUR QUEST FOR THE CROWN OF KROZ WAS SUCCESSFUL!");
        self.bak(0, 0);
        self.high_score(false);
    }

    pub(crate) fn dead(&mut self, dead_dot: bool) {
        log::info!("died on level {} with score {}", self.level, self.score);
        if self.gems > 9 {
            self.col(4, 7);
        } else {
            self.gems = 0;
            self.col(20, 23);
        }
        self.bak(7, 0);
        self.gotoxy(71, 8);
        self.write("     ");
        let s = self.gems.to_string();
        self.gotoxy(73 - s.len() as i32 / 2, 8);
        self.write(&s);
        self.bak(0, 0);
        if dead_dot {
            let mut x = 150;
            while x >= 5 {
                self.gotoxy(self.px, self.py);
                self.col(x, x);
                let r = self.random(8);
                self.bak(r, 0);
                self.wc(PLAYER);
                self.sound(x * x);
                x -= 1;
            }
        }
        self.nosound();
        self.clear_keys();
        self.col(16, 16);
        self.bak(self.bb, 7);
        self.print(27, 1, "YOU HAVE DIED!!");
        self.bak(0, 0);
        loop {
            let (a, b) = (self.random(16), self.random(16));
            self.col(a, b);
            self.gotoxy(self.px, self.py);
            if dead_dot {
                self.write("*");
            }
            self.print(21, 25, "Press any key to continue.");
            if self.keypressed() {
                break;
            }
        }
        self.border();
        self.high_score(true);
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
            // reset monster's X, Y
            self.bx[x] = 0;
            self.by[x] = 0;
            self.sx[x] = 0;
            self.sy[x] = 0;
            self.mx[x] = 0;
            self.my[x] = 0;
            self.fx[x] = 0;
            self.fy[x] = 0;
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
                if v > 0 {
                    self.gotoxy(xl, yl);
                    self.draw_object(v);
                }
            }
        }
    }

    /// `if random(n)=0 then begin col(15,7);write(Chance)end else ...`
    fn chance_or(&mut self, odds: i32) -> bool {
        if self.random(odds) == 0 {
            self.col(15, 7);
            self.wc(CHANCE);
            true
        } else {
            false
        }
    }

    /// One cell of Display_Playfield's case.
    fn draw_object(&mut self, v: i32) {
        match v {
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
                self.col(6, 7);
                self.wc(BLOCK);
            }
            5 => {
                self.col(15, 7);
                self.wc(WHIP);
            }
            6 => {
                self.bak(7, 7);
                self.col(16, 16);
                self.wc(STAIRS);
                self.bak(0, 0);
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
                self.col(self.gem_color, 7);
                self.wc(GEM);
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
                if !self.chance_or(120) {
                    self.col(7, 7);
                    self.wc(TRAP);
                }
            }
            17 => {
                self.col(9, 0);
                self.bak(1, 7);
                self.wc(RIVER);
                self.bak(0, 0);
            }
            18 => {
                if !self.chance_or(15) {
                    self.col(15, 7);
                    self.bak(0, 0);
                    self.wc(POWER);
                }
            }
            19 => {
                self.col(6, 0);
                self.bak(2, 7);
                self.wc(FOREST);
                self.bak(0, 0);
            }
            20 => {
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
                self.col(15, 15);
                self.wc(CROWN);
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
            29..=33 => {} // IBlock, IWall, IDoor, Stop, Trap2
            34 => {
                self.col(12, 7);
                self.wc(ZAP);
            }
            35 => {
                self.col(15, 7);
                self.wc(CHANCE);
            }
            36 => {
                self.col(30, 31);
                self.wc(GENERATOR);
            }
            37 => {} // Trap3
            38 => {
                self.col(6, 7);
                self.wc(MBLOCK);
            }
            39 => {} // Trap4
            40 => {
                // Player: the Pascal draws Stairs here
                self.bak(7, 7);
                self.col(16, 16);
                self.wc(STAIRS);
                self.bak(0, 0);
            }
            41 => {} // ShowGems
            42 => {
                self.col(9, 7);
                self.wc(TABLET);
            }
            43 => {
                self.col(6, 7);
                self.wc(ZBLOCK);
            }
            44 => {} // BlockSpell
            45 => {
                self.col(15, 7);
                self.wc(CHANCE);
            }
            46 => {
                self.col(31, 23);
                self.wc(STATUE);
            }
            48 => {
                self.col(14, 7);
                self.write("K");
            }
            49 => {
                self.col(14, 7);
                self.write("R");
            }
            50 => {
                self.col(14, 7);
                self.write("O");
            }
            51 => {
                self.col(14, 7);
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
            55..=57 => {} // CWall1..3
            58..=60 => {
                self.col(11, 7);
                self.wc(OSPELL1);
            }
            61..=63 => {} // CSpell1..3
            64 => {
                self.col(7, 7);
                self.wc(GBLOCK);
            }
            47 => {
                // WallVanish
                self.chance_or(20);
            }
            _ => {
                // LETTERS
                self.col(15, 0);
                self.bak(6, 7);
                self.wc((v as u8).to_ascii_uppercase());
                self.bak(0, 0);
            }
        }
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
            // key must be an alpha character
            log::debug!("key: {:?}", key as char);
            match key {
                // The Pascal leaves GetKey unset for ( and ) outside the
                // secret mode; here it is 0, no key.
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
                119 | 87 => 87,  // Whip
                116 | 84 => 84,  // Teleport
                112 | 80 => 80,  // Pause
                113 | 81 => 81,  // Quit
                115 | 83 => 83,  // Save
                114 | 82 => 82,  // Restore
                117 | 85 => 171, // U-NW
                105 | 73 => 172, // I-North
                111 | 79 => 173, // O-NE
                106 | 74 => 175, // J-West
                107 | 75 => 177, // K-East
                110 | 78 => 179, // N-SW
                109 | 77 => 180, // M-South
                44 => 181,       // ,-SE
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

    /// `for i:=n downto 20 do sound(random(i))`
    pub(crate) fn noise_down(&mut self, n: i32) {
        let mut i = n;
        while i >= 20 {
            let r = self.random(i);
            self.sound(r);
            i -= 1;
        }
    }

    /// `ord(FastPC)*a+ord(not FastPC)*b`
    pub(crate) fn fs(&self, a: i32, b: i32) -> i32 {
        if self.fast_pc { a } else { b }
    }

    /// The whip at one cell around the player.
    pub(crate) fn hit(&mut self, x: i32, y: i32, ch: u8) {
        let mut thing = self.pf(x, y);
        self.bak(0, 0);
        let n = self.fs(150, 45);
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
            4 | 19 | 20 => {
                let mut i = self.whip_power;
                if thing == 19 {
                    i = 8;
                }
                // Thing now holds the character: Block, Forest or Tree
                thing = match thing {
                    4 => BLOCK,
                    19 => FOREST,
                    _ => TREE,
                } as i32;
                if self.random(7) < i {
                    self.write(" ");
                    self.set_pf(x, y, 0);
                    let n = self.fs(5700, 3300);
                    self.noise_down(n);
                    self.sound(90);
                } else {
                    self.sound(130);
                    self.delay(25);
                    self.sound(90);
                    self.col(6, 7);
                    let leafy = thing == FOREST as i32 || thing == TREE as i32;
                    if leafy {
                        self.col(6, 0);
                        self.bak(2, 7);
                    }
                    self.wc(thing as u8);
                    if leafy {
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
                    let n = self.fs(5700, 3300);
                    self.noise_down(n);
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
                self.col(15, 15);
                self.wc(CROWN);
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
            28..=31 | 33 | 37 | 39 | 41 | 44 => {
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
            47 | 55..=57 | 61..=63 => self.write(" "),
            46 => {
                let n = self.fs(5700, 3300);
                self.noise_down(n);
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
            38 | 43 | 64 => {
                if self.random(7) < self.whip_power {
                    self.write(" ");
                    self.set_pf(x, y, NULL);
                    let n = self.fs(5700, 3300);
                    self.noise_down(n);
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
                self.set_pf(x, y, NULL);
                self.write(" ");
                let n = self.fs(2500, 1500);
                self.noise_down(n);
                self.sound(90);
            }
        }
    }
}

/// Turbo Pascal's `Val` into an integer: 0 when the text is not a number.
fn val(s: &[u8]) -> i32 {
    if s.is_empty() || !s.iter().all(|c| c.is_ascii_digit()) {
        return 0;
    }
    std::str::from_utf8(s).ok().and_then(|t| t.parse().ok()).unwrap_or(0)
}

const INSTRUCTIONS1: &[&str] = &[
    "   Return to Kroz is a game of exploration and survival.  Your journey will",
    " take you through 20 very dangerous chambers, each riddled with diabolical",
    " traps and hideous creatures.   Hidden in the deepest dungeon lies the",
    " priceless Crown of Kroz--your quest. Use the cursor pad to move 8 directions.",
    "   The chambers contain dozens of treasures, spells, traps and other unknowns.",
    " Touching an object for the first time will reveal a little of its identity,",
    " but it will be left to you to decide how best to use it--or avoid it.",
    "   When a creature touches you it will vanish, taking with it a few of your",
    " gems that you have collected. If you have no gems then the creature will",
    " instead take your life!  Whips can be used to kill nearby creatures, but",
    " they're better used to smash through \"crumbled walls\" and other terrain.",
    "   PCjr players can use",
    " the alternate cursor                 U I O      ( NW N NE )",
    " pad instead of the cursor             J K       (   W E   )",
    " keys to move your man, and           N M ,      ( SW S SE )",
    " the four normal cursor keys.",
    "   It's a good idea to save your game at every new level, therefore, if you die",
    " you can easily restore the game at that level and try again.",
    "   Registered users can request a \"Hidden Tricks and Hints\" sheet if needed.",
];

const INSTRUCTIONS2: &[&str] = &[
    "   Return to Kroz will present you with many challenges.  You will venture deep",
    " underground and probably not make it out alive!",
    "",
    " Hints:  ■ Use your player to touch each new object to find out about it.  When",
    "           you first touch an object a message appears at the bottom of the",
    "           screen that describes it.",
    "       ■■> Don't forget to use the Home, End, PgUp, and PgDn keys to move your",
    "           on-screen character diagonally (along with the marked cursor keys).",
    "         ■ Collect keys to unlock doors, which usually block the stairs going.",
    "         ■ The faster monsters are the most dangerous to touch--they will knock",
    "           off three of your valuable gems.  The slowest creatures only take a",
    "           single gem from you, and the medium speed monsters take two.",
    "         ■ Nearly every new level presents you with new objects to discover.",
    "",
    "   To prove to you that this game CAN be completed, let me say (or brag) that I",
    " have finished this game on the \"Advanced\" skill level, with over 120 gems and",
    " 60 whips left to spare.  On the \"Novice\" level I can play and win one handed!",
    "   There's many secret tricks in this game that can help you (even on Level 1)",
    " but even without these hidden maneuvers you can complete Return to Kroz.",
];

const MARKETING: &[&str] = &[
    "   Return to Kroz is a user-supported game.  This means that the creator of",
    " this program relies on the appreciation of honest players to pay the game's",
    " minimal registration fee--$7.50.",
    "   Payment of this fee entitles you to all the free help and hints you might",
    " need to enjoy the game.  All letters from registered users are answered",
    " within two days.  (Try to get this kind of support from commercial games!)",
    "   Also, players can order the other Kroz sequels ONLY if this first",
    " registration fee is paid.  ($7.50 each or $20 for all three games.)",
    "   Everyone who orders (or registers) all three of the Super Kroz Trilogy also",
    " get a \"Hints, Tricks and Scoring Secrets\" guide, and \"The Domain of Kroz\" map.",
    "   A single Kroz games takes nearly six months to create, or, over 200 hours!",
    " I can't afford to devote this much time without receiving something in return.",
    " That is why I ask for this small fee, which is only necessary if you enjoy",
    " this game.  In other words, try before you buy.",
    "   Even if you buy this game from a public domain or shareware library, I don't",
    " receive any of that money.  You're simply paying for \"storage, distribution,",
    " disk, and handling\".",
    "",
    "   -- Scott Miller, President, Apogee Software Productions",
];

const STORY: &[&str] = &[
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
    "   One of my objects was to create a game that wasn't all fast paced action,",
    " but also included strategy and puzzle solving.  Kingdom of Kroz was entered",
    " in a national programming contest in 1988 and took top honors in the game",
    " category, and number two overall (beat out by a spreadsheet program).",
    "   The latest Kroz Trilogy has been greatly re-designed and re-programmed, but",
    " the familiar appearance has been mostly maintained.  You will discover new",
    " dangers, creatures and objects in your adventures below.  Good luck...",
    "   The latest Kroz game, The Lost Adventures of Kroz, came about as a direct",
    " result of players requesting more, more, more Kroz!  So I delivered the goods.",
];

const ORIGINAL: &[&str] = &[
    "   The original three Kroz games were such a tremendous success that I was",
    " obliged to make this second, and probably final trilogy.  The first three",
    " Kroz games are:   ■ Kingdom of Kroz  ■ Caverns of Kroz  ■ Dungeons of Kroz.",
    " All three are still available and are constantly being updated and improved.",
    "   The original Kroz Trilogy games can be purchased for $7.50 each, or all 3",
    " for $15 (these prices include postage, disks, and handling).",
    "   Only Kingdom of Kroz can be placed in a shareware library for distribution,",
    " and the other two can only be ordered from Apogee Software Productions.",
    "   To purchase these games please make checks payable to Apogee Software, and",
    " mail to:  4206 Mayflower ∙ Garland, TX 75043.  Call 214/240-0614 for info.",
    " This address will always be valid, but you can call to verify if you need to.",
    "   These Kroz games feature a total of 95 new, unique levels.  Kingdom of Kroz",
    " took the title of \"Best Game\" in a 1988 national programming competition.",
    "   All Kroz games work on all monitors, either graphics or monochrome systems.",
    " Plus, they only rely on keyboard control, and have slow-down routines that",
    " permit them to function correctly on any speed IBM PC compatible computer.",
    "   ASP also sells an \"Adventure FUN-PAK\", that contains four games that are",
    " similar to the Kroz games in style.  This FUN-PAK (there's also a \"Puzzle",
    " FUN-PAK\" avalaible) is sold for $10, which includes shipping.  Thank you.",
];
