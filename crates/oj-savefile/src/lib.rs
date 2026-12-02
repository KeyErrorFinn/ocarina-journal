//! Read-only reader for Longshot's Ocarina of Time `progress.sav`.
//!
//! Layout (from Longshot PR #1401's documentation, checked here against a real save): little-endian;
//! `u32` magic `0x01020304`, `u32` revision, `u32` data offset; a flag table at `0x28` of 8-byte
//! `{hash, value}` entries (an entry `{0, k}` closes group `k`; the last entry has hash `0xA3DB7114`
//! and its value is the offset of the key list); then a sorted list of `u64` keys that are true.
//!
//! This crate **never writes**. Flag names are hashes (`MurmurHash3_x86_32`, seed 0, of the UTF-8 name);
//! the file holds no names, so only the flags listed in [`known`] are given a meaning here.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::Serialize;

pub const MAGIC: u32 = 0x0102_0304;
pub const TAIL_HASH: u32 = 0xA3DB_7114;
const TABLE: usize = 0x28;
pub const MAX_FILE: usize = 4 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("not a progress.sav (bad magic)")]
    BadMagic,
    #[error("file is damaged or being written: {0}")]
    Damaged(&'static str),
    #[error("file is larger than {MAX_FILE} bytes")]
    TooLarge,
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// `MurmurHash3_x86_32`, seed 0.
pub fn murmur3_32(data: &[u8]) -> u32 {
    const C1: u32 = 0xcc9e_2d51;
    const C2: u32 = 0x1b87_3593;
    let mut h = 0u32;
    let mut chunks = data.chunks_exact(4);
    for c in &mut chunks {
        let mut k = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        k = k.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
        h ^= k;
        h = h.rotate_left(13).wrapping_mul(5).wrapping_add(0xe654_6b64);
    }
    let r = chunks.remainder();
    if !r.is_empty() {
        let mut k = 0u32;
        for (i, b) in r.iter().enumerate() {
            k |= (*b as u32) << (8 * i);
        }
        k = k.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
        h ^= k;
    }
    h ^= data.len() as u32;
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

pub fn flag_hash(name: &str) -> u32 {
    murmur3_32(name.as_bytes())
}

/// Flags whose meaning is established. Anything else stays an anonymous hash.
pub mod known {
    use super::flag_hash;

    pub const RUPEES: &str = "PlayerStatus.CurrentRupee";
    pub const LIFE: &str = "PlayerStatus.Life";
    pub const MAX_LIFE: &str = "PlayerStatus.MaxLife";
    /// The Gold Skulltula token count. The **name is unknown**: the hash was found by diffing a save
    /// before and after collecting a token (54 -> 55, matching the pause menu) and agrees with the count
    /// that Longshot's save-editor report derives independently (55). Unverified beyond that one slot.
    pub const GOLD_SKULLTULAS_HASH: u32 = 0x0473_5978;

    pub fn rupees() -> u32 {
        flag_hash(RUPEES)
    }
    pub fn life() -> u32 {
        flag_hash(LIFE)
    }
    pub fn max_life() -> u32 {
        flag_hash(MAX_LIFE)
    }
}

#[derive(Debug, Clone)]
pub struct Save {
    pub revision: u32,
    raw: Vec<u8>,
    words: HashMap<u32, u32>,
    /// Keys that are true (one per placed object: chest, Gold Skulltula, heart piece ...).
    pub true_keys: Vec<u64>,
}

impl Save {
    pub fn parse(b: &[u8]) -> Result<Self, Error> {
        if b.len() > MAX_FILE {
            return Err(Error::TooLarge);
        }
        let u32_at = |o: usize| -> Result<u32, Error> {
            b.get(o..o + 4).map(|s| u32::from_le_bytes(s.try_into().unwrap())).ok_or(Error::Damaged("truncated"))
        };
        if u32_at(0)? != MAGIC {
            return Err(Error::BadMagic);
        }
        let revision = u32_at(4)?;
        let start = u32_at(8)? as usize;
        if start <= TABLE || start > b.len() {
            return Err(Error::Damaged("data offset out of range"));
        }
        let mut words = HashMap::new();
        let mut o = TABLE;
        // The flag table runs to the data section; a progress file ends it with the tail entry that points at the key list.
        let mut key_off = None;
        while o + 8 <= start {
            let (h, v) = (u32_at(o)?, u32_at(o + 4)?);
            o += 8;
            if h == TAIL_HASH {
                key_off = Some(v as usize);
                break;
            }
            if h != 0 {
                words.insert(h, v);
            }
        }
        let mut true_keys = Vec::new();
        if let Some(key_off) = key_off {
            if key_off < o || key_off > b.len() {
                return Err(Error::Damaged("key list offset out of range"));
            }
            let mut k = key_off;
            loop {
                let Some(s) = b.get(k..k + 8) else { return Err(Error::Damaged("key list not terminated")) };
                let x = u64::from_le_bytes(s.try_into().unwrap());
                if x == 0 {
                    break;
                }
                true_keys.push(x);
                k += 8;
            }
        }
        Ok(Self { revision, raw: b.to_vec(), words, true_keys })
    }

    pub fn read(path: &Path) -> Result<Self, Error> {
        let b = std::fs::read(path)?;
        Self::parse(&b)
    }

    pub fn get(&self, hash: u32) -> Option<u32> {
        self.words.get(&hash).copied()
    }

    /// A Float flag's value (stored in the table word itself).
    pub fn get_f32(&self, hash: u32) -> Option<f32> {
        self.get(hash).map(f32::from_bits)
    }

    /// A String flag's text (the table value is an offset to NUL-terminated bytes of at most `max`).
    pub fn get_string(&self, hash: u32, max: usize) -> Option<String> {
        let o = self.get(hash)? as usize;
        let s = self.raw.get(o..(o + max).min(self.raw.len()))?;
        let n = s.iter().position(|b| *b == 0).unwrap_or(s.len());
        Some(String::from_utf8_lossy(&s[..n]).into_owned())
    }

    /// A 64-bit flag's value (the table value is an offset to eight bytes).
    pub fn get_u64(&self, hash: u32) -> Option<u64> {
        let o = self.get(hash)? as usize;
        Some(u64::from_le_bytes(self.raw.get(o..o + 8)?.try_into().ok()?))
    }

    /// Is this 64-bit placement key in the file's list of keys that are true?
    pub fn has_key(&self, key: u64) -> bool {
        self.true_keys.binary_search(&key).is_ok()
    }

    pub fn flag_count(&self) -> usize {
        self.words.len()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SlotSummary {
    pub slot: String,
    pub modified_ms: Option<u64>,
    pub rupees: Option<u32>,
    pub life: Option<u32>,
    pub max_life: Option<u32>,
    pub gold_skulltulas: Option<u32>,
    pub true_keys: usize,
}

impl SlotSummary {
    pub fn of(slot: &str, modified: Option<SystemTime>, save: &Save) -> Self {
        Self {
            slot: slot.to_string(),
            modified_ms: modified
                .and_then(|m| m.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64),
            rupees: save.get(known::rupees()),
            life: save.get(known::life()),
            max_life: save.get(known::max_life()),
            gold_skulltulas: save.get(known::GOLD_SKULLTULAS_HASH),
            true_keys: save.true_keys.len(),
        }
    }
}

/// Longshot's launcher data root (the same path its `--user` option accepts).
pub fn default_data_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    return Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Longshot"));
    #[cfg(unix)]
    {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))?;
        Some(base.join("longshot"))
    }
}

/// The newer launcher's data folder, which holds `versions` and `profiles` [V: LongshotLauncher's `docs/paths.md` at
/// commit 50f0cb2].
pub fn launcher_install_data() -> Option<PathBuf> {
    #[cfg(windows)]
    return Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Longshot").join("data"));
    #[cfg(unix)]
    return default_data_dir();
}

/// Where the launchers keep their own settings.
pub fn launcher_settings_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    return Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("LongshotLauncher"));
    #[cfg(unix)]
    return Some(default_data_dir()?.join("launcher"));
}

/// A data folder chosen in the launcher's settings.
fn chosen_launcher_data() -> Option<PathBuf> {
    let raw = std::fs::read(launcher_settings_dir()?.join("launcher-settings.json")).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&raw).ok()?;
    value["dataFolder"].as_str().map(PathBuf::from).filter(|p| p.is_absolute())
}

/// A folder and the places under it that hold saves of their own: each launcher profile's `saves`, and the `profile`
/// beside a version run by itself.
fn with_profiles(data: PathBuf) -> Vec<PathBuf> {
    let mut out = vec![data.join("profile").join("saves"), data.join("saves")];
    let profiles = std::fs::read_dir(data.join("profiles")).into_iter().flatten().flatten();
    out.extend(profiles.map(|p| p.path().join("saves")));
    out.push(data);
    out
}

/// The save roots under the data folder: the saves, and the game's working copy of them (see [`most_active`]).
const SAVE_ROOTS: [&str; 2] = ["save", "save-work"];

/// The first user folder (by name) under `root`.
fn first_user(root: &Path) -> Option<PathBuf> {
    let mut users: Vec<_> = std::fs::read_dir(root).ok()?.flatten().filter(|e| e.path().is_dir()).collect();
    users.sort_by_key(|e| e.file_name());
    users.into_iter().next().map(|e| e.path())
}

/// The time of the newest `slot_NN/progress.sav` in a user folder.
fn newest_progress(user: &Path) -> Option<std::time::SystemTime> {
    std::fs::read_dir(user)
        .ok()?
        .flatten()
        .filter_map(|e| std::fs::metadata(e.path().join("progress.sav")).and_then(|m| m.modified()).ok())
        .max()
}

/// The save folder in use under Longshot's data folder. `OJ_SAVE_DIR` selects one explicitly.
pub fn default_save_dir() -> Option<PathBuf> {
    default_save_dir_near(None)
}

/// Like [`default_save_dir`], but also looks where Longshot's launcher keeps portable saves relative to the game
/// folder `game` (a few folders above the build) and in its per-user install folder. The folder whose saves changed
/// most recently wins, so a stale copy in the data folder doesn't hide the ones the game is writing now.
pub fn default_save_dir_near(game: Option<&Path>) -> Option<PathBuf> {
    default_save_dir_among(game, &[])
}

/// [`default_save_dir_near`], with further user save folders found some other way to choose among.
pub fn default_save_dir_among(game: Option<&Path>, more: &[PathBuf]) -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("OJ_SAVE_DIR").map(PathBuf::from).filter(|p| p.is_dir()) {
        return Some(dir);
    }
    let mut roots: Vec<PathBuf> = default_data_dir().into_iter().collect();
    roots.extend(launcher_install_data());
    roots.extend(chosen_launcher_data());
    // Some installs keep versions and profiles in the launcher's settings folder itself [I: one player's report].
    roots.extend(launcher_settings_dir());
    roots.extend(launcher_data_roots(game));
    most_active(roots.into_iter().flat_map(with_profiles).flat_map(|r| users_of(&r)).chain(more.iter().cloned()))
}

/// Where a Longshot launcher can keep its data apart from the data folder [I: layout seen in a third-party tracker's
/// lookup code and in one player's report, not in Longshot's own documentation]. The launcher puts builds under
/// `<launcher>/LongshotLauncher-data/builds/<channel>/<version>` and the saves in `LongshotLauncher-data/user`, so the
/// saves sit a few folders above the build.
fn launcher_data_roots(game: Option<&Path>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    // The game folder itself too: a build started directly keeps its saves in `<game>/user/save/<id>`.
    for above in game.into_iter().flat_map(|g| g.ancestors().take(5)) {
        out.push(above.to_path_buf());
        out.push(above.join("user"));
        out.push(above.join("LongshotLauncher-data"));
        out.push(above.join("LongshotLauncher-data").join("user"));
    }
    #[cfg(windows)]
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let data = PathBuf::from(local).join("Programs").join("LongshotLauncher").join("LongshotLauncher-data");
        out.push(data.join("user"));
        out.push(data);
    }
    out
}

/// The first user folder of each save root under `data`.
fn users_of(data: &Path) -> Vec<PathBuf> {
    SAVE_ROOTS.iter().filter_map(|r| first_user(&data.join(r))).collect()
}

/// The folder to read for a user save folder, and when it was last in use. The game keeps its saves in `save/<user>`
/// and works on a copy in `save-work/<user>`, which it writes afresh at every start [V: Longshot's `host/nn_fs.c` at
/// commit 77ab34b1, and seen on an install: all slots of the copy dated to the start]. So the saves are read from
/// `save`, while the copy's times still show which of several installs was played last.
fn settled(user: PathBuf) -> (PathBuf, Option<SystemTime>) {
    let sibling = |root: &str| Some(user.parent()?.parent()?.join(root).join(user.file_name()?));
    let in_root = |root: &str| user.parent().and_then(Path::file_name).is_some_and(|n| n == root);
    let (kept, copy) = if in_root("save-work") {
        (sibling("save"), Some(user.clone()))
    } else if in_root("save") {
        (Some(user.clone()), sibling("save-work"))
    } else {
        (Some(user.clone()), None)
    };
    let used = [&kept, &copy].into_iter().flatten().filter_map(|u| newest_progress(u)).max();
    (kept.filter(|k| is_user_dir(k)).unwrap_or(user), used)
}

/// Of several user save folders, the one in use: the one played most recently. `None` if none holds a save.
pub fn most_active(users: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    users.into_iter().map(settled).filter(|(u, _)| is_user_dir(u)).max_by_key(|(_, used)| *used).map(|(u, _)| u)
}

/// Whether `dir` is a user save folder: it holds at least one `slot_NN/progress.sav`.
pub fn is_user_dir(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| e.file_name().to_string_lossy().starts_with("slot_") && e.path().join("progress.sav").is_file())
}

/// Turns a folder the player points at into the user save folder to read. It can be the user folder itself, a `save`
/// or `save-work` folder, or Longshot's data folder (the one that holds them). Where several fit, the one played most
/// recently wins. `None` if nothing under it holds a `slot_NN/progress.sav`.
pub fn resolve_save_dir(chosen: &Path) -> Option<PathBuf> {
    if is_user_dir(chosen) {
        return most_active([chosen.to_path_buf()]);
    }
    let mut found: Vec<PathBuf> = [first_user(chosen)].into_iter().flatten().collect();
    found.extend(with_profiles(chosen.to_path_buf()).iter().flat_map(|root| users_of(root)));
    most_active(found)
}

/// The launcher profile a user save folder belongs to (`<profile>/saves/save/<user>`).
pub fn profile_of(user: &Path) -> Option<PathBuf> {
    let saves = data_dir_of(user)?;
    let profile = saves.parent()?;
    (saves.file_name()? == "saves" && profile.join("profile.json").is_file()).then(|| profile.to_path_buf())
}

/// The Longshot data folder a user save folder sits in (`<data>/save/<user>`), or `None` for any other layout.
pub fn data_dir_of(user: &Path) -> Option<PathBuf> {
    let root = user.parent()?;
    SAVE_ROOTS
        .iter()
        .any(|r| root.file_name().is_some_and(|n| n == *r))
        .then(|| root.parent().map(Path::to_path_buf))?
}

/// Summaries of every `slot_NN/progress.sav` under a user save folder, newest first. Unreadable or
/// half-written files are skipped (the game may be writing); the next call retries.
pub fn list_slots(user_dir: &Path) -> Vec<SlotSummary> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(user_dir) else { return out };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !name.starts_with("slot_") {
            continue;
        }
        let file = e.path().join("progress.sav");
        let modified = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        if let Ok(save) = Save::read(&file) {
            out.push(SlotSummary::of(&name, modified, &save));
        }
    }
    out.sort_by_key(|a| std::cmp::Reverse(a.modified_ms));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_saves_and_ranks_installs_by_their_working_copies() {
        let root = std::env::temp_dir().join(format!("oj-saveroots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let put = |data: &str, kind: &str, secs: u64| {
            let user = root.join(data).join(kind).join("user0");
            std::fs::create_dir_all(user.join("slot_00")).unwrap();
            let f = std::fs::File::create(user.join("slot_00").join("progress.sav")).unwrap();
            f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs)).unwrap();
            user
        };
        let find = |data: &str| most_active(users_of(&root.join(data)));
        // Only a working copy: it is all there is.
        let copy = put("a", "save-work", 5_000);
        assert_eq!(find("a"), Some(copy.clone()));
        // The saves themselves are read, even while the copy is newer (every start of the game rewrites it).
        let kept = put("a", "save", 1_000);
        assert_eq!(find("a"), Some(kept.clone()));
        assert_eq!(resolve_save_dir(&copy), Some(kept.clone()));
        // Of two installs holding the same saves, the one started last is in use.
        let other = put("b", "save", 1_000);
        put("b", "save-work", 9_000);
        assert_eq!(most_active([kept.clone(), other.clone()]), Some(other.clone()));
        put("a", "save-work", 10_000);
        assert_eq!(most_active([other, copy]), Some(kept));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn finds_the_profile_saves_of_a_portable_launcher_from_its_build() {
        let root = std::env::temp_dir().join(format!("oj-portable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let data = root.join("Longshot").join("Longshot").join("data");
        let game = data.join("versions").join("0123456789abcdef").join("builds").join("default");
        let user = data.join("profiles").join("default").join("saves").join("save").join("user0");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::create_dir_all(user.join("slot_00")).unwrap();
        std::fs::File::create(user.join("slot_00").join("progress.sav")).unwrap();
        let found: Vec<_> =
            launcher_data_roots(Some(&game)).into_iter().flat_map(with_profiles).flat_map(|r| users_of(&r)).collect();
        assert!(found.contains(&user), "{found:?}");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn resolves_a_chosen_folder_at_any_level() {
        let data = std::env::temp_dir().join(format!("oj-resolve-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let user = data.join("save").join("user0");
        std::fs::create_dir_all(user.join("slot_00")).unwrap();
        std::fs::File::create(user.join("slot_00").join("progress.sav")).unwrap();
        assert_eq!(resolve_save_dir(&user), Some(user.clone()));
        assert_eq!(resolve_save_dir(&data.join("save")), Some(user.clone()));
        assert_eq!(resolve_save_dir(&data), Some(user.clone()));
        std::fs::create_dir_all(data.join("elsewhere")).unwrap();
        assert_eq!(resolve_save_dir(&data.join("elsewhere")), None);
        assert_eq!(resolve_save_dir(&data.join("missing")), None);
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn finds_saves_kept_above_the_build_by_the_launcher() {
        let root = std::env::temp_dir().join(format!("oj-launcher-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let data = root.join("LongshotLauncher-data");
        let game = data.join("builds").join("stable").join("v3.1.1");
        std::fs::create_dir_all(&game).unwrap();
        let slot = data.join("user").join("save").join("user0").join("slot_00");
        std::fs::create_dir_all(&slot).unwrap();
        std::fs::File::create(slot.join("progress.sav")).unwrap();
        let found: Vec<_> = launcher_data_roots(Some(&game)).iter().flat_map(|r| users_of(r)).collect();
        assert!(found.contains(&data.join("user").join("save").join("user0")), "{found:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Build a minimal valid save: given words, given true keys.
    fn build(words: &[(u32, u32)], keys: &[u64]) -> Vec<u8> {
        let mut b = vec![0u8; TABLE];
        b[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        b[4..8].copy_from_slice(&7u32.to_le_bytes());
        for (h, v) in words {
            b.extend_from_slice(&h.to_le_bytes());
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&1u32.to_le_bytes()); // closes group 1
        let key_off = (b.len() + 8) as u32;
        b.extend_from_slice(&TAIL_HASH.to_le_bytes());
        b.extend_from_slice(&key_off.to_le_bytes());
        let start = b.len() as u32; // the data section starts after the table
        b[8..12].copy_from_slice(&start.to_le_bytes());
        for k in keys {
            b.extend_from_slice(&k.to_le_bytes());
        }
        b.extend_from_slice(&0u64.to_le_bytes());
        b
    }

    #[test]
    fn murmur_known_vectors() {
        assert_eq!(murmur3_32(b""), 0);
        assert_eq!(murmur3_32(b"test"), 0xba6b_d213);
        assert_eq!(murmur3_32(b"Hello, world!"), 0xc036_3e43);
    }

    /// The rupee flag's hash, taken from a real save and from the bridge's own flag watch, equals the hash of its name.
    #[test]
    fn rupee_name_hashes_to_the_hash_seen_in_a_real_save() {
        assert_eq!(flag_hash(known::RUPEES), 0xa779_21d7);
    }

    #[test]
    fn parses_words_and_keys() {
        let b = build(&[(known::rupees(), 943), (known::GOLD_SKULLTULAS_HASH, 55)], &[3, 9, 40]);
        let s = Save::parse(&b).unwrap();
        assert_eq!(s.revision, 7);
        assert_eq!(s.get(known::rupees()), Some(943));
        assert_eq!(s.get(known::GOLD_SKULLTULAS_HASH), Some(55));
        assert_eq!(s.true_keys, vec![3, 9, 40]);
        let sum = SlotSummary::of("slot_01", None, &s);
        assert_eq!((sum.rupees, sum.gold_skulltulas, sum.true_keys), (Some(943), Some(55), 3));
    }

    #[test]
    fn rejects_bad_and_truncated_files() {
        assert!(matches!(Save::parse(&[0; 64]), Err(Error::BadMagic)));
        let mut b = build(&[(1, 2)], &[5]);
        b.truncate(b.len() - 8); // lose the terminator
        assert!(matches!(Save::parse(&b), Err(Error::Damaged(_))));
        assert!(Save::parse(&b[..10]).is_err());
    }

    /// Optional: `OJ_TEST_SAVE=<progress.sav>` checks a real file (never shipped).
    #[test]
    fn real_save_if_provided() {
        let Some(p) = std::env::var_os("OJ_TEST_SAVE") else { return };
        let s = Save::read(Path::new(&p)).unwrap();
        assert!(s.flag_count() > 1000);
        assert!(s.get(known::rupees()).is_some());
    }

    #[test]
    fn finds_the_saves_of_a_launcher_profile() {
        let data = std::env::temp_dir().join(format!("oj-profiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let profile = data.join("profiles").join("default");
        let user = profile.join("saves").join("save").join("user0");
        std::fs::create_dir_all(user.join("slot_00")).unwrap();
        std::fs::write(user.join("slot_00").join("progress.sav"), b"x").unwrap();
        std::fs::write(profile.join("profile.json"), b"{}").unwrap();
        assert_eq!(resolve_save_dir(&data), Some(user.clone()));
        assert_eq!(resolve_save_dir(&profile), Some(user.clone()));
        assert_eq!(profile_of(&user), Some(profile));
        assert_eq!(profile_of(&data.join("save").join("user0")), None);
        std::fs::remove_dir_all(data).unwrap();
    }
}
