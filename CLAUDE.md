# kroz

Scott Miller's Kroz games for Apogee (1987 to 1990) translated line for line from their Turbo Pascal source
(Apogee's GPL release of 2009-03-20, in `source/`, first commit, tag
`source-2009-03-20`) to Rust + Ratatui, one binary per game, for the
Asciiverse catalog. Repo theasciiverse/kroz (was kroz-ports, then gemwhip
from 2026-12-06 to 2026-12-09). Job 13 of 2026-11-16,
done on rover 2026-12-06 (`~/code/ASSIGNMENTS-2026-12-06-backlog.md`).

## Games

| id | Game | Source folder | Module |
|---|---|---|---|
| `lost-kroz` | The Lost Adventures of Kroz (1990, 75 levels) | `source/LOSTKROZ/MASTER` | `src/lost/` |
| `return-kroz` | Return to Kroz (1989, 20 levels) | `source/SUPERKZ/RETURN` | `src/returnk/` |
| `temple-kroz` | Temple of Kroz (1989, 20 levels) | `source/SUPERKZ/TEMPLE` | `src/temple/` |
| `crusade-kroz` | The Final Crusade of Kroz (1989, 25 levels) | `source/SUPERKZ/FINAL` | `src/crusade/` |

Collection `kroz` in hub. Why these folders: `UPSTREAM.md`. The first
trilogy (Kingdom, Caverns, Dungeons) is in `source/KROZTRLI` too, not
ported yet.

## Names

Kroz, everywhere (David, 2026-12-09). From 2026-12-06 the series was
renamed Gemwhip on the belief that "Kroz" is Apogee's registered
trademark, which Apogee's 2009 readme claims; TMview (which carries the
USPTO's records) shows no KROZ mark for Apogee, 3D Realms or any game,
live or dead, so the rename was reverted (the three code commits, then
docs, ids, repo and hub by hand). The README's "Changes from the 1990
originals" lists each kind of change with its commit; add to it when a
change to the games' content is made.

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
- `src/state.rs`: `$XDG_STATE_HOME/<id>` (`KROZ_STATE_DIR` overrides);
  `None` under cfg(test).
- Each game module keeps the Pascal's names and order.

## Rules

- Builds and tests under `systemd-run --user --scope -p MemoryMax=4G`.
- Tests are headless (`Dos::headless`: memory files, no sound, scripted
  keys on the virtual clock); a headless game halts two seconds after its
  script runs out.
- No em or en dashes. Commits as David with the Co-Authored-By line.
- Release: `.github/workflows/release.yml`, tags `vX.Y.Z` matching
  Cargo.toml, Rust pinned to 1.93.1, macos-15 and macos-15-intel; 25
  assets (4 games x 6 targets + SHA256SUMS).
- Previews: `asciiverse/record-preview.sh <id>` (KROZ_SAVE and
  KROZ_WALK set the start and the moves; see the script).
- Store pages: `asciiverse/catalog/`, the same files as in hub. Previews
  (2026-12-06) were recorded from a save: level 3 (Lost) or 2, gems 150,
  whips 40, teleports 5, Novice (difficulty=8), score 1200, px 33 py 12,
  found 1..255 so no object message stops the walk; the save is the
  text SaveStuff format (level=, score=, ... mixup=) in LOST-A.SAV,
  RETURN.SAV, TEMPLE.SAV or CRUSADE.SAV.

## Status (2026-12-06)

- 0.10.0: renamed to Gemwhip, the 1990 order and registration screens
  cut, catalog entries in hub. All four games translated and playable;
  tests: every level builds, scripted games from the opening questions,
  save round trips, a wandering bot over all 75 Lost levels, the name
  swaps and the cuts. Not yet played through by a person: David plays,
  then 1.0.0.
- 0.10.1: The Lost Adventures' secret-message contest cut (David); the
  message itself stays. About the Author stays.
- 0.11.0 (2026-12-09): Kroz again, in the games, ids, binaries, repo and
  hub; previews recorded again.
- Next: the first trilogy (`source/KROZTRLI`) could follow as a later job.
