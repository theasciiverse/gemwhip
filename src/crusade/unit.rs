//! CRUSADE.LEV, the unit Crusade: the shared procedures (keys, cursor,
//! sounds, colours, the border and sign-off),
//! Define_Levels and Convert_Format. The level procedures themselves are
//! run from the source (`run_statements`).

use super::*;

impl Crusade {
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

    pub(crate) fn bor(&mut self, n: i32) {
        if self.color {
            self.d.border(n);
        }
    }

    pub(crate) fn sign_off(&mut self) -> ! {
        self.clear_keys();
        self.col(7, 7);
        self.bor(0);
        self.bak(0, 0);
        self.d.clrscr();
        self.gotoxy(28, 1);
        self.write("GEMWHIP: THE FINAL CRUSADE");
        self.gotoxy(26, 2);
        self.writeln("An Apogee Software Production");
        self.cur(1);
        self.clear_keys();
        log::info!("signed off");
        std::panic::panic_any(Halt);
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

    /// Levels 1,3,5,7,9,11,13,15,17,19,20 to 25 are pre-defined; the even
    /// ones up to 18 are random, from these rows of numbers.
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
                // copy(FP[YLoop], XLoop, 1): past the end of a short row
                // the Pascal reads a stray byte; a space here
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
                    other => other as i32,
                };
                self.set_pf(x, y, v);
            }
        }
    }
}
