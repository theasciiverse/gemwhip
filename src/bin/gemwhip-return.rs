//! Return to Gemwhip (Scott Miller, 1989).

const HELP: &str = "gemwhip-return: Return to Gemwhip (Scott Miller, 1989)

Arrows (and Home, PgUp, End, PgDn for the diagonals) or U I O J K N M ,
move; W whips, T teleports, P pauses, S saves, R restores, Q or Esc quits.

usage: gemwhip-return [--mute] [--version]

Saves and high scores are kept in $XDG_STATE_HOME/gemwhip-return.
Logging: RUST_LOG=debug gemwhip-return 2>gemwhip-return.log";

fn main() {
    gemwhip::front::main(gemwhip::front::GameInfo { id: gemwhip::returnk::ID, title: gemwhip::returnk::TITLE, help: HELP, run: gemwhip::returnk::run });
}
