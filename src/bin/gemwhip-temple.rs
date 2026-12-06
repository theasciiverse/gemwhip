//! Temple of Gemwhip (Scott Miller, 1989).

const HELP: &str = "gemwhip-temple: Temple of Gemwhip (Scott Miller, 1989)

Twenty chambers of gems, whips, spells and creatures, down to the Holy
Grail. Arrows (and Home, PgUp, End, PgDn for the diagonals) or U I O J K N M ,
move; W whips, T teleports, P pauses, S saves, R restores, Q or Esc quits.

usage: gemwhip-temple [--mute] [--version]

Saves and high scores are kept in $XDG_STATE_HOME/gemwhip-temple.
Logging: RUST_LOG=debug gemwhip-temple 2>gemwhip-temple.log";

fn main() {
    gemwhip::front::main(gemwhip::front::GameInfo {
        id: gemwhip::temple::ID,
        title: gemwhip::temple::TITLE,
        help: HELP,
        run: gemwhip::temple::run,
    });
}
