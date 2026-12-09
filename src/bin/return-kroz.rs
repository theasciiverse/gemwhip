//! Return to Kroz (Scott Miller, 1989).

const HELP: &str = "return-kroz: Return to Kroz (Scott Miller, 1989)

Arrows (and Home, PgUp, End, PgDn for the diagonals) or U I O J K N M ,
move; W whips, T teleports, P pauses, S saves, R restores, Q or Esc quits.

usage: return-kroz [--mute] [--version]

Saves and high scores are kept in $XDG_STATE_HOME/return-kroz.
Logging: RUST_LOG=debug return-kroz 2>return-kroz.log";

fn main() {
    kroz::front::main(kroz::front::GameInfo { id: kroz::returnk::ID, title: kroz::returnk::TITLE, help: HELP, run: kroz::returnk::run });
}
