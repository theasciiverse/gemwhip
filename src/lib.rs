//! The Gemwhip games: Scott Miller's games from Apogee's 2009 source
//! release, translated from Turbo Pascal: an emulated PC (`dos`), the code
//! page (`cp437`), a reader for the levels in the Pascal source (`pascal`),
//! the terminal and speaker (`front`, `audio`), and one module per game.

pub mod audio;
pub mod cp437;
pub mod dos;
pub mod front;
pub mod lost;
pub mod names;
pub mod crusade;
pub mod temple;
pub mod returnk;
pub mod pascal;
pub mod state;

#[cfg(test)]
mod tests {
    /// The 1990 order and registration screens are cut: no prices, no
    /// mailing address or phone, no appeals for cheques, and no contest
    /// for reporting the secret message, in any game.
    #[test]
    fn no_order_screens() {
        let games = [
            include_str!("lost/mod.rs"),
            include_str!("lost/unit1.rs"),
            include_str!("lost/moves.rs"),
            include_str!("lost/screens.rs"),
            include_str!("returnk/mod.rs"),
            include_str!("returnk/unit.rs"),
            include_str!("returnk/moves.rs"),
            include_str!("returnk/screens.rs"),
            include_str!("temple/mod.rs"),
            include_str!("temple/unit.rs"),
            include_str!("temple/moves.rs"),
            include_str!("temple/screens.rs"),
            include_str!("crusade/mod.rs"),
            include_str!("crusade/unit.rs"),
            include_str!("crusade/moves.rs"),
            include_str!("crusade/screens.rs"),
        ];
        for src in games {
            for gone in ["Garland", "Mayflower", "240-0614", "$7.50", "make checks", "HOW TO REGISTER", "MAY NOT BE DISTRIBUTED", "TREK TRIVIA", "Call for availability", "CERTIFICATE", "certificate", "first 100 players", "this contest"] {
                assert!(!src.contains(gone), "{gone:?} is still in a game");
            }
        }
    }
}
