//! Where a game folder's files are. Older Longshot builds unpack them into `<game>/romfs`. Newer ones copy nothing:
//! they write `longshot_romfs.idx`, which says where each file sits inside the player's own `.nup` (an already
//! decrypted dump), and the game reads them from there. Both are read here, and only read.
//!
//! The index's layout, all little-endian [V: Longshot's source at commit 7efa670,
//! `builder/crates/game-files/src/romfs.rs` and `host/romfs_index.c`]:
//!
//! ```text
//! 0x00 "LSRI"   0x04 u32 version (1)   0x08 u32 entries   0x10 u64 the .nup's size
//! 0x18 [32] the .nup's TOC SHA-256 (also in the .nup's header at 0x18)
//! 0x38 u32 the .nup path's length   0x3c u32 the names' size   0x40 the path (UTF-8), zeros to a multiple of 8
//! entries of 32 bytes, sorted by name: u64 offset in the .nup, u64 size, u64 stored size, u32 name offset,
//!     u16 name length, u8 codec (0 as it is, 1 one zstd frame), u8 0
//! the names: paths under the romfs with "/"
//! ```

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::Error;

const INDEX_FILE: &str = "longshot_romfs.idx";
const HEADER: usize = 0x40;
const ENTRY: usize = 32;
/// The largest index read, and the largest file one may name (Longshot's own limit for a packed one).
const MAX_INDEX: u64 = 256 << 20;
const MAX_FILE: u64 = 1 << 30;

/// The index of a game folder: in `data/` in the newest layout, else beside the game.
fn index_file(game: &Path) -> Option<PathBuf> {
    // The `data` folder of a newest-layout build has the index in it, but is not the game folder.
    let flat = game.file_name().is_none_or(|n| n != "data").then(|| game.join(INDEX_FILE));
    [Some(game.join("data").join(INDEX_FILE)), flat].into_iter().flatten().find(|p| p.is_file())
}

/// The unpacked RomFS of a game folder, or the folder itself when it is one.
fn romfs_folder(game: &Path) -> Option<PathBuf> {
    [game.join("romfs"), game.to_path_buf()].into_iter().find(|p| p.join("GameData").is_dir())
}

/// Whether this folder has game files the app can read: an unpacked RomFS, or an index into the player's `.nup`.
pub fn holds_game(dir: &Path) -> bool {
    romfs_folder(dir).is_some() || index_file(dir).is_some()
}

/// A game folder's files.
pub(crate) enum Source {
    Folder(PathBuf),
    Packed(Packed),
}

impl Source {
    pub(crate) fn open(game: &Path) -> Result<Self, Error> {
        // An unpacked folder goes first, as the game itself takes it.
        if let Some(root) = romfs_folder(game) {
            return Ok(Source::Folder(root));
        }
        match index_file(game) {
            Some(index) => Ok(Source::Packed(Packed::open(&index)?)),
            None => Err(Error::Game(format!(
                "{} holds no game files (no romfs folder and no {INDEX_FILE})",
                game.display()
            ))),
        }
    }

    pub(crate) fn exists(&self, rel: &str) -> bool {
        match self {
            Source::Folder(root) => under(root, rel).is_file(),
            Source::Packed(p) => p.find(rel).is_some(),
        }
    }

    pub(crate) fn raw(&self, rel: &str) -> Result<Vec<u8>, Error> {
        match self {
            Source::Folder(root) => {
                std::fs::read(under(root, rel)).map_err(|e| Error::Game(format!("cannot read game file {rel}: {e}")))
            }
            Source::Packed(p) => p.read(rel),
        }
    }

    /// The names in a folder, files and folders, sorted.
    pub(crate) fn list(&self, folder: &str) -> Vec<String> {
        let mut names: Vec<String> = match self {
            Source::Folder(root) => std::fs::read_dir(under(root, folder))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect(),
            Source::Packed(p) => p.list(folder),
        };
        names.sort();
        names.dedup();
        names
    }
}

fn under(root: &Path, rel: &str) -> PathBuf {
    rel.split('/').fold(root.to_path_buf(), |p, s| p.join(s))
}

#[derive(Debug)]
struct Entry {
    name: String,
    offset: u64,
    size: u64,
    stored: u64,
    zstd: bool,
}

pub(crate) struct Packed {
    nup: File,
    /// Sorted by name.
    entries: Vec<Entry>,
}

fn le(bytes: &[u8], at: usize, n: usize) -> u64 {
    bytes[at..at + n].iter().rev().fold(0, |v, b| v << 8 | u64::from(*b))
}

/// Up to `buf.len()` bytes from `offset`, all of them or an error.
fn read_at(file: &File, mut buf: &mut [u8], mut offset: u64) -> std::io::Result<()> {
    while !buf.is_empty() {
        #[cfg(unix)]
        let got = std::os::unix::fs::FileExt::read_at(file, buf, offset)?;
        #[cfg(windows)]
        let got = std::os::windows::fs::FileExt::seek_read(file, buf, offset)?;
        if got == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        offset += got as u64;
        buf = &mut buf[got..];
    }
    Ok(())
}

impl Packed {
    fn open(index: &Path) -> Result<Self, Error> {
        let bad = || Error::Game(format!("{} is damaged or of a newer kind than this app reads", index.display()));
        let meta = std::fs::metadata(index).map_err(|_| bad())?;
        if meta.len() < HEADER as u64 || meta.len() > MAX_INDEX {
            return Err(bad());
        }
        let raw = std::fs::read(index).map_err(|e| Error::Game(format!("cannot read {}: {e}", index.display())))?;
        if raw.len() < HEADER || &raw[..4] != b"LSRI" {
            return Err(bad());
        }
        let version = le(&raw, 4, 4);
        if version != 1 {
            return Err(Error::Game(format!(
                "this Longshot build lists its game files in a newer way (version {version}) than this app reads (version 1). Check for an app update"
            )));
        }
        let count = le(&raw, 8, 4) as usize;
        let nup_len = le(&raw, 0x10, 8);
        let path_len = le(&raw, 0x38, 4) as usize;
        let names_len = le(&raw, 0x3c, 4) as usize;
        let table = (HEADER + path_len).div_ceil(8) * 8;
        let names_at = count.checked_mul(ENTRY).and_then(|n| n.checked_add(table)).ok_or_else(bad)?;
        if names_at.checked_add(names_len) != Some(raw.len()) {
            return Err(bad());
        }
        let path = std::str::from_utf8(&raw[HEADER..HEADER + path_len]).map_err(|_| bad())?;
        let names = &raw[names_at..];
        let mut entries: Vec<Entry> = Vec::with_capacity(count);
        for e in raw[table..names_at].chunks_exact(ENTRY) {
            let (offset, size, stored) = (le(e, 0, 8), le(e, 8, 8), le(e, 16, 8));
            let (at, len) = (le(e, 24, 4) as usize, le(e, 28, 2) as usize);
            let zstd = match e[30] {
                0 => false,
                1 => true,
                _ => return Err(bad()),
            };
            let name = at.checked_add(len).and_then(|end| names.get(at..end)).ok_or_else(bad)?;
            let name = std::str::from_utf8(name).map_err(|_| bad())?.to_string();
            let extent = if zstd { stored } else { size };
            if size > MAX_FILE
                || extent > MAX_FILE + (MAX_FILE >> 14)
                || offset.checked_add(extent).is_none_or(|end| end > nup_len)
                || entries.last().is_some_and(|p| p.name >= name)
            {
                return Err(bad());
            }
            entries.push(Entry { name, offset, size, stored, zstd });
        }
        let nup_path = Path::new(path);
        let moved = || {
            Error::Game(format!(
                "the game reads its files from {path}, which isn't there any more or has changed. Build the game again in Longshot"
            ))
        };
        let nup = File::open(nup_path).map_err(|_| moved())?;
        let mut hash = [0u8; 32];
        if nup.metadata().map_err(|_| moved())?.len() != nup_len
            || read_at(&nup, &mut hash, 0x18).is_err()
            || hash != raw[0x18..0x38]
        {
            return Err(moved());
        }
        Ok(Packed { nup, entries })
    }

    fn find(&self, rel: &str) -> Option<&Entry> {
        self.entries.binary_search_by(|e| e.name.as_str().cmp(rel)).ok().map(|i| &self.entries[i])
    }

    fn read(&self, rel: &str) -> Result<Vec<u8>, Error> {
        let e = self.find(rel).ok_or_else(|| Error::Game(format!("the game files have no {rel}")))?;
        let fail = |why: String| Error::Game(format!("cannot read game file {rel}: {why}"));
        let mut data = vec![0u8; if e.zstd { e.stored } else { e.size } as usize];
        read_at(&self.nup, &mut data, e.offset).map_err(|err| fail(err.to_string()))?;
        if !e.zstd {
            return Ok(data);
        }
        let mut out = Vec::new();
        zstd::stream::read::Decoder::new(data.as_slice())
            .and_then(|d| d.take(e.size + 1).read_to_end(&mut out))
            .map_err(|err| fail(err.to_string()))?;
        if out.len() as u64 != e.size {
            return Err(fail("it didn't unpack to its listed size".into()));
        }
        Ok(out)
    }

    fn list(&self, folder: &str) -> Vec<String> {
        let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
        let from = self.entries.partition_point(|e| e.name.as_str() < prefix.as_str());
        self.entries[from..]
            .iter()
            .map_while(|e| e.name.strip_prefix(&prefix))
            .filter_map(|rest| rest.split('/').next().map(str::to_string))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up `.nup` (a header with a hash at 0x18, then the files' bytes) and the index of it.
    fn build(dir: &Path, files: &[(&str, &[u8], bool)]) {
        let mut nup = vec![0u8; 0x80];
        nup[0x18..0x38].copy_from_slice(&[7; 32]);
        let (mut table, mut names) = (Vec::new(), Vec::new());
        for (name, content, packed) in files {
            let stored = if *packed { zstd::stream::encode_all(*content, 1).unwrap() } else { content.to_vec() };
            for v in [nup.len() as u64, content.len() as u64, stored.len() as u64] {
                table.extend_from_slice(&v.to_le_bytes());
            }
            table.extend_from_slice(&(names.len() as u32).to_le_bytes());
            table.extend_from_slice(&(name.len() as u16).to_le_bytes());
            table.extend_from_slice(&[u8::from(*packed), 0]);
            names.extend_from_slice(name.as_bytes());
            nup.extend_from_slice(&stored);
        }
        let nup_path = dir.join("made-up.nup");
        let path = nup_path.to_str().unwrap();
        let mut index = b"LSRI".to_vec();
        for v in [1u32, files.len() as u32, 0] {
            index.extend_from_slice(&v.to_le_bytes());
        }
        index.extend_from_slice(&(nup.len() as u64).to_le_bytes());
        index.extend_from_slice(&[7; 32]);
        index.extend_from_slice(&(path.len() as u32).to_le_bytes());
        index.extend_from_slice(&(names.len() as u32).to_le_bytes());
        index.extend_from_slice(path.as_bytes());
        index.resize(index.len().div_ceil(8) * 8, 0);
        index.extend_from_slice(&table);
        index.extend_from_slice(&names);
        std::fs::create_dir_all(dir.join("data")).unwrap();
        std::fs::write(dir.join("data").join(INDEX_FILE), index).unwrap();
        std::fs::write(nup_path, nup).unwrap();
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("oj-romfs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reads_files_in_place_through_the_index() {
        let dir = temp("read");
        let long = vec![3u8; 5000];
        build(
            &dir,
            &[("GameData/a.byml", b"plain", false), ("Pack/Actor/b.pack", &long, true), ("Pack/c", b"", false)],
        );
        assert!(holds_game(&dir) && !holds_game(&dir.join("data")));
        let source = Source::open(&dir).unwrap();
        assert_eq!(source.raw("GameData/a.byml").unwrap(), b"plain");
        assert_eq!(source.raw("Pack/Actor/b.pack").unwrap(), long);
        assert!(source.exists("Pack/c") && !source.exists("Pack/Actor") && !source.exists("GameData/z"));
        assert_eq!(source.list("Pack"), ["Actor", "c"]);
        assert_eq!(source.list(""), ["GameData", "Pack"]);
        assert!(source.list("Nothing").is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn says_when_the_nup_changed_or_the_index_is_damaged() {
        let dir = temp("changed");
        build(&dir, &[("GameData/a", b"x", false)]);
        let nup = dir.join("made-up.nup");
        let mut bytes = std::fs::read(&nup).unwrap();
        bytes[0x18] ^= 1;
        std::fs::write(&nup, bytes).unwrap();
        assert!(Source::open(&dir).err().unwrap().to_string().contains("changed"));
        let index = dir.join("data").join(INDEX_FILE);
        let mut bytes = std::fs::read(&index).unwrap();
        bytes.truncate(bytes.len() - 1);
        std::fs::write(&index, bytes).unwrap();
        assert!(Source::open(&dir).err().unwrap().to_string().contains("damaged"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
