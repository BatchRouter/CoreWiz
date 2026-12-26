//! Showing files and folders in the file manager of the system.
//!
//! Paths are not trusted. None becomes part of a command line that a shell or
//! a program splits: Windows gets an ID list, macOS and Linux get one argument
//! or an escaped address. A relative path counts from the current folder.
//!
//! Both functions can take seconds, so call them away from the window's thread.

use std::io;
use std::path::{Path, PathBuf};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as system;
#[cfg(not(any(windows, target_os = "macos")))]
mod unix;
#[cfg(not(any(windows, target_os = "macos")))]
use unix as system;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;

/// Opens a folder. Anything that is not a folder is an error, so that this
/// never starts a file.
pub fn folder(path: &Path) -> io::Result<()> {
    let path = std::path::absolute(path)?;
    if !path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the folder is no longer there",
        ));
    }
    system::folder(&path)
}

/// Opens the folder that holds a file or folder, with that item selected.
///
/// Linux desktops without the file manager interface open the folder and
/// select nothing.
pub fn file(path: &Path) -> io::Result<()> {
    let path = existing(path)?;
    system::file(&path)
}

/// Asked for something that is gone, a file manager can show an unrelated
/// folder.
fn existing(path: &Path) -> io::Result<PathBuf> {
    let path = std::path::absolute(path)?;
    // A link that points nowhere is still there to show.
    path.symlink_metadata()?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_gone_or_not_a_folder_opens_nothing() {
        let fixture = tempfile::tempdir().unwrap();
        let program = fixture.path().join("Report.exe");
        std::fs::write(&program, "x").unwrap();
        for path in [&program, &fixture.path().join("gone"), &PathBuf::new()] {
            assert!(folder(path).is_err(), "{path:?}");
        }
        assert!(file(&fixture.path().join("gone")).is_err());
        assert!(file(Path::new("")).is_err());
    }
}
