//! Temple of Kroz (Scott Miller, 1989).

const HELP: &str = "temple-kroz: Temple of Kroz (Scott Miller, 1989)

Twenty chambers of gems, whips, spells and creatures, down to the Holy
Grail. Arrows (and Home, PgUp, End, PgDn for the diagonals) or U I O J K N M ,
move; W whips, T teleports, P pauses, S saves, R restores, Q or Esc quits.

usage: temple-kroz [--mute] [--version]

Saves and high scores are kept in $XDG_STATE_HOME/temple-kroz.
Logging: RUST_LOG=debug temple-kroz 2>temple-kroz.log";

fn main() {
    kroz::front::main(kroz::front::GameInfo {
        id: kroz::temple::ID,
        title: kroz::temple::TITLE,
        help: HELP,
        run: kroz::temple::run,
    });
}
