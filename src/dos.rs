//! The PC the Gemwhip games were written for, as much of it as they use:
//! Turbo Pascal's CRT unit on an 80x25 colour text screen, the Turbo3
//! unit's `Kbd`, the BIOS keyboard buffer, the PC speaker, `Delay`, and
//! Turbo Pascal's `Random`.
//!
//! The games are translated line for line, so they run on their own
//! thread and call these the way the Pascal called the CRT unit: they
//! write to the screen, wait for keys and play tones as they go. The
//! terminal side (`front.rs`) draws the screen and feeds the keyboard.
//!
//! **Time.** The original games run as fast as the PC lets them: monsters
//! move every so many turns of a busy loop, and many effects are loops of
//! `Sound` calls with no delay at all, so they last as long as the PC took
//! to run them. Each game asks at the start whether the PC is slow (an XT)
//! or fast (an AT or a 386) and sets its timings to suit. Here every CRT
//! call costs the time it took on such a PC (the table in [`Machine`]), a
//! virtual clock adds it up, and the game thread sleeps whenever the clock
//! runs ahead of real time. `Delay` is exact, as Turbo Pascal's is.

use crate::cp437;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const COLS: usize = 80;
pub const ROWS: usize = 25;

/// How long things took on the PC being modelled, in microseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Machine {
    pub name: &'static str,
    /// `KeyPressed` (a BIOS call).
    pub key: u32,
    /// One `Write` call, plus `per_char` for each character.
    pub write: u32,
    pub per_char: u32,
    pub gotoxy: u32,
    pub color: u32,
    pub sound: u32,
    pub random: u32,
    /// The rest of one turn of a game's main loop.
    pub loop_turn: u32,
}

/// An IBM PC XT, 4.77 MHz: the games' "Slow PC". A main loop turn takes
/// about 125 microseconds, so the games' clock ticks every 100 ms.
pub const XT: Machine = Machine {
    name: "slow",
    key: 55,
    write: 80,
    per_char: 6,
    gotoxy: 30,
    color: 5,
    sound: 25,
    random: 20,
    loop_turn: 15,
};

/// An 80386 at 20 MHz, the PC Scott Miller wrote the games on: the
/// "Fast PC". A main loop turn takes about 25 microseconds, a clock tick
/// about 24 ms.
pub const AT386: Machine = Machine {
    name: "fast",
    key: 11,
    write: 15,
    per_char: 1,
    gotoxy: 5,
    color: 1,
    sound: 4,
    random: 2,
    loop_turn: 3,
};

/// What the terminal shows: the text screen, the border (overscan) colour
/// and the cursor.
#[derive(Clone)]
pub struct Screen {
    /// (character, attribute) for each of the 80x25 cells.
    pub cells: Vec<(u8, u8)>,
    pub border: u8,
    pub cursor: (usize, usize),
    /// 0 hidden, 1 underline, 2 block.
    pub cursor_shape: u8,
    /// BW80: the game was told the screen is monochrome.
    pub mono: bool,
    /// Bumped on every change, so the terminal side redraws only then.
    pub generation: u64,
}

impl Default for Screen {
    fn default() -> Screen {
        Screen {
            cells: vec![(b' ', 7); COLS * ROWS],
            border: 0,
            cursor: (0, 0),
            cursor_shape: 1,
            mono: false,
            generation: 1,
        }
    }
}

impl Screen {
    /// One row as text, for logs, tests and the screen left behind at exit.
    pub fn row_text(&self, y: usize) -> String {
        self.cells[y * COLS..(y + 1) * COLS]
            .iter()
            .map(|&(c, _)| cp437::glyph(c))
            .collect()
    }

    pub fn text(&self) -> String {
        (0..ROWS)
            .map(|y| self.row_text(y).trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// One entry of the BIOS keyboard buffer: the ASCII code (0 for an
/// extended key) and the scan code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BiosKey {
    pub ascii: u8,
    pub scan: u8,
}

impl BiosKey {
    pub fn ch(c: u8) -> BiosKey {
        BiosKey { ascii: c, scan: 0 }
    }
    pub fn ext(scan: u8) -> BiosKey {
        BiosKey { ascii: 0, scan }
    }
}

pub const UP: BiosKey = BiosKey { ascii: 0, scan: 72 };
pub const DOWN: BiosKey = BiosKey { ascii: 0, scan: 80 };
pub const LEFT: BiosKey = BiosKey { ascii: 0, scan: 75 };
pub const RIGHT: BiosKey = BiosKey { ascii: 0, scan: 77 };
pub const HOME: BiosKey = BiosKey { ascii: 0, scan: 71 };
pub const END: BiosKey = BiosKey { ascii: 0, scan: 79 };
pub const PGUP: BiosKey = BiosKey { ascii: 0, scan: 73 };
pub const PGDN: BiosKey = BiosKey { ascii: 0, scan: 81 };

/// The BIOS keyboard buffer holds 15 keys; more are dropped (with a beep
/// on the real thing).
const BIOS_BUFFER: usize = 15;

/// What the game thread and the terminal side share.
pub struct Shared {
    pub screen: Mutex<Screen>,
    keys: Mutex<VecDeque<BiosKey>>,
    /// Speaker events: (microseconds on the shared clock, frequency in Hz,
    /// 0 for silence).
    pub speaker: Mutex<VecDeque<(u64, u32)>>,
    /// Set when the player closes the game (Ctrl+C): the game thread stops
    /// at its next call.
    pub quit: AtomicBool,
    /// Whether tones are queued for the audio thread at all.
    pub sound_on: AtomicBool,
    /// Real time zero for the clock, the speaker and the audio thread.
    pub start: Instant,
}

impl Shared {
    pub fn new() -> Arc<Shared> {
        Arc::new(Shared {
            screen: Mutex::new(Screen::default()),
            keys: Mutex::new(VecDeque::new()),
            speaker: Mutex::new(VecDeque::new()),
            quit: AtomicBool::new(false),
            sound_on: AtomicBool::new(false),
            start: Instant::now(),
        })
    }

    /// A key from the terminal or a gamepad.
    pub fn push_key(&self, k: BiosKey) {
        let mut q = self.keys.lock().unwrap();
        if q.len() < BIOS_BUFFER {
            q.push_back(k);
        }
    }

    pub fn screen(&self) -> Screen {
        self.screen.lock().unwrap().clone()
    }
}

/// Thrown (as a panic payload) to end the game thread: the Pascal `Halt`,
/// or the player closing the game.
pub struct Halt;

/// A key in a test script, given when the virtual clock reaches `at`.
pub struct Scripted {
    pub at: u64,
    pub key: BiosKey,
}

/// Where the games keep their files: the state folder, or (in tests and
/// when there is none) memory.
pub enum Files {
    Dir(PathBuf),
    Memory(HashMap<String, Vec<u8>>),
}

impl Files {
    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        match self {
            Files::Dir(d) => std::fs::read(d.join(name)).ok(),
            Files::Memory(m) => m.get(name).cloned(),
        }
    }

    pub fn write(&mut self, name: &str, data: &[u8]) -> bool {
        match self {
            Files::Dir(d) => match std::fs::write(d.join(name), data) {
                Ok(()) => true,
                Err(e) => {
                    log::warn!("writing {name}: {e}");
                    false
                }
            },
            Files::Memory(m) => {
                m.insert(name.to_string(), data.to_vec());
                true
            }
        }
    }
}

/// Turbo Pascal's CRT unit and friends, as the game thread sees them.
pub struct Dos {
    pub sh: Arc<Shared>,
    /// CRT's TextAttr: foreground in bits 0-3, background 4-6, blink 7.
    pub attr: u8,
    /// The CRT window, 0-based, inclusive.
    win: (usize, usize, usize, usize),
    /// The cursor, 0-based screen coordinates.
    cx: usize,
    cy: usize,
    /// Turbo3's Kbd: the scan code still to come after an extended key's #27.
    pending_scan: Option<u8>,
    pub machine: Machine,
    /// Microseconds of PC time since the start.
    pub clock: u64,
    /// Sleep to keep the clock with real time (false in tests).
    realtime: bool,
    /// Turbo Pascal's RandSeed.
    pub rand_seed: u32,
    /// The speaker's tone now, 0 for silence.
    tone: u32,
    pub files: Files,
    /// Test keys, handed out by the clock instead of a keyboard.
    script: Option<VecDeque<Scripted>>,
    /// Called when a test game waits for a key and the script is empty.
    pub out_of_keys: bool,
    /// Clock time of the last session-log snapshot.
    pub last_snapshot: u64,
    /// Clock time the test script ran out.
    script_end: u64,
}

impl Dos {
    pub fn new(sh: Arc<Shared>, files: Files) -> Dos {
        Dos {
            sh,
            attr: 7,
            win: (0, 0, COLS - 1, ROWS - 1),
            cx: 0,
            cy: 0,
            pending_scan: None,
            machine: XT,
            clock: 0,
            realtime: true,
            rand_seed: 0,
            tone: 0,
            files,
            script: None,
            out_of_keys: false,
            last_snapshot: 0,
            script_end: 0,
        }
    }

    /// A PC for tests: no sleeping, keys from a script, files in memory.
    pub fn headless(script: Vec<Scripted>) -> Dos {
        let mut d = Dos::new(Shared::new(), Files::Memory(HashMap::new()));
        d.realtime = false;
        d.script = Some(script.into());
        d
    }

    /// Adds keys to a test script, `gap` microseconds apart from now.
    pub fn script_keys(&mut self, keys: &[BiosKey], gap: u64) {
        let mut at = self.clock;
        let s = self.script.get_or_insert_with(VecDeque::new);
        if let Some(last) = s.back() {
            at = at.max(last.at);
        }
        for &k in keys {
            at += gap;
            s.push_back(Scripted { at, key: k });
        }
        self.out_of_keys = false;
    }

    pub fn script_empty(&self) -> bool {
        self.script.as_ref().is_none_or(|s| s.is_empty())
    }

    // ---- time -------------------------------------------------------------

    fn check_quit(&self) {
        if self.sh.quit.load(Ordering::Relaxed) {
            std::panic::panic_any(Halt);
        }
    }

    /// Lets `us` microseconds of PC time pass.
    pub fn spend(&mut self, us: u64) {
        self.clock += us;
        if !self.realtime {
            return;
        }
        let real = self.sh.start.elapsed().as_micros() as u64;
        if self.clock > real + 1500 {
            self.check_quit();
            std::thread::sleep(Duration::from_micros(self.clock - real));
        } else if real > self.clock + 100_000 {
            // fell behind (the thread was held up): catch up rather than rush
            self.clock = real;
        }
    }

    /// Turbo Pascal's `Delay`.
    pub fn delay(&mut self, ms: i32) {
        if ms > 0 {
            self.spend(ms as u64 * 1000);
        }
    }

    /// One turn of a game's main loop, besides its calls.
    pub fn loop_turn(&mut self) {
        self.spend(self.machine.loop_turn as u64);
    }

    // ---- random -----------------------------------------------------------

    /// Turbo Pascal's `Random(Range)`: RandSeed := RandSeed * 134775813 + 1,
    /// and the result is the high word of the seed times the range, over
    /// 65536. The games never call `Randomize`; the loops that wait for a
    /// key keep drawing numbers, so how long the player takes is the seed.
    pub fn random(&mut self, range: i32) -> i32 {
        self.spend(self.machine.random as u64);
        self.rand_seed = self.rand_seed.wrapping_mul(134_775_813).wrapping_add(1);
        if range <= 0 {
            return 0;
        }
        let hi = (self.rand_seed >> 16) as u64;
        ((hi * (range as u64 & 0xFFFF)) >> 16) as i32
    }

    // ---- keyboard ---------------------------------------------------------

    /// A test game that polls the keyboard stops two seconds of PC time
    /// after its script runs out.
    fn check_script_end(&mut self) {
        if let Some(s) = &self.script {
            if s.is_empty() && self.clock > self.script_end + 2_000_000 && self.sh.keys.lock().unwrap().is_empty() {
                self.out_of_keys = true;
                std::panic::panic_any(Halt);
            }
        }
    }

    fn next_script_key(&mut self) -> Option<BiosKey> {
        let s = self.script.as_mut()?;
        if s.front().is_some_and(|k| k.at <= self.clock) {
            let k = s.pop_front();
            if s.is_empty() {
                self.script_end = self.clock;
            }
            k.map(|k| k.key)
        } else {
            None
        }
    }

    fn buffer_has_key(&mut self) -> bool {
        if self.script.is_some() {
            if let Some(k) = self.next_script_key() {
                // into the BIOS buffer, where the game finds it
                self.sh.push_key(k);
            }
        }
        !self.sh.keys.lock().unwrap().is_empty()
    }

    /// CRT's `KeyPressed` (with Turbo3's Kbd: true while the second half of
    /// an extended key waits).
    pub fn keypressed(&mut self) -> bool {
        self.spend(self.machine.key as u64);
        self.check_quit();
        self.check_script_end();
        self.pending_scan.is_some() || self.buffer_has_key()
    }

    /// Waits for a key the way the BIOS does, without drawing random numbers.
    fn wait_key(&mut self) {
        loop {
            if self.pending_scan.is_some() || self.buffer_has_key() {
                return;
            }
            self.check_quit();
            if let Some(s) = &self.script {
                match s.front() {
                    Some(k) => {
                        let at = k.at;
                        self.clock = self.clock.max(at);
                        continue;
                    }
                    None => {
                        self.out_of_keys = true;
                        std::panic::panic_any(Halt);
                    }
                }
            }
            self.spend(1000);
        }
    }

    /// Turbo3's `Read(Kbd, Ch)`: an extended key comes as #27 followed by
    /// its scan code.
    pub fn read_kbd(&mut self) -> u8 {
        self.wait_key();
        if let Some(s) = self.pending_scan.take() {
            return s;
        }
        let k = self.sh.keys.lock().unwrap().pop_front().unwrap_or(BiosKey::ch(13));
        log::debug!("game reads key {:?}", k);
        if k.ascii == 0 {
            self.pending_scan = Some(k.scan);
            27
        } else {
            k.ascii
        }
    }

    /// `while keypressed do read(kbd,ch)`.
    pub fn clear_keys(&mut self) {
        while self.keypressed() {
            self.read_kbd();
        }
    }

    /// CRT's `ReadLn` into a string of at most `max` characters, echoed at
    /// the cursor in the current colours.
    pub fn readln(&mut self, max: usize) -> String {
        let mut s: Vec<u8> = Vec::new();
        loop {
            let c = self.read_kbd();
            match c {
                13 => break,
                8 | 127 => {
                    if s.pop().is_some() {
                        self.cx = self.cx.saturating_sub(1).max(self.win.0);
                        self.put(b' ');
                        self.cx = self.cx.saturating_sub(1).max(self.win.0);
                        self.sync_cursor();
                    }
                }
                27 => {
                    // an extended key's scan code follows: not text
                    if self.pending_scan.is_some() {
                        self.read_kbd();
                    }
                }
                32..=255 if s.len() < max => {
                    s.push(c);
                    self.write_bytes(&[c]);
                }
                _ => {}
            }
        }
        self.writeln();
        s.into_iter().map(cp437::glyph).collect()
    }

    // ---- screen -----------------------------------------------------------

    fn touch(&self, f: impl FnOnce(&mut Screen)) {
        let mut s = self.sh.screen.lock().unwrap();
        f(&mut s);
        s.generation += 1;
    }

    fn sync_cursor(&self) {
        let (x, y) = (self.cx, self.cy);
        self.touch(|s| s.cursor = (x, y));
    }

    /// CRT's `TextColor`: 0 to 15, plus 16 for blinking.
    pub fn textcolor(&mut self, c: i32) {
        self.spend(self.machine.color as u64);
        let c = c as u8;
        self.attr = (self.attr & 0x70) | (c & 0x0F);
        if c & 0xF0 != 0 {
            self.attr |= 0x80;
        }
    }

    /// CRT's `TextBackground`: 0 to 7.
    pub fn textbackground(&mut self, c: i32) {
        self.spend(self.machine.color as u64);
        self.attr = (self.attr & 0x8F) | (((c as u8) & 7) << 4);
    }

    /// CRT's `GotoXY`, relative to the window; ignored outside it.
    pub fn gotoxy(&mut self, x: i32, y: i32) {
        self.spend(self.machine.gotoxy as u64);
        let (x1, y1, x2, y2) = self.win;
        let ax = x1 as i32 + x - 1;
        let ay = y1 as i32 + y - 1;
        if x < 1 || y < 1 || ax > x2 as i32 || ay > y2 as i32 {
            return;
        }
        self.cx = ax as usize;
        self.cy = ay as usize;
        self.sync_cursor();
    }

    pub fn wherex(&self) -> i32 {
        (self.cx - self.win.0 + 1) as i32
    }

    pub fn wherey(&self) -> i32 {
        (self.cy - self.win.1 + 1) as i32
    }

    /// CRT's `Window`.
    pub fn window(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        if x1 < 1 || y1 < 1 || x2 > COLS as i32 || y2 > ROWS as i32 || x1 > x2 || y1 > y2 {
            return;
        }
        self.win = (x1 as usize - 1, y1 as usize - 1, x2 as usize - 1, y2 as usize - 1);
        self.cx = self.win.0;
        self.cy = self.win.1;
        self.sync_cursor();
    }

    fn fill_rows(&self, from: usize, to: usize) {
        let (x1, _, x2, _) = self.win;
        let a = self.attr;
        self.touch(|s| {
            for y in from..=to {
                for x in x1..=x2 {
                    s.cells[y * COLS + x] = (b' ', a);
                }
            }
        });
    }

    /// CRT's `ClrScr`: the window in the background colour, cursor home.
    pub fn clrscr(&mut self) {
        let (x1, y1, x2, y2) = self.win;
        self.spend(self.machine.write as u64 + ((x2 - x1 + 1) * (y2 - y1 + 1)) as u64 / 8);
        self.fill_rows(y1, y2);
        self.cx = x1;
        self.cy = y1;
        self.sync_cursor();
    }

    /// Scrolls the window's rows `from..=to` up one line.
    fn scroll_up(&self, from: usize, to: usize) {
        let (x1, _, x2, _) = self.win;
        let a = self.attr;
        self.touch(|s| {
            for y in from..to {
                for x in x1..=x2 {
                    s.cells[y * COLS + x] = s.cells[(y + 1) * COLS + x];
                }
            }
            for x in x1..=x2 {
                s.cells[to * COLS + x] = (b' ', a);
            }
        });
    }

    /// CRT's `InsLine`.
    pub fn insline(&mut self) {
        let (x1, _, x2, y2) = self.win;
        let a = self.attr;
        let cy = self.cy;
        self.touch(|s| {
            let mut y = y2;
            while y > cy {
                for x in x1..=x2 {
                    s.cells[y * COLS + x] = s.cells[(y - 1) * COLS + x];
                }
                y -= 1;
            }
            for x in x1..=x2 {
                s.cells[cy * COLS + x] = (b' ', a);
            }
        });
    }

    /// CRT's `DelLine`.
    pub fn delline(&mut self) {
        let (_, _, _, y2) = self.win;
        self.scroll_up(self.cy, y2);
    }

    fn line_feed(&mut self) {
        if self.cy >= self.win.3 {
            self.scroll_up(self.win.1, self.win.3);
        } else {
            self.cy += 1;
        }
    }

    /// One byte through CRT's output: BEL, BS, LF and CR do their jobs,
    /// everything else is drawn.
    fn put(&mut self, b: u8) {
        match b {
            7 => {
                self.sound(800);
                self.delay(100);
                self.nosound();
            }
            8 => {
                if self.cx > self.win.0 {
                    self.cx -= 1;
                }
            }
            10 => self.line_feed(),
            13 => self.cx = self.win.0,
            _ => {
                let (x, y, a) = (self.cx, self.cy, self.attr);
                self.touch(|s| s.cells[y * COLS + x] = (b, a));
                self.cx += 1;
                if self.cx > self.win.2 {
                    self.cx = self.win.0;
                    self.line_feed();
                }
            }
        }
    }

    /// `Write` of raw bytes.
    pub fn write_bytes(&mut self, bs: &[u8]) {
        self.spend(self.machine.write as u64 + self.machine.per_char as u64 * bs.len() as u64);
        for &b in bs {
            self.put(b);
        }
        self.sync_cursor();
    }

    /// `Write` of a string from the port's source (Unicode, as CP437).
    pub fn write(&mut self, s: &str) {
        let bs = cp437::bytes(s);
        self.write_bytes(&bs);
    }

    /// `Write` of one character given as a byte (`write(#178)`).
    pub fn write_ch(&mut self, b: u8) {
        self.write_bytes(&[b]);
    }

    /// `Write` of a number.
    pub fn write_num(&mut self, n: i64) {
        self.write(&n.to_string());
    }

    /// `WriteLn`.
    pub fn writeln_str(&mut self, s: &str) {
        self.write(s);
        self.writeln();
    }

    pub fn writeln(&mut self) {
        self.cx = self.win.0;
        self.line_feed();
        self.sync_cursor();
    }

    /// The cell under (x, y) on the screen, 1-based, for tests.
    pub fn cell(&self, x: usize, y: usize) -> (u8, u8) {
        self.sh.screen.lock().unwrap().cells[(y - 1) * COLS + (x - 1)]
    }

    /// CRT's `TextMode(BW80)`: the whole screen, cleared, grey on black.
    pub fn textmode_bw80(&mut self) {
        self.touch(|s| s.mono = true);
        self.win = (0, 0, COLS - 1, ROWS - 1);
        self.attr = 7;
        self.clrscr();
    }

    /// The cursor through the BIOS: 1 underline, 2 block, 3 hidden.
    pub fn cursor(&mut self, shape: i32) {
        let s = match shape {
            1 => 1,
            2 => 2,
            _ => 0,
        };
        self.touch(|sc| sc.cursor_shape = s);
    }

    /// The border (overscan) colour through the BIOS.
    pub fn border(&mut self, c: i32) {
        let c = (c & 15) as u8;
        self.touch(|s| s.border = c);
    }

    // ---- speaker ----------------------------------------------------------

    fn speaker(&mut self, f: u32) {
        if f == self.tone {
            return;
        }
        self.tone = f;
        if self.sh.sound_on.load(Ordering::Relaxed) {
            let mut q = self.sh.speaker.lock().unwrap();
            if q.len() < 400_000 {
                q.push_back((self.clock, f));
            }
        }
    }

    /// CRT's `Sound`: the speaker to the nearest tone the timer can make.
    /// Like Turbo Pascal's, it ignores 18 Hz and below (the timer cannot go
    /// that low), and the argument is a Word, so it wraps.
    pub fn sound(&mut self, hz: i32) {
        self.spend(self.machine.sound as u64);
        let hz = (hz as u32) & 0xFFFF;
        if hz <= 18 {
            return;
        }
        let divisor = 1_193_180 / hz;
        self.speaker(1_193_180 / divisor);
    }

    /// CRT's `NoSound`.
    pub fn nosound(&mut self) {
        self.spend(self.machine.sound as u64 / 2);
        self.speaker(0);
    }

    /// Whether the clock has passed another second since the last snapshot.
    pub fn snapshot_due(&mut self) -> bool {
        if self.clock >= self.last_snapshot + 1_000_000 {
            self.last_snapshot = self.clock;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turbo_pascal_random() {
        // Turbo Pascal 5 with RandSeed 0: the first Random(100) values
        let mut d = Dos::headless(vec![]);
        let v: Vec<i32> = (0..5).map(|_| d.random(100)).collect();
        // seed 1, 134775814, ...: the high words times 100 over 65536
        assert_eq!(v[0], 0);
        assert_eq!(d.rand_seed, {
            let mut s: u32 = 0;
            for _ in 0..5 {
                s = s.wrapping_mul(134_775_813).wrapping_add(1);
            }
            s
        });
        assert!(v.iter().all(|&x| (0..100).contains(&x)));
    }

    #[test]
    fn window_and_wrap() {
        let mut d = Dos::headless(vec![]);
        d.window(2, 2, 5, 3);
        d.write("abcdefghij");
        // 4 wide, 2 high: "abcd" scrolled away, "efgh" then "ij"
        assert_eq!(d.cell(2, 2).0, b'e');
        assert_eq!(d.cell(2, 3).0, b'i');
        d.window(1, 1, 80, 25);
        d.gotoxy(80, 1);
        d.write("x");
        assert_eq!(d.cell(80, 1).0, b'x');
        assert_eq!(d.wherex(), 1);
        assert_eq!(d.wherey(), 2);
    }

    #[test]
    fn extended_keys_come_as_escape_and_scan() {
        let mut d = Dos::headless(vec![Scripted { at: 0, key: UP }]);
        assert!(d.keypressed());
        assert_eq!(d.read_kbd(), 27);
        assert!(d.keypressed());
        assert_eq!(d.read_kbd(), 72);
        assert!(!d.keypressed());
    }

    #[test]
    fn sound_ignores_low_tones_and_wraps() {
        let mut d = Dos::headless(vec![]);
        d.sh.sound_on.store(true, Ordering::Relaxed);
        d.sound(0);
        d.sound(18);
        assert!(d.sh.speaker.lock().unwrap().is_empty());
        d.sound(440);
        d.sound(65536 + 440);
        let q = d.sh.speaker.lock().unwrap();
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].1, 1_193_180 / (1_193_180 / 440));
    }

    #[test]
    fn blink_bit() {
        let mut d = Dos::headless(vec![]);
        d.textcolor(30);
        d.textbackground(1);
        assert_eq!(d.attr, 0x80 | 0x10 | 14);
    }
}
