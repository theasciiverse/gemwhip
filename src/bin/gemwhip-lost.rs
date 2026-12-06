//! Gemwhip: The Lost Adventures (Scott Miller, Apogee, 1990).

const HELP: &str = "gemwhip-lost: Gemwhip: The Lost Adventures (Scott Miller, 1990)

Seventy-five levels of gems, whips, teleports and monsters. Arrows (and
Home, PgUp, End, PgDn for the diagonals) or U I O J K N M , move;
W whips, T teleports, P pauses, S saves, R restores, Q or Esc quits.

usage: gemwhip-lost [--mute] [--version]

Saves and high scores are kept in $XDG_STATE_HOME/gemwhip-lost.
Logging: RUST_LOG=debug gemwhip-lost 2>gemwhip-lost.log";

fn main() {
    gemwhip::front::main(gemwhip::front::GameInfo {
        id: gemwhip::lost::ID,
        title: gemwhip::lost::TITLE,
        help: HELP,
        run: gemwhip::lost::run,
    });
}
