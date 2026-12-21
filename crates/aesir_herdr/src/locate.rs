use std::ffi::OsStr;
use std::path::{Path, PathBuf};

const BIN_NAME: &str = if cfg!(windows) { "herdr.exe" } else { "herdr" };

/// Finds the Herdr binary shipped next to Aesir (or the developer override).
/// Never searches `PATH`.
pub fn locate_bundled_herdr(exe_dir: &Path, override_bin: Option<&OsStr>) -> Option<PathBuf> {
    override_bin
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| Some(exe_dir.join(BIN_NAME)).filter(|p| p.is_file()))
}

#[cfg(test)]
#[path = "locate_tests.rs"]
mod tests;
