//! The Kroz games from Apogee's 2009 source release, translated from Turbo
//! Pascal: an emulated PC (`dos`), the code page (`cp437`), a reader for
//! the levels in the Pascal source (`pascal`), the terminal and speaker
//! (`front`, `audio`), and one module per game.

pub mod audio;
pub mod cp437;
pub mod dos;
pub mod front;
pub mod lost;
pub mod crusade;
pub mod temple;
pub mod returnk;
pub mod pascal;
pub mod state;
