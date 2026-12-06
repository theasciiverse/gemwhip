//! LOST1.LEV: the shared procedures (sounds, the border, the side panel,
//! sign-off and order screens, high scores, death, Convert_Format, Go and
//! the end of the game).

use super::*;
use crate::dos::Halt;

impl Lost {
    pub(crate) fn make_floor(&mut self, tile: u8, a: i32, b: i32, c: i32, d: i32) {
        self.tile = tile;
        self.cf1 = a;
        self.cf2 = b;
        self.bf1 = c;
        self.bf2 = d;
        self.floor_pattern = true;
    }

    pub(crate) fn print_num(&mut self, ypos: i32, num: i64) {
        self.gotoxy(70, ypos);
        self.write("       ");
        let mut s = num.to_string();
        if ypos == 2 && self.score > 0 {
            s.push('0');
        }
        if ypos == 11 && (3..=9).contains(&self.whip_power) {
            s.push('+');
            s.push_str(&(self.whip_power - 2).to_string());
        }
        self.gotoxy(73 - s.len() as i32 / 2, ypos);
        self.write(&s);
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
            self.wc(178);
        }
        self.bak(0, 0);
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

    pub(crate) fn clear_keys(&mut self) {
        while self.keypressed() {
            self.ch = self.read_kbd();
        }
    }

    pub(crate) fn cur(&mut self, n: i32) {
        self.d.cursor(n);
    }

    pub(crate) fn foot_step(&mut self) {
        let n = if self.fast_pc { 50 } else { 23 };
        for _ in 1..=n {
            let r = self.random(550);
            self.sound(r + 350);
        }
        self.nosound();
        self.delay(120);
        let n = if self.fast_pc { 60 } else { 30 };
        for _ in 1..=n {
            let r = self.random(50);
            self.sound(r + 150);
        }
        self.nosound();
    }

    pub(crate) fn grab_sound(&mut self) {
        let n = if self.fast_pc { 160 } else { 65 };
        for _ in 1..=n {
            let r = self.random(1000);
            self.sound(r + 1000);
        }
        self.nosound();
    }

    pub(crate) fn block_sound(&mut self) {
        let mut x = 60;
        while x >= 30 {
            self.sound(x);
            self.delay(1 + self.fast_pc as i32 * 2);
            x -= 1;
        }
        self.nosound();
    }

    pub(crate) fn none_sound(&mut self) {
        for _ in 1..=5 {
            self.sound(400);
            self.delay(10);
            self.nosound();
            self.delay(10);
            self.sound(700);
            self.delay(10);
            self.nosound();
            self.delay(10);
        }
    }

    pub(crate) fn static_(&mut self) {
        for _ in 1..=15 {
            let r = self.random(16);
            self.bor(r);
        }
        self.bor(4);
        for _ in 1..=33 {
            match self.random(2) {
                0 => {
                    let n = self.random(60) + 10;
                    for _ in 1..=n {
                        let r = self.random(4000);
                        self.sound(r + 3000);
                    }
                }
                _ => {
                    self.nosound();
                    let r = self.random(30);
                    self.delay(r);
                }
            }
        }
        self.nosound();
    }

    pub(crate) fn bor(&mut self, n: i32) {
        if self.color {
            self.d.border(n);
        }
    }

    pub(crate) fn sign_off(&mut self) -> ! {
        self.shareware(false);
        self.clear_keys();
        self.col(7, 7);
        self.bor(0);
        self.bak(0, 0);
        self.d.clrscr();
        self.gotoxy(27, 2);
        self.write("THE LOST ADVENTURES OF KROZ");
        self.gotoxy(26, 3);
        self.writeln("An Apogee Software Production");
        self.d.writeln();
        self.writeln("Other new games available from Scott Miller:");
        self.d.writeln();
        self.col(15, 15);
        self.writeln("■ Six more Kroz games!  KINGDOM OF KROZ, CAVERNS OF KROZ, DUNGEONS OF KROZ,");
        self.writeln("     RETURN TO KROZ, TEMPLE OF KROZ and THE FINAL CRUSADE OF KROZ.");
        self.writeln("     Each volume is just $7.50, or order all six for $35! (155 new levels!)");
        self.d.writeln();
        self.col(7, 7);
        self.writeln("■ SUPERNOVA - Explore a galaxy and save a planet from an exploding star!");
        self.writeln("     An epic adventure rated by Shareware Magazine as one of the best games");
        self.writeln("     ever!  Highly advanced game has graphics, sound effects galore, clue");
        self.writeln("     command, and dozens of unique features. ($10)");
        self.d.writeln();
        self.writeln("■ BEYOND THE TITANIC - A fantastic adventure of exploration and survival.");
        self.writeln("     What really happened?  Sound effects and 16 color screens.  ($8)");
        self.d.writeln();
        self.writeln("■ WORD WHIZ - New game that challenges your knowledge of the English");
        self.writeln("     language.  Fun to play, yet very education, too.  ($5)");
        self.d.writeln();
        self.writeln("■ Call for availability:  THE UNDERGROUND EMPIRE OF KROZ");
        self.cur(2);
        self.clear_keys();
        log::info!("signed off");
        std::panic::panic_any(Halt);
    }

    pub(crate) fn shareware(&mut self, wait: bool) {
        self.bak(1, 0);
        self.bor(1);
        self.d.clrscr();
        self.cur(3);
        self.col(15, 15);
        self.gotoxy(18, 1);
        self.writeln("THE LOST ADVENTURES OF KROZ ─ HOW TO REGISTER");
        self.gotoxy(1, 2);
        for _ in 1..=80 {
            self.write("─");
        }
        self.gotoxy(1, 3);
        self.col(7, 7);
        self.writeln("  This is not a shareware game, but it is user-supported.  If you enjoy this");
        self.writeln("game you are asked by the author to please send a registration check in the");
        self.writeln("amount of $20 to Apogee Software.");
        self.writeln("  This registration fee will qualify you to order any of the other Kroz");
        self.writeln("volumes available:");
        self.d.writeln();
        self.col(15, 7);
        self.writeln("  ■ Caverns of Kroz  - the first discovery of Kroz");
        self.writeln("  ■ Dungeons of Kroz - the dark side of Kroz, fast-paced action");
        self.writeln("  ■ Kingdom of Kroz  - the national contest winner (\"Best Game\" in 1988)");
        self.writeln("  ■ Return to Kroz   - the discovery of entirely new underground chambers");
        self.writeln("  ■ Temple of Kroz   - the bizarre side of Kroz, nothing is what it seems");
        self.writeln("  ■ The Final Crusade of Kroz - the surprising finish?");
        self.d.writeln();
        self.col(7, 7);
        self.writeln("Each game is priced $7.50 each, any three for $20, or all six for only $35.");
        self.writeln("You'll also get a secret code that makes this game easier to complete,");
        self.writeln("plus a \"Hints, Tricks and Scoring Secrets\" guide and \"The Domain of Kroz\" map.");
        self.d.writeln();
        self.col(7, 7);
        self.write("Please make checks payable to:");
        self.col(14, 7);
        self.writeln("   Apogee Software    (phone: 214/240-0614)");
        self.gotoxy(31, 21);
        self.writeln("   4206 Mayflower");
        self.gotoxy(31, 22);
        self.writeln("   Garland, TX 75043");
        self.d.writeln();
        self.col(7, 7);
        self.write("Thank you and enjoy the game.  -- Scott Miller");
        if wait {
            self.delay(0);
        }
        let r = self.random(6);
        self.bak(r + 1, 7);
        self.gotoxy(1, 25);
        self.d.insline();
        self.gotoxy(27, 25);
        self.col(16, 16);
        self.write("Press any key to continue.");
        self.clear_keys();
        loop {
            self.random(32767);
            if self.keypressed() {
                break;
            }
        }
        self.clear_keys();
        self.bak(0, 0);
        self.bor(4);
        self.d.clrscr();
        self.cur(3);
    }

    pub(crate) fn new_gem_color(&mut self) {
        loop {
            self.gem_color = self.random(15) + 1;
            if !self.color {
                self.gem_color = 7;
            }
            if self.gem_color != 8 {
                break;
            }
        }
        loop {
            self.art_color = self.random(15) + 1;
            if self.art_color != 8 && self.art_color != self.gem_color {
                break;
            }
        }
        if !self.color {
            self.art_color = 7;
        }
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

    pub(crate) fn add_score(&mut self, what: i32) {
        let level = self.level as i64;
        match what {
            1..=3 => self.score += what as i64,
            4 | 14 => {
                if self.score > 2 {
                    self.score -= 2
                }
            }
            5 => self.score += 1,
            6 => self.score += level,
            7 => self.score += 5,
            9 => self.score += 1,
            10 => self.score += 10,
            11 => self.score += 1,
            15 => self.score += 2,
            16 => {
                if self.score > 5 {
                    self.score -= 5
                }
            }
            22 => self.score += 25,
            20 => {
                if self.score > level {
                    self.score -= level / 2
                }
            }
            27 => self.score += 50,
            35 => self.score += level * 2,
            36 => self.score += 50,
            38 => self.score += 1,
            _ => {}
        }
        self.update_info();
    }

    pub(crate) fn won(&mut self) {
        self.border();
        self.clear_keys();
        self.col(16, 31);
        self.bak(self.bb, 0);
        self.print(6, 1, "YOUR QUEST FOR THE ANCIENT TOME OF KROZ WAS SUCCESSFUL!!");
        self.bak(0, 0);
        self.high_score(false);
    }

    fn load_high_scores(&mut self) {
        let parsed = self.d.files.read("LOST.HS").and_then(|b| {
            let text = String::from_utf8(b).ok()?;
            let list: Vec<HsEntry> = text
                .lines()
                .filter_map(|l| {
                    let mut p = l.splitn(3, '\t');
                    let score = p.next()?.parse().ok()?;
                    let level = p.next()?.parse().ok()?;
                    let name = p.next().unwrap_or("").to_string();
                    Some(HsEntry {
                        name,
                        high_score: score,
                        high_level: level,
                    })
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
                        1 => ("Scott Miller", 26991, 31),
                        2 => ("Mom Miller", 21862, 27),
                        3 => ("J. T. Kirk", 12028, 20),
                        4 => ("Clifton Karnes", 8936, 14),
                        5 => ("Indy Jones", 90, 1),
                        _ => ("Lost Adventurer", 0, 0),
                    };
                    self.hs_list[x] = HsEntry {
                        name: name.to_string(),
                        high_score: s,
                        high_level: l,
                    };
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
        self.d.files.write("LOST.HS", text.as_bytes());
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
        self.gotoxy(21, 3);
        self.write("THE LOST ADVENTURES OF KROZ");
        self.col(11, 7);
        self.gotoxy(16, 5);
        self.write("NAME");
        self.gotoxy(34, 5);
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
            self.write_hs_num(e.high_score);
            if e.high_score > 0 {
                self.write("0");
            }
            self.gotoxy(50, x as i32 + 6);
            self.write_hs_num(e.high_level);
        }
        self.clear_keys();
        if place < 16 {
            self.bak(4, 7);
            self.gotoxy(16, place as i32 + 6);
            self.write("               ");
            self.col(4, 0);
            self.bak(7, 7);
            self.gotoxy(16, 23);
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
        self.gotoxy(16, 23);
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
                self.writeln("You've completed THE LOST ADVENTURES OF KROZ!");
            } else {
                self.gotoxy(17, 2);
                self.writeln("THE LOST ADVENTURES OF KROZ");
            }
            self.sign_off();
        }
    }

    /// `write(HighScore)` of a longint.
    fn write_hs_num(&mut self, n: i64) {
        self.d.write_num(n);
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

    pub(crate) fn define_levels(&mut self) {
        let body = self.source.get("define_levels").cloned().expect("Define_Levels");
        self.run_statements(&body);
    }

    pub(crate) fn convert_format(&mut self) {
        self.s_num = NULL;
        self.m_num = NULL;
        self.f_num = NULL;
        self.b_num = NULL;
        self.gen_num = NULL;
        self.t[9] = -1;
        self.lava_flow = false;
        self.tree_rate = 0;
        self.grav_counter = 0;
        self.grav_on = false;
        for x in 1..=66 {
            for y in 1..=25 {
                self.set_pf(x, y, 0);
            }
        }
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
        for yl in 1..=YSIZE {
            for xl in 1..=XSIZE {
                let c = self.fp[yl as usize].get(xl as usize - 1).copied().unwrap_or(b' ');
                let (x, y) = (xl + 1, yl + 1);
                let v: i32 = match c {
                    b' ' => NULL,
                    b'1' => {
                        self.s_num += 1;
                        self.sx[self.s_num as usize] = x;
                        self.sy[self.s_num as usize] = y;
                        1
                    }
                    b'2' => {
                        self.m_num += 1;
                        self.mx[self.m_num as usize] = x;
                        self.my[self.m_num as usize] = y;
                        2
                    }
                    b'3' => {
                        self.f_num += 1;
                        self.fx[self.f_num as usize] = x;
                        self.fy[self.f_num as usize] = y;
                        3
                    }
                    b'X' => 4,
                    b'W' => 5,
                    b'L' => 6,
                    b'C' => 7,
                    b'S' => 8,
                    b'+' => 9,
                    b'I' => 10,
                    b'T' => 11,
                    b'K' => 12,
                    b'D' => 13,
                    b'#' => 14,
                    b'F' => 15,
                    b'.' => 16,
                    b'R' => 17,
                    b'Q' => 18,
                    b'/' => 19,
                    b'\\' => 20,
                    b'B' => 21,
                    b'V' => 22,
                    b'=' => 23,
                    b'A' => 24,
                    b'U' => 25,
                    b'Z' => 26,
                    b'*' => 27,
                    b'E' => 28,
                    b';' => 29,
                    b':' => 30,
                    b'`' => 31,
                    b'-' => 32,
                    b'@' => 33,
                    b'%' => 34,
                    b']' => 35,
                    b'G' => {
                        self.gen_num += 1;
                        36
                    }
                    b'(' => 37,
                    b'M' => {
                        self.b_num += 1;
                        self.bx[self.b_num as usize] = x;
                        self.by[self.b_num as usize] = y;
                        38
                    }
                    b')' => 39,
                    b'P' => {
                        self.px = x;
                        self.py = y;
                        40
                    }
                    b'&' => 41,
                    b'!' => 42,
                    b'O' => 43,
                    b'H' => 44,
                    b'?' => 45,
                    b'>' => {
                        self.t[9] = 32000;
                        46
                    }
                    b'N' => 47,
                    b'<' => 48,
                    b'[' => 49,
                    b'|' => 50,
                    b'"' => 51,
                    b'4' => 52,
                    b'5' => 53,
                    b'6' => 54,
                    b'7' => 55,
                    b'8' => 56,
                    b'9' => 57,
                    241 => 58, // ±
                    242 => 59, // ≥
                    243 => 60, // ≤
                    244 => 61, // ⌠
                    245 => 62, // ⌡
                    246 => 63, // ÷
                    b'Y' => 64,
                    b'0' => 65,
                    b'~' => 66,
                    b'$' => 67,
                    145 => 68, // æ
                    146 => 69, // Æ
                    147 => 70, // ô
                    148 => 71, // ö
                    149 => 72, // ò
                    150 => 73, // û
                    151 => 74, // ù
                    179 => 75, // │
                    185 => 76, // ╣
                    186 => 77, // ║
                    187 => 78, // ╗
                    188 => 79, // ╝
                    189 => 80, // ╜
                    131 => 81, // â
                    180 => 180, // ┤
                    181 => 181, // ╡
                    182 => 182, // ╢
                    183 => 183, // ╖
                    184 => 184, // ╕
                    224..=231 => c as i32, // α ß Γ π Σ σ µ τ
                    175 => 82, // »
                    174 => 83, // «
                    252 => 252, // ⁿ
                    other => other as i32,
                };
                self.set_pf(x, y, v);
            }
        }
    }

    pub(crate) fn go(&mut self, xway: i32, yway: i32, human: bool) {
        if self.sideways && yway == -1 && !self.one_move && self.replacement != 75 {
            return;
        }
        let previous = self.replacement;
        let (old_x, old_y) = (self.px, self.py);
        self.set_pf(self.px, self.py, self.replacement);
        self.gotoxy(self.px, self.py);
        self.write(" ");
        self.px += xway;
        self.py += yway;
        if matches!(self.pf(self.px, self.py), 55..=57 | 75) {
            self.replacement = self.pf(self.px, self.py);
        } else {
            self.replacement = NULL;
        }
        if previous == 75 {
            self.col(7, 7);
            self.gotoxy(old_x, old_y);
            self.wc(ROPE);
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
        if !self.sideways || (self.replacement != 75 && human) {
            self.foot_step();
        }
        if self.keypressed() && human {
            self.ch = self.read_kbd();
            if self.ch == 27 {
                self.ch = self.read_kbd();
            }
        }
    }

    pub(crate) fn move_rock(&mut self, xway: i32, yway: i32) {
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
        self.gotoxy(self.rx, self.ry);
        self.col(7, 7);
        self.wc(ROCK);
        self.set_pf(self.rx, self.ry, 65);
        self.go(xway, yway, PMOVE);
        self.skip_time = 3001;
    }

    pub(crate) fn trigger_trap(&mut self, place: bool, i: i32, ch: u8) {
        let open = |v: i32| {
            matches!(v, 0 | 32 | 33 | 37 | 39 | 41 | 47 | 67..=74 | 224..=231)
        };
        let (px, py) = (self.px, self.py);
        let spots = [
            (px - 1, py - 1, px - 1 > 1 && py - 1 > 1),
            (px, py - 1, py - 1 > 1),
            (px + 1, py - 1, px + 1 < 66 && py - 1 > 1),
            (px + 1, py, px + 1 < 66),
            (px + 1, py + 1, px + 1 < 66 && py + 1 < 25),
            (px, py + 1, py + 1 < 25),
            (px - 1, py + 1, px - 1 > 1 && py + 1 < 25),
            (px - 1, py, px - 1 > 1),
        ];
        for (x, y, inside) in spots {
            if open(self.pf(x, y)) && inside {
                self.gotoxy(x, y);
                self.wc(ch);
                if place {
                    self.set_pf(x, y, i);
                }
            }
            self.delay(5);
        }
    }

    pub(crate) fn got_amulet(&mut self, xway: i32, yway: i32, human: bool) {
        self.go(xway, yway, human);
        self.grab_sound();
        let mut x = 45;
        while x >= 11 {
            let mut y = 13;
            while y >= 1 {
                self.sound(x * x * y);
                self.delay(y + 1);
                y -= 1;
            }
            x -= 1;
        }
        self.nosound();
        self.score += 2500;
        self.update_info();
        self.flash(7, 25, "You have found the Amulet of Yendor -- 25,000 points!");
        self.flash(5, 25, "(It seems that Kroz and Rogue share the same underground!)");
        self.flash(5, 25, "Your quest for the treasure of Kroz must still continue...");
    }

    pub(crate) fn end_routine(&mut self) {
        log::info!("the end routine, score {}", self.score);
        self.foot_step();
        self.delay(300);
        self.foot_step();
        self.delay(300);
        self.foot_step();
        let n = if self.fast_pc { 2650 } else { 250 };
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
        // `ord(FastPC)*9000+ord(FastPC)*2200`: the slow PC gets 0, so the
        // loop does not run there
        let mut i = if self.fast_pc { 11200 } else { 0 };
        while i >= 20 {
            let r = self.random(i);
            self.sound(r);
            i -= 1;
        }
        self.col(14, 15);
        self.bak(0, 0);
        let n = if self.fast_pc { 3500 } else { 650 };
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
        self.bak(1, 0);
        self.d.window(2, 2, 65, 24);
        self.d.clrscr();
        self.col(14, 15);
        self.gotoxy(25, 2);
        self.writeln("BACK AT YOUR HUT");
        self.gotoxy(25, 3);
        self.writeln("────────────────");
        self.d.writeln();
        self.col(15, 7);
        self.writeln("   Carefully, you place the ancient tome on your table and open");
        self.writeln(" to the first page.  You read the book intently, quickly");
        self.writeln(" deciphering the archaic writings.");
        self.writeln("   You learn of Lord Dullwit, the once powerful and benevolent");
        self.writeln(" ruler of Kroz, who sought wealth and education for his people.");
        self.writeln(" The magnificent kingdom of Kroz was once a great empire, until");
        self.writeln(" it was overthrown by an evil Wizard, who wanted the riches of");
        self.writeln(" Kroz for himself.");
        self.writeln("   Using magic beyond understanding, the Wizard trapped Lord");
        self.writeln(" Dullwit and his people in a chamber so deep in Kroz that any");
        self.writeln(" hope of escape was fruitless.");
        self.writeln("   The Wizard then built hundreds of deadly chambers that would");
        self.writeln(" stop anyone from ever rescuing the good people of Kroz.");
        self.writeln("   Once again your thoughts becomes clear:  To venture into the");
        self.writeln(" depths once more and set free the people of Kroz, in:");
        self.d.writeln();
        self.col(14, 15);
        self.writeln("                  THE UNDERGROUND EMPIRE OF KROZ");
        self.col(15, 7);
        self.write("               (Coming in 1991 -- call for details)");
        self.clear_keys();
        self.d.window(1, 1, 80, 25);
        self.bak(0, 0);
        self.flash(21, 25, "Press any key, Adventurer.");
        self.won();
    }
}
