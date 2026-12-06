# kroz-ports

Scott Miller's Kroz games (Apogee, 1987 to 1990) translated line for line
from their Turbo Pascal source (Apogee's GPL release of 2009-03-20, in
`source/`, first commit, tag `source-2009-03-20`) to Rust + Ratatui, one
binary per game, for the Asciiverse catalog. Repo theasciiverse/kroz-ports
(private until David runs go-public). Job 13 of 2026-11-16, done on rover
2026-12-06 (`~/code/ASSIGNMENTS-2026-12-06-backlog.md`).

## Games

| id (working) | Game | Source folder | Module |
|---|---|---|---|
| `lost-kroz` | The Lost Adventures of Kroz (1990, 75 levels) | `source/LOSTKROZ/MASTER` | `src/lost/` |
| `return-kroz` | Return to Kroz (1989, 20 levels) | `source/SUPERKZ/RETURN` | `src/returnk/` |
| `temple-kroz` | Temple of Kroz (1989, 20 levels) | `source/SUPERKZ/TEMPLE` | `src/temple/` |
| `crusade-kroz` | The Final Crusade of Kroz (1990, 25 levels) | `source/SUPERKZ/FINAL` | `src/crusade/` |

Why these folders: `UPSTREAM.md`. The Kroz Trilogy (Kingdom, Caverns,
Dungeons) is in `source/KROZTRLI` too, not ported yet.

## Names: David decides

"Kroz" is a registered trademark of Apogee. The ids and titles are working
names. Store drafts are in `asciiverse/catalog/` and are NOT in hub until
David has chosen the titles; then rename ids, binaries, files and text.

## How it is built

- `src/dos.rs`: the emulated PC (CRT unit, Turbo3 `Kbd`, BIOS key buffer,
  PC speaker, `Delay`, Turbo Pascal `Random`, a virtual clock that charges
  each call what it cost on an XT or a 386), `Files` (state folder or
  memory). Games run on their own thread and call it as the Pascal called
  CRT; `Halt` is a panic with the `Halt` payload.
- `src/pascal.rs`: reads the level procedures (`FP[n]:=...`) and
  `Define_Levels` straight from the `.LEV` sources (include_bytes!).
- `src/front.rs`: terminal, centred 80x25, CGA colours, border, keys to
  BIOS keys, gamepad; `src/audio.rs`: square wave speaker (rodio).
- `src/state.rs`: `$XDG_STATE_HOME/<id>`; `None` under cfg(test).
- Each game module keeps the Pascal's names and order.

## Rules

- Builds and tests under `systemd-run --user --scope -p MemoryMax=4G`.
- Tests are headless (`Dos::headless`: memory files, no sound, scripted
  keys on the virtual clock); a headless game halts two seconds after its
  script runs out.
- No em or en dashes. Commits as David with the Co-Authored-By line.
- Release: `.github/workflows/release.yml`, tags `vX.Y.Z` matching
  Cargo.toml, Rust pinned to 1.93.1, macos-15 and macos-15-intel.
- Previews: `asciiverse/record-preview.sh <id>` (KROZ_SAVE and KROZ_WALK
  set the start and the moves; see the script).

## Status (2026-12-06)

- 0.9.0 tagged: all four games translated and playable, 27 tests pass
  (every level builds; scripted games from the opening questions; save
  round trips; a wandering bot over all 75 Lost levels). Not yet played
  through by a person: David plays, then 1.0.0.
- Previews: `asciiverse/<id>.cast`, recorded from a level-2/3 save.
- Next: David chooses the names, then the drafts go to hub; the Kroz
  Trilogy (`source/KROZTRLI`) could follow as a later job.
- Kept as in the games (David may want a say): the registration and
  sign-off screens with 1990 prices, Apogee's old address and phone, and
  the "may not be distributed by shareware libraries" notice.
