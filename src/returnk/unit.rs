//! RETURN.LEV's unit Return: the shared sounds, the colour helpers, the
//! sign-off and registration screens, gem colours, Define_Levels and
//! Convert_Format. (The level procedures themselves are run from the
//! Pascal source.)

use super::*;

impl Return {
    pub(crate) fn clear_keys(&mut self) {
        while self.keypressed() {
            self.ch = self.read_kbd();
        }
    }

    /// Cur: 1 underline, 2 solid block, 3 invisible (through the BIOS).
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

    /// The border colour, on a colour screen only.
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
        self.gotoxy(33, 1);
        self.write("RETURN TO KROZ");
        self.gotoxy(26, 2);
        self.writeln("An Apogee Software Production");
        self.d.writeln();
        self.writeln("Other new games available from Scott Miller:");
        self.d.writeln();
        self.writeln("* SUPERNOVA -- An epic adventure, with 16 colors, graphics and sound effects.");
        self.writeln("     Spans an entire galaxy.  Game takes up an entire disk!  ($10)");
        self.d.writeln();
        self.writeln("* BEYOND THE TITANIC -- A fantastic adventure of exploration and survival.");
        self.writeln("     What really happened?  Sound effects and 16 color screens.  ($8)");
        self.d.writeln();
        self.writeln("* TREK TRIVIA -- VOLUMES 1 through 10 -  Each volume has 100 Star Trek trivia");
        self.writeln("     questions, and is played like a game.  16-colors and sound effects, too.");
        self.writeln("     $4 per volume (plus $2 per order for postage and disks), order all 10");
        self.writeln("     volumes and pay only $30, a $12 savings!");
        self.d.writeln();
        self.writeln("* Five more Kroz games!  KINGDOM OF KROZ, CAVERNS OF KROZ, DUNGEONS OF KROZ,");
        self.writeln("     TEMPLE OF KROZ and THE LAST CRUSADE OF KROZ.  Each $7.50, or order all");
        self.writeln("     six for $35!  This is the most popular game series in shareware.");
        self.d.writeln();
        self.writeln("* THE LOST ADVENTURES OF KROZ -- 75 all-new levels packed with new features.");
        self.writeln("     The ultimate Kroz game with unique twists.  ($20 + $2 Shipping & Disk)");
        self.cur(1);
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
        self.gotoxy(24, 1);
        self.writeln("RETURN TO KROZ ─ HOW TO REGISTER");
        self.gotoxy(1, 2);
        for _ in 1..=80 {
            self.write("─");
        }
        self.gotoxy(1, 3);
        self.col(7, 7);
        self.writeln("  This is Volume I of the Super Kroz Trilogy.  Return to Kroz is a shareware");
        self.writeln("game, which means it is user supported.  If you enjoy this game you are asked");
        self.writeln("by the author to please send an appreciation check of $7.50 to Apogee Software.");
        self.writeln("This minimal amount will help compensate the many months of work that went into");
        self.writeln("the creation of this game.");
        self.writeln("  Also, this registration fee will allow you to order the two non-shareware");
        self.write("sequels:  ");
        self.col(15, 9);
        self.write("Temple of Kroz");
        self.col(7, 7);
        self.write(" (Volume II) and ");
        self.col(15, 9);
        self.write("The Last Crusade of Kroz");
        self.col(7, 7);
        self.writeln(" (Volume III).");
        self.writeln("Each sequel can be ordered for $7.50 each, or all three for $20.  Registered");
        self.writeln("players will also get a secret code that makes this game easier to complete,");
        self.writeln("plus a \"Hints, Tricks and Scoring Secrets\" guide and \"The Domain of Kroz\" map.");
        self.writeln("  The three original Kroz games are also available and have been updated with");
        self.write("improved features.  All three of the original Kroz games (");
        self.col(15, 9);
        self.write("Kingdom of Kroz");
        self.col(7, 7);
        self.writeln(",");
        self.col(15, 9);
        self.write("Caverns of Kroz");
        self.col(7, 7);
        self.write(", ");
        self.col(15, 9);
        self.write("Dungeons of Kroz");
        self.col(7, 7);
        self.writeln(") are $7.50 each or $15 for all three. Kingdom");
        self.writeln("of Kroz recently won \"Best Game\" in a national contest.  These first three");
        self.writeln("Kroz games feature 95 new levels to explore.");
        self.d.writeln();
        self.write("Please make checks payable to:");
        self.col(14, 7);
        self.writeln("   Apogee Software    (phone: 214/240-0614)");
        self.gotoxy(31, 20);
        self.writeln("   4206 Mayflower");
        self.gotoxy(31, 21);
        self.writeln("   Garland, TX 75043");
        self.d.writeln();
        self.col(7, 7);
        self.writeln("Thank you and enjoy the game.  -- Scott Miller (author)");
        if wait {
            self.delay(3333);
        }
        let r = self.random(6);
        self.bak(r + 1, 7);
        self.gotoxy(1, 25);
        self.d.insline();
        self.gotoxy(27, 25);
        self.col(16, 16);
        self.write("Press any key to continue.");
        let mut x = 70;
        while x >= 10 {
            for y in 2..=12 {
                self.sound(x * y);
                self.delay(1);
            }
            x -= 1;
        }
        self.nosound();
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

    /// Levels 1,3,5,7,9,11,13,15,17,19,20 are pre-defined; the DF rows of
    /// the others are run from the source.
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
        for x in 1..=66 {
            for y in 1..=25 {
                self.set_pf(x, y, 0);
            }
        }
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
        for yl in 1..=YSIZE {
            for xl in 1..=XSIZE {
                // every FP row of RETURN.LEV is 64 characters long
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
                    other => other as i32,
                };
                self.set_pf(x, y, v);
            }
        }
    }
}
