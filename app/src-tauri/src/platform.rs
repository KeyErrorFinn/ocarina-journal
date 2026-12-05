//! Host paths and executable names. See docs/research/LINUX.md for the upstream evidence behind them.
use std::path::{Path, PathBuf};

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

pub fn data_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("OcarinaJournal");
    #[cfg(unix)]
    let dir = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(home_dir()?.join(".local/share")))?
        .join("ocarina-journal");
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).ok()?;
        // The control socket lives here and Longshot refuses a folder others can write to, so keep it private even
        // when it already existed with looser permissions.
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).ok()?;
    }
    #[cfg(windows)]
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// What the game's program has been called, newest first: `longshot-game` since the Rust rewrite, `longshot` before
/// [V: Longshot's `builder/crates/build-core/src/game_layout.rs` at commit 7bc53f84].
const GAME_PROGRAMS: [&str; 2] = ["longshot-game", "longshot"];

fn program_file(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

/// The game's program: in the game folder itself in newer builds, in its `bin` in older ones.
pub fn game_binary(dir: &Path) -> PathBuf {
    let bin = dir.join("bin");
    let [new, old] = GAME_PROGRAMS.map(program_file);
    [dir.join(&new), bin.join(&new), bin.join(&old), dir.join(&old)]
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or_else(|| bin.join(old))
}

/// Whether the game's program only starts through Longshot's builder, which newer builds insist on.
pub fn needs_builder(program: &Path) -> bool {
    program.file_stem().is_some_and(|s| s.eq_ignore_ascii_case(GAME_PROGRAMS[0]))
}

/// A process name as Longshot's programs are compared: without `.exe`, and in lower case.
fn stem(name: &str) -> String {
    let name = name.to_ascii_lowercase();
    name.strip_suffix(".exe").map(str::to_string).unwrap_or(name)
}

/// Any of Longshot's programs: the game, its builder or its launcher.
pub fn is_longshot_program(name: &str) -> bool {
    stem(name).starts_with("longshot")
}

/// Whether this process means the game is running: the game or the builder that starts it by name, or, under a name
/// not known here, any program but a launcher running from a game folder (`beside_game`).
pub fn is_game_process(name: &str, beside_game: bool) -> bool {
    let stem = stem(name);
    GAME_PROGRAMS.contains(&stem.as_str())
        || (beside_game && stem.starts_with("longshot") && !stem.contains("launcher"))
}

pub fn bridge_endpoint() -> String {
    if let Ok(value) = std::env::var("OJ_PIPE") {
        return value;
    }
    #[cfg(windows)]
    return "longshot".into();
    #[cfg(unix)]
    data_dir().map(|p| p.join("control.sock").to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_game_program_under_either_name() {
        let root = std::env::temp_dir().join(format!("oj-programs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("bin")).unwrap();
        let [new, old] = GAME_PROGRAMS.map(program_file);
        assert_eq!(game_binary(&root), root.join("bin").join(&old));
        std::fs::write(root.join(&old), b"x").unwrap();
        assert_eq!(game_binary(&root), root.join(&old));
        assert!(!needs_builder(&game_binary(&root)));
        std::fs::write(root.join(&new), b"x").unwrap();
        assert_eq!(game_binary(&root), root.join(&new));
        assert!(needs_builder(&game_binary(&root)));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn tells_the_game_from_the_launcher() {
        for name in ["longshot.exe", "Longshot.exe", "longshot-game.exe", "longshot-game"] {
            assert!(is_game_process(name, false), "{name}");
        }
        assert!(is_game_process("longshot-oot.exe", true));
        assert!(!is_game_process("longshot-oot.exe", false));
        for name in ["LongshotLauncher.exe", "LongshotLauncher"] {
            assert!(is_longshot_program(name) && !is_game_process(name, true), "{name}");
        }
        assert!(!is_longshot_program("unrelated-game"));
    }
}
