# gemwhip

Scott Miller's games for Apogee (1987 to 1990, first released as Kroz,
Apogee's registered trademark; here the series is Gemwhip, David
2026-12-06) translated line for line from their Turbo Pascal source
(Apogee's GPL release of 2009-03-20, in `source/`, first commit, tag
`source-2009-03-20`) to Rust + Ratatui, one binary per game, for the
Asciiverse catalog. Repo theasciiverse/gemwhip (renamed from kroz-ports
2026-12-06; private until David runs go-public). Job 13 of 2026-11-16,
done on rover 2026-12-06 (`~/code/ASSIGNMENTS-2026-12-06-backlog.md`).

## Games

| id | Game | Source folder | Module |
|---|---|---|---|
| `gemwhip-lost` | Gemwhip: The Lost Adventures (1990, 75 levels) | `source/LOSTKROZ/MASTER` | `src/lost/` |
| `gemwhip-return` | Return to Gemwhip (1989, 20 levels) | `source/SUPERKZ/RETURN` | `src/returnk/` |
| `gemwhip-temple` | Temple of Gemwhip (1989, 20 levels) | `source/SUPERKZ/TEMPLE` | `src/temple/` |
| `gemwhip-crusade` | Gemwhip: The Final Crusade (1990, 25 levels) | `source/SUPERKZ/FINAL` | `src/crusade/` |

Collection `gemwhip` in hub. Why these folders: `UPSTREAM.md`. The first
trilogy (Kingdom, Caverns, Dungeons) is in `source/KROZTRLI` too, not
ported yet.

## Names

The old name never shows in play, on the store pages or in the README
(the precedent of hub's aftershock and freedoom pages). In the games the
swap is in our Rust strings; the floor plans that spell it are swapped
as the level files load (`src/names.rs`), `source/` stays untouched. The
bonus letters are G E M S. The README's "Changes from the 1990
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
- `src/state.rs`: `$XDG_STATE_HOME/<id>` (`GEMWHIP_STATE_DIR` overrides);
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
- Previews: `asciiverse/record-preview.sh <id>` (GEMWHIP_SAVE and
  GEMWHIP_WALK set the start and the moves; see the script).
- Store pages: `asciiverse/catalog/`, the same files as in hub. Previews
  (2026-12-06) were recorded from a save: level 3 (Lost) or 2, gems 150,
  whips 40, teleports 5, Novice, px 33 py 12, found 1..255 so no object
  message stops the walk.

## Status (2026-12-06)

- 0.10.0: renamed to Gemwhip, the 1990 order and registration screens
  cut, catalog entries in hub. All four games translated and playable;
  tests: every level builds, scripted games from the opening questions,
  save round trips, a wandering bot over all 75 Lost levels, the name
  swaps and the cuts. Not yet played through by a person: David plays,
  then 1.0.0.
- Kept (in-game, not sales): The Lost Adventures' secret message contest
  ("report it to Scott Miller for a certificate") in its help and when
  the message is found; About the Author.
- Next: the first trilogy (`source/KROZTRLI`) could follow as a later job.
