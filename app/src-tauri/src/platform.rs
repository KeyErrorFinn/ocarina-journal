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

pub fn check_launcher_appimage(path: &Path) -> Result<(), String> {
    use std::io::Read;
    if !path.is_absolute()
        || !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("appimage"))
        || !path.is_file()
    {
        return Err("Choose an existing Longshot Launcher .AppImage file.".into());
    }
    let mut header = [0; 11];
    std::fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut header))
        .map_err(|_| "Could not read the selected AppImage.".to_string())?;
    if &header[..4] != b"\x7fELF" || !matches!(&header[8..], b"AI\x01" | b"AI\x02") {
        return Err("The selected file is not an AppImage.".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = path.metadata().map_err(|_| "Could not read AppImage permissions.")?.permissions().mode();
        if mode & 0o111 == 0 {
            return Err("Make the Launcher AppImage executable, then choose it again.".into());
        }
    }
    Ok(())
}

/// The Linux launcher's own shortcut entry point, with an explicit build folder.
pub fn launcher_appimage_command(path: &Path, game: &Path, endpoint: &str) -> std::process::Command {
    let mut command = std::process::Command::new(path);
    command.arg("--play").arg(game).env("HOS_CONTROL", endpoint);
    leave_appimage(&mut command);
    command
}

/// Our own AppImage points library, GTK and other search paths at the files packed inside it. A program started from
/// the app must not load those, so take them out of what it inherits. Does nothing outside an AppImage.
pub fn leave_appimage(command: &mut std::process::Command) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let Some(root) = std::env::var("APPDIR").ok().filter(|d| d.starts_with('/')) else { return };
    let vars = std::env::vars_os().filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)));
    for (name, value) in without_appimage(vars, &root) {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
}

/// The variables to change for a program outside the AppImage unpacked at `root`: its new value, or `None` to remove it.
fn without_appimage(vars: impl Iterator<Item = (String, String)>, root: &str) -> Vec<(String, Option<String>)> {
    let root = root.trim_end_matches('/');
    let inside = |p: &str| p.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    vars.filter_map(|(name, value)| {
        // Set by the AppImage's start-up to values that don't name its folder.
        if ["APPIMAGE", "APPDIR", "ARGV0", "OWD", "GTK_THEME", "PYTHONDONTWRITEBYTECODE"].contains(&name.as_str()) {
            return Some((name, None));
        }
        if !value.split(':').any(inside) {
            return None;
        }
        let kept: Vec<&str> = value.split(':').filter(|p| !p.is_empty() && !inside(p)).collect();
        Some((name, (!kept.is_empty()).then(|| kept.join(":"))))
    })
    .collect()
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
    fn passes_the_selected_build_to_the_appimage_as_one_argument() {
        let launcher = Path::new("/home/player/Applications/Longshot Launcher.AppImage");
        let build = Path::new("/home/player/Games/Longshot Build");
        let socket = "/home/player/.local/share/ocarina-journal/control.sock";
        let command = launcher_appimage_command(launcher, build, socket);
        assert_eq!(command.get_program(), launcher);
        assert!(command.get_args().eq([std::ffi::OsStr::new("--play"), build.as_os_str()]));
        assert!(command.get_envs().any(|(key, value)| key == "HOS_CONTROL" && value == Some(socket.as_ref())));
        assert!(check_launcher_appimage(Path::new("choose-a-relative.AppImage")).is_err());
    }

    #[test]
    fn a_started_program_does_not_inherit_our_appimages_paths() {
        let root = "/tmp/.mount_OcarinAbC";
        let vars = [
            ("APPDIR", root.to_string()),
            ("APPIMAGE", "/home/player/Applications/Ocarina.Journal.AppImage".into()),
            ("LD_LIBRARY_PATH", format!("{root}/usr/lib/:{root}/lib/:")),
            ("PATH", format!("{root}/usr/bin/:/usr/local/bin:/usr/bin")),
            ("XDG_DATA_DIRS", format!("{root}/usr/share:/usr/share:/home/player/.local/share/flatpak/exports/share")),
            ("GTK_PATH", format!("{root}//usr/lib/gtk-3.0")),
            ("GTK_THEME", "Adwaita:dark".into()),
            ("HOME", "/home/player".into()),
            ("ELSEWHERE", format!("{root}2/usr/lib")),
        ];
        let changed = without_appimage(vars.into_iter().map(|(k, v)| (k.to_string(), v)), root);
        let expected = [
            ("APPDIR", None),
            ("APPIMAGE", None),
            ("LD_LIBRARY_PATH", None),
            ("PATH", Some("/usr/local/bin:/usr/bin")),
            ("XDG_DATA_DIRS", Some("/usr/share:/home/player/.local/share/flatpak/exports/share")),
            ("GTK_PATH", None),
            ("GTK_THEME", None),
        ];
        assert_eq!(changed, expected.map(|(k, v)| (k.to_string(), v.map(String::from))));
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
