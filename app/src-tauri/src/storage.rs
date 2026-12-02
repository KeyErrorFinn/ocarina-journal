//! Reading and writing the app's own files in its data folder.

use crate::platform;
use serde::Serialize;

pub(crate) fn data_dir() -> Option<std::path::PathBuf> {
    platform::data_dir()
}

pub(crate) fn write_atomic(path: &std::path::Path, bytes: &[u8]) {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, bytes).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

pub(crate) fn load_json<T: serde::de::DeserializeOwned + Default>(name: &str) -> T {
    data_dir()
        .and_then(|d| std::fs::read(d.join(name)).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub(crate) fn store_json<T: Serialize>(name: &str, v: &T) {
    if let (Some(d), Ok(b)) = (data_dir(), serde_json::to_vec(v)) {
        write_atomic(&d.join(name), &b);
    }
}
