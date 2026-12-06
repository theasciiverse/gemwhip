//! Gemwhip: The Final Crusade (Scott Miller, 1990).

const HELP: &str = "gemwhip-crusade: Gemwhip: The Final Crusade (Scott Miller, 1990)

Arrows (and Home, PgUp, End, PgDn for the diagonals) or U I O J K N M ,
move; W whips, T teleports, P pauses, S saves, R restores, Q or Esc quits.

usage: gemwhip-crusade [--mute] [--version]

Saves and high scores are kept in $XDG_STATE_HOME/gemwhip-crusade.
Logging: RUST_LOG=debug gemwhip-crusade 2>gemwhip-crusade.log";

fn main() {
    gemwhip::front::main(gemwhip::front::GameInfo { id: gemwhip::crusade::ID, title: gemwhip::crusade::TITLE, help: HELP, run: gemwhip::crusade::run });
}
