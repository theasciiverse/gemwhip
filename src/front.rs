//! The terminal side: runs a game on its own thread against the emulated
//! PC, draws its 80x25 text screen in the middle of the terminal (with the
//! border colour around it, as the monitor showed the overscan), turns
//! keys and gamepad buttons into BIOS keys, and plays the speaker.

use crate::audio::Audio;
use crate::cp437;
use crate::dos::{self, BiosKey, COLS, Dos, Files, Halt, ROWS, Screen, Shared};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

/// What a game binary tells the front.
pub struct GameInfo {
    pub id: &'static str,
    pub title: &'static str,
    /// Printed for `--help`.
    pub help: &'static str,
    /// Runs the whole game on the PC it is given; returns when it halts.
    pub run: fn(Dos),
}

/// The CGA's sixteen colours, as an IBM 5153 showed them.
const CGA: [(u8, u8, u8); 16] = [
    (0x00, 0x00, 0x00),
    (0x00, 0x00, 0xAA),
    (0x00, 0xAA, 0x00),
    (0x00, 0xAA, 0xAA),
    (0xAA, 0x00, 0x00),
    (0xAA, 0x00, 0xAA),
    (0xAA, 0x55, 0x00),
    (0xAA, 0xAA, 0xAA),
    (0x55, 0x55, 0x55),
    (0x55, 0x55, 0xFF),
    (0x55, 0xFF, 0x55),
    (0x55, 0xFF, 0xFF),
    (0xFF, 0x55, 0x55),
    (0xFF, 0x55, 0xFF),
    (0xFF, 0xFF, 0x55),
    (0xFF, 0xFF, 0xFF),
];

/// The PC's colour order (blue first) in ANSI's (red first).
const ANSI: [u8; 16] = [0, 4, 2, 6, 1, 5, 3, 7, 8, 12, 10, 14, 9, 13, 11, 15];

fn color(c: u8, truecolor: bool) -> Color {
    let c = (c & 15) as usize;
    if truecolor {
        let (r, g, b) = CGA[c];
        Color::Rgb(r, g, b)
    } else {
        Color::Indexed(ANSI[c])
    }
}

fn truecolor() -> bool {
    std::env::var("COLORTERM").is_ok_and(|v| v.contains("truecolor") || v.contains("24bit"))
}

/// Draws the PC screen into `buf`, centred in `area`.
pub fn draw(screen: &Screen, area: Rect, buf: &mut Buffer, truecolor: bool) -> Option<Position> {
    let w = COLS as u16;
    let h = ROWS as u16;
    if area.width < w || area.height < h {
        let msg = format!("This game needs a terminal of at least {w}x{h}.");
        let y = area.y + area.height / 2;
        let x = area.x + area.width.saturating_sub(msg.len() as u16) / 2;
        buf.set_stringn(x, y, &msg, area.width as usize, Style::default());
        return None;
    }
    let ox = area.x + (area.width - w) / 2;
    let oy = area.y + (area.height - h) / 2;
    // the overscan: a band of the border colour round the screen
    if screen.border != 0 {
        let bx1 = ox.saturating_sub(2).max(area.x);
        let by1 = oy.saturating_sub(1).max(area.y);
        let bx2 = (ox + w + 2).min(area.x + area.width);
        let by2 = (oy + h + 1).min(area.y + area.height);
        let st = Style::default().bg(color(screen.border, truecolor));
        for y in by1..by2 {
            for x in bx1..bx2 {
                buf[(x, y)].set_symbol(" ").set_style(st);
            }
        }
    }
    let mut glyphs = [' '; 256];
    for (b, g) in glyphs.iter_mut().enumerate() {
        *g = cp437::glyph(b as u8);
    }
    let mut s = [0u8; 4];
    for y in 0..ROWS {
        for x in 0..COLS {
            let (ch, attr) = screen.cells[y * COLS + x];
            let mut st = Style::default().fg(color(attr & 15, truecolor)).bg(color((attr >> 4) & 7, truecolor));
            if attr & 0x80 != 0 {
                st = st.add_modifier(Modifier::SLOW_BLINK);
            }
            let g = glyphs[ch as usize];
            buf[(ox + x as u16, oy + y as u16)].set_symbol(g.encode_utf8(&mut s)).set_style(st);
        }
    }
    (screen.cursor_shape != 0).then(|| Position::new(ox + screen.cursor.0 as u16, oy + screen.cursor.1 as u16))
}

/// A terminal key as the PC's BIOS would have given it.
pub fn bios_key(code: KeyCode, mods: KeyModifiers) -> Option<BiosKey> {
    Some(match code {
        KeyCode::Up => dos::UP,
        KeyCode::Down => dos::DOWN,
        KeyCode::Left => dos::LEFT,
        KeyCode::Right => dos::RIGHT,
        KeyCode::Home => dos::HOME,
        KeyCode::End => dos::END,
        KeyCode::PageUp => dos::PGUP,
        KeyCode::PageDown => dos::PGDN,
        KeyCode::Insert => BiosKey::ext(82),
        KeyCode::Delete => BiosKey::ext(83),
        KeyCode::F(n) if (1..=10).contains(&n) => BiosKey::ext(58 + n),
        KeyCode::Enter => BiosKey { ascii: 13, scan: 28 },
        KeyCode::Esc => BiosKey { ascii: 27, scan: 1 },
        KeyCode::Backspace => BiosKey { ascii: 8, scan: 14 },
        KeyCode::Tab => BiosKey { ascii: 9, scan: 15 },
        KeyCode::Char(c) => {
            let b = cp437::byte(c);
            if mods.contains(KeyModifiers::CONTROL) && b.is_ascii_alphabetic() {
                BiosKey::ch(b.to_ascii_uppercase() - b'@')
            } else {
                BiosKey::ch(b)
            }
        }
        _ => return None,
    })
}

fn parse_args(info: &GameInfo) -> bool {
    let mut mute = false;
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "--mute" => mute = true,
            "--help" | "-h" => {
                println!("{}", info.help);
                std::process::exit(0);
            }
            "--version" | "-V" => {
                println!("{} {}", info.id, env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            other => {
                eprintln!("{}: unknown option {other} (try --help)", info.id);
                std::process::exit(2);
            }
        }
    }
    mute
}

/// The whole program for one game.
pub fn main(info: GameInfo) {
    let mute = parse_args(&info);
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    log::info!("{} {} starting", info.id, env!("CARGO_PKG_VERSION"));

    // The game ends by Halt, a panic: keep it quiet, and put the terminal
    // back before any other panic prints.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if p.payload().is::<Halt>() {
            return;
        }
        ratatui::restore();
        default_hook(p);
    }));

    let sh = Shared::new();
    let files = match crate::state::dir(info.id) {
        Some(d) => {
            log::info!("state folder {}", d.display());
            Files::Dir(d)
        }
        None => Files::Memory(HashMap::new()),
    };
    let _audio = Audio::new(&sh, mute);
    let run = info.run;
    let game_sh = sh.clone();
    let game = std::thread::Builder::new()
        .name("game".into())
        .stack_size(16 << 20)
        .spawn(move || {
            let d = Dos::new(game_sh, files);
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(d)));
            if let Err(e) = r {
                if !e.is::<Halt>() {
                    std::panic::resume_unwind(e);
                }
            }
        })
        .expect("game thread");

    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, &sh, &game);
    sh.quit.store(true, Ordering::Relaxed);
    let _ = game.join();
    let last = sh.screen();
    ratatui::restore();
    if let Err(e) = result {
        eprintln!("{}: {e}", info.id);
    }
    // what DOS left on the screen when the game ended
    let text = last.text();
    let text = text.trim_end();
    if !text.is_empty() {
        println!("{text}");
    }
    log::info!("{} ends", info.title);
}

fn event_loop(terminal: &mut ratatui::DefaultTerminal, sh: &Arc<Shared>, game: &std::thread::JoinHandle<()>) -> std::io::Result<()> {
    let tc = truecolor();
    let mut pad = Pad::open();
    let mut drawn = 0u64;
    let mut size = terminal.size()?;
    loop {
        if game.is_finished() {
            return Ok(());
        }
        let generation = sh.screen.lock().unwrap().generation;
        let now_size = terminal.size()?;
        if generation != drawn || now_size != size {
            size = now_size;
            drawn = generation;
            let screen = sh.screen();
            terminal.draw(|f| {
                let area = f.area();
                let cur = draw(&screen, area, f.buffer_mut(), tc);
                if let Some(p) = cur {
                    f.set_cursor_position(p);
                }
            })?;
        }
        pad.poll(sh);
        if event::poll(Duration::from_millis(8))? {
            while event::poll(Duration::ZERO)? {
                match event::read()? {
                    Event::Key(k) if k.kind != KeyEventKind::Release => {
                        log::debug!("terminal key {:?} {:?}", k.code, k.modifiers);
                        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
                            log::info!("Ctrl+C: closing");
                            return Ok(());
                        }
                        if let Some(b) = bios_key(k.code, k.modifiers) {
                            sh.push_key(b);
                        }
                    }
                    Event::Resize(..) => drawn = 0,
                    _ => {}
                }
            }
        }
    }
}

/// An optional gamepad: the d-pad or stick moves (diagonals too), A whips,
/// B teleports, X is Enter, Start pauses, Back is Escape. Held directions
/// repeat as a held key does.
struct Pad {
    #[cfg(feature = "gamepad")]
    g: Option<gilrs::Gilrs>,
    held: Option<BiosKey>,
    next: Instant,
}

impl Pad {
    fn open() -> Pad {
        Pad {
            #[cfg(feature = "gamepad")]
            g: match gilrs::Gilrs::new() {
                Ok(g) => Some(g),
                Err(e) => {
                    log::warn!("gamepad support unavailable: {e}");
                    None
                }
            },
            held: None,
            next: Instant::now(),
        }
    }

    #[allow(unused_variables)]
    fn poll(&mut self, sh: &Shared) {
        #[cfg(feature = "gamepad")]
        {
            use gilrs::{Axis, Button, EventType};
            let Some(g) = &mut self.g else { return };
            let mut dir = None;
            while let Some(ev) = g.next_event() {
                if let EventType::ButtonPressed(b, _) = ev.event {
                    log::debug!("pad press {b:?}");
                    let k = match b {
                        Button::South => Some(BiosKey::ch(b'w')),
                        Button::East => Some(BiosKey::ch(b't')),
                        Button::West => Some(BiosKey { ascii: 13, scan: 28 }),
                        Button::North => Some(BiosKey::ch(b' ')),
                        Button::Start => Some(BiosKey::ch(b'p')),
                        Button::Select => Some(BiosKey { ascii: 27, scan: 1 }),
                        _ => None,
                    };
                    if let Some(k) = k {
                        sh.push_key(k);
                    }
                }
            }
            for (_, p) in g.gamepads() {
                let x = p.axis_data(Axis::LeftStickX).map_or(0.0, |d| d.value());
                let y = p.axis_data(Axis::LeftStickY).map_or(0.0, |d| d.value());
                let l = p.is_pressed(Button::DPadLeft) || x < -0.4;
                let r = p.is_pressed(Button::DPadRight) || x > 0.4;
                let u = p.is_pressed(Button::DPadUp) || y > 0.4;
                let d = p.is_pressed(Button::DPadDown) || y < -0.4;
                let k = match (u, d, l, r) {
                    (true, _, true, _) => Some(dos::HOME),
                    (true, _, _, true) => Some(dos::PGUP),
                    (_, true, true, _) => Some(dos::END),
                    (_, true, _, true) => Some(dos::PGDN),
                    (true, ..) => Some(dos::UP),
                    (_, true, ..) => Some(dos::DOWN),
                    (_, _, true, _) => Some(dos::LEFT),
                    (_, _, _, true) => Some(dos::RIGHT),
                    _ => None,
                };
                if k.is_some() {
                    dir = k;
                    break;
                }
            }
            let now = Instant::now();
            match dir {
                Some(k) if self.held != Some(k) => {
                    sh.push_key(k);
                    self.held = Some(k);
                    self.next = now + Duration::from_millis(300);
                }
                Some(k) if now >= self.next => {
                    sh.push_key(k);
                    self.next = now + Duration::from_millis(90);
                }
                Some(_) => {}
                None => self.held = None,
            }
        }
    }
}
