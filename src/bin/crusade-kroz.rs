//! The Final Crusade of Kroz (Scott Miller, 1990).

const HELP: &str = "crusade-kroz: The Final Crusade of Kroz (Scott Miller, 1990)

Arrows (and Home, PgUp, End, PgDn for the diagonals) or U I O J K N M ,
move; W whips, T teleports, P pauses, S saves, R restores, Q or Esc quits.

usage: crusade-kroz [--mute] [--version]

Saves and high scores are kept in $XDG_STATE_HOME/crusade-kroz.
Logging: RUST_LOG=debug crusade-kroz 2>crusade-kroz.log";

fn main() {
    kroz::front::main(kroz::front::GameInfo { id: kroz::crusade::ID, title: kroz::crusade::TITLE, help: HELP, run: kroz::crusade::run });
}
