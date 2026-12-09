# Kroz

**You are an archaeologist with a whip, a pocket of gems and no sense of
self-preservation. Somewhere below lies the treasure. Everything in
between wants your gems.**

Kroz is Scott Miller's series of arcade adventures for Apogee, played
in the IBM PC's text mode, every chamber drawn in the sixteen colours and
line characters of an 80x25 screen. Red creatures shuffle towards you,
green ones hurry, blue ones come fastest of all, and each one that reaches you takes gems
from your pouch; with no gems left, it takes your life. Your whip cracks
in all eight directions at once. Teleport scrolls throw you somewhere
random, which is sometimes better. Touch anything new and a line at the
bottom of the screen tells you a little about it, and the rest you learn
the hard way: lava, pits, quaking floors, walls that close in, forests
that grow while you watch, tablets with riddles on them, and on some
levels a magical gravity that pulls you down the screen.

This repository brings four of them to today's terminals, translated line
for line from Scott Miller's Turbo Pascal, so they play, look and sound as
they did on a 1990 PC:

- **The Lost Adventures of Kroz** (`lost-kroz`, 1990): seventy-five
  chambers down to the Sacred Tome, the biggest of them all
- **Return to Kroz** (`return-kroz`, 1989): twenty chambers and the
  Crown, the first of the Super Kroz Trilogy
- **Temple of Kroz** (`temple-kroz`, 1989): twenty more, and the
  Holy Grail waiting beyond the lava
- **The Final Crusade of Kroz** (`crusade-kroz`, 1989): one last
  descent, twenty-five chambers down to the Fountain of Youth

## Controls

- **Arrows** move, **Home**, **PgUp**, **End** and **PgDn** move
  diagonally; or **U I O**, **J K**, **N M ,** as on the original's
  alternate pad
- **W** whips, **T** teleports
- **P** pauses, **S** saves, **R** restores (The Lost Adventures keeps
  three saves, A, B and C)
- **-** stops the messages about new objects, **+** brings them back (The Lost Adventures only)
- **Q** or **Esc** quits
- A gamepad works too: the stick or d-pad moves (diagonals included), A
  whips, B teleports, Start pauses, Back quits

Each game starts as the original did, asking whether your screen is colour
or monochrome and whether your PC is slow or fast. "Fast" is the PC the
games were written on, a 386; "Slow" is an XT, where everything moves at a
more forgiving pace.

## Running

`lost-kroz`, `return-kroz`, `temple-kroz` and `crusade-kroz`,
in a terminal of at least 80x25. `--mute` turns the PC speaker off. Saves
and high scores go in `$XDG_STATE_HOME/<id>` (`~/.local/state/<id>`), in
`~/Library/Application Support/<id>` on macOS and `%LOCALAPPDATA%\<id>`
on Windows; `KROZ_STATE_DIR` puts them somewhere else.
`RUST_LOG=debug lost-kroz 2>lost-kroz.log` writes a session log.

## History

Scott Miller wrote the first of these games in Turbo Pascal in 1987,
after hours of Rogue that he could never finish because it leaned too
much on luck. Its first game won a national programming contest as the
best game, and the first trilogy was the first thing Miller sold by his
"Apogee model": give away the first episode, sell the rest by mail. They
sold so well that he wrote a second trilogy in 1989 and 1990, and then,
when the letters kept coming, The Lost Adventures. Apogee went on to
Commander Keen, Duke Nukem and Wolfenstein 3D. On 20 March 2009 Apogee
released the games' source code, as much as was found on Scott Miller's
old floppy discs, under the GNU GPL.

## How this port works

The games run on an emulated PC (`src/dos.rs`): Turbo Pascal's CRT unit
on an 80x25 text screen, the BIOS keyboard buffer, Turbo Pascal's `Random`,
`Delay`, and the PC speaker. Each game's Pascal is translated to Rust line
for line (`src/lost/`, `src/returnk/`, `src/temple/`, `src/crusade/`),
keeping its names, order and quirks. The level floor plans are not copied:
the Pascal level files from the source release are built into the
binaries and read at run time (`src/pascal.rs`). The originals ran as fast
as the PC let them, so every CRT call here costs the time it took on an XT
or a 386 and a virtual clock keeps the pace. The terminal side
(`src/front.rs`) draws the screen in the middle of the terminal in the
CGA's colours and turns keys into BIOS keys; `src/audio.rs` plays the
speaker as a square wave.

`source/` is Apogee's release as it came; `PATCHES.md` lists where the
port differs from the DOS games on today's terminals.

    cargo build --release
    cargo test --release

## Changes from the 1990 originals

Beyond what a terminal of today needs (`PATCHES.md`), these are the
changes to the games themselves, one commit each:

- **The 1990 order and registration screens are cut** (`5ee7036`): the
  "how to register" screen before the menu and at sign-off, the menu's
  marketing and other-games pages, the notice about shareware libraries,
  the adverts for other games on the sign-off screen, Return's reminder
  before level 12, the "coming soon" adverts at the ends of The Lost
  Adventures and The Final Crusade, and the instructions' line about the
  registered users' hint sheet, with the prices, the 1990 address and
  phone and the requests for cheques in them. The menus close up around
  the items that are left; story, instructions, help and About the
  Author stay.
- **The secret-message contest is cut** (`7895140`, The Lost Adventures): the
  help page's paragraph inviting the first 100 registered players to
  report the message for a certificate, and the four lines about it
  after the message is found. The message itself, carved in the old
  tree, is still there to find.
Levels, rules, timing, sounds and the rest of the text are as Scott
Miller wrote them.

## Credits

- The games: Scott Miller, Apogee Software, 1987 to 1990
- Source release: Apogee Software, prepared by Joe Siegler, 2009
- Rust port: Asciiverse
- License: GNU GPL version 2 or later (`LICENSE`, the release's `GNU.TXT`)
