# Where the ports differ from the DOS games

The games are translated line for line; these are the places where a
terminal of today needed something else. The changes to the games
themselves (the series name, the order screens) are in the README,
"Changes from the 1990 originals".

- **Screen:** the 80x25 text screen is drawn in the middle of the terminal
  in the CGA's colours (exact colours on a truecolor terminal, the
  terminal's sixteen otherwise), with the border colour round it as the
  monitor showed the overscan. Code page 437 is shown as its Unicode
  look-alikes.
- **Timing:** the games ran as fast as the PC let them. Every CRT call
  costs the time it took on an XT ("Slow") or a 386 ("Fast"), and a
  virtual clock sleeps to keep that pace (`src/dos.rs`).
- **Sound:** the PC speaker is a synthesised square wave; `--mute` turns
  it off.
- **Files:** saves and high scores are small text files in the state
  folder instead of Turbo Pascal typed files in the current directory.
- **Keys:** terminal keys become the BIOS keys the games read; Ctrl+C
  closes the game at once. A gamepad sends keys too.
- **Exit:** the screen the game leaves behind (its sign-off) is printed to
  the terminal after it closes, as DOS left it on screen.
