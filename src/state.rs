//! Where a game keeps its saves and high scores: `$XDG_STATE_HOME/<id>`
//! (`~/.local/state/<id>` when it is unset), `~/Library/Application
//! Support/<id>` on macOS, `%LOCALAPPDATA%\<id>` on Windows. `GEMWHIP_STATE_DIR`
//! overrides it. Tests never get one: their files live in memory.

use std::path::PathBuf;

pub fn dir(id: &str) -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(d) = env("GEMWHIP_STATE_DIR") {
        return Some(d);
    }
    let base = if cfg!(windows) {
        env("LOCALAPPDATA").or_else(|| env("APPDATA"))
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        env("XDG_STATE_HOME").or_else(|| env("HOME").map(|h| h.join(".local/state")))
    };
    let d = base?.join(id);
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_state_dir_in_tests() {
        assert!(super::dir("gemwhip-lost").is_none());
    }
}
