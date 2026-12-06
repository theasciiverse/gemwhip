//! The Lost Adventures of Kroz (Scott Miller, Apogee, 1990).

const HELP: &str = "lost-kroz: The Lost Adventures of Kroz (Scott Miller, 1990)

Seventy-five levels of gems, whips, teleports and monsters. Arrows (and
Home, PgUp, End, PgDn for the diagonals) or U I O J K N M , move;
W whips, T teleports, P pauses, S saves, R restores, Q or Esc quits.

usage: lost-kroz [--mute] [--version]

Saves and high scores are kept in $XDG_STATE_HOME/lost-kroz.
Logging: RUST_LOG=debug lost-kroz 2>lost-kroz.log";

fn main() {
    kroz::front::main(kroz::front::GameInfo {
        id: kroz::lost::ID,
        title: kroz::lost::TITLE,
        help: HELP,
        run: |d| {
            let mut g = kroz::lost::Lost::new(d);
            kroz::lost::play(&mut g);
        },
    });
}
