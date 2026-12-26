//! Writing a file so that it is there whole or not at all.
//!
//! The bytes go to a new file in the same folder, which is flushed to the disk
//! and then takes the name. When anything fails, the new file is removed and
//! what was there stays. The folder must exist.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use tempfile::{Builder, NamedTempFile};

/// Unix permissions of a new file, before the umask.
const PRIVATE: u32 = 0o600;
const ORDINARY: u32 = 0o666;

/// Writes `contents` to `path`, over what is there.
///
/// An existing file keeps its permissions. A new one can be read by this
/// account only. A link at `path` is replaced by a file, not followed; give the
/// resolved path to write to the file it points at.
pub fn replace(path: &Path, contents: &[u8]) -> io::Result<()> {
    replace_with(path, |file| file.write_all(contents))
}

/// [`replace`] for contents that `write` produces piece by piece. An error
/// from `write` leaves `path` as it was.
pub fn replace_with(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let mut draft = draft(path, PRIVATE)?;
    write(draft.as_file_mut())?;
    // Windows permissions come from the folder, and a read-only draft could
    // not be removed there.
    #[cfg(unix)]
    if let Ok(old) = fs::symlink_metadata(path)
        && old.is_file()
    {
        draft.as_file().set_permissions(old.permissions())?;
    }
    draft.as_file().sync_all()?;
    let (file, mut name) = draft.into_parts();
    drop(file);
    // Unlike `persist`, this replaces a file on Windows while another program
    // is reading it. A failure drops the name, which removes the draft.
    fs::rename(&name, path)?;
    name.disable_cleanup(true);
    Ok(())
}

/// Writes `contents` to a new file at `path`. Fails with
/// [`io::ErrorKind::AlreadyExists`] when something has that name already, even
/// when it appeared while writing. The file gets the permissions that the
/// system gives any new file.
pub fn create(path: &Path, contents: &[u8]) -> io::Result<()> {
    create_with(path, |file| file.write_all(contents))
}

/// [`create`] for contents that `write` produces piece by piece.
pub fn create_with(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let mut draft = draft(path, ORDINARY)?;
    write(draft.as_file_mut())?;
    draft.as_file().sync_all()?;
    match draft.persist_noclobber(path) {
        Ok(_) => Ok(()),
        Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => Err(error.error),
        // Not every disk has one step for that: macOS has none on FAT and exFAT.
        Err(error) => claim(error.file, path),
    }
}

/// Gives a finished draft its name on any disk. An empty new file takes the
/// name first, which fails when there is one already, and the draft replaces it.
fn claim(draft: NamedTempFile, path: &Path) -> io::Result<()> {
    drop(File::create_new(path)?);
    let (file, mut name) = draft.into_parts();
    drop(file);
    if let Err(error) = fs::rename(&name, path) {
        let _ = fs::remove_file(path);
        return Err(error);
    }
    name.disable_cleanup(true);
    Ok(())
}

/// A new file beside `path`, removed again unless it takes a name.
fn draft(path: &Path, mode: u32) -> io::Result<NamedTempFile> {
    let folder = match path.parent() {
        Some(folder) if folder.as_os_str().is_empty() => Path::new("."),
        Some(folder) => folder,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the path names no file",
            ));
        }
    };
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, mode);
    #[cfg(not(unix))]
    let _ = mode;
    Builder::new()
        .prefix(".wiz-save-")
        .make_in(folder, |name| options.open(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn replace_writes_new_and_existing_files_and_leaves_no_draft() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        replace(&path, b"one").unwrap();
        // A reader that still has the file open does not stop the next save.
        let reader = File::open(&path).unwrap();
        replace(&path, b"two").unwrap();
        drop(reader);
        assert_eq!(fs::read(&path).unwrap(), b"two");
        assert_eq!(names(folder.path()), ["settings.json"]);
    }

    #[test]
    fn a_failed_write_keeps_the_old_file_and_removes_the_draft() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settings.json");
        fs::write(&path, "old").unwrap();
        let fail = |file: &mut File| {
            file.write_all(b"half")?;
            Err(io::Error::other("full disk"))
        };
        assert!(replace_with(&path, fail).is_err());
        assert!(create_with(&folder.path().join("new"), fail).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        assert_eq!(names(folder.path()), ["settings.json"]);
    }

    #[test]
    fn create_never_overwrites() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("report.txt");
        create(&path, b"first").unwrap();
        let error = create(&path, b"second").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        // A file that appears while writing is kept as well.
        let late = folder.path().join("late.txt");
        let error = create_with(&late, |_| fs::write(&late, "theirs")).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert_eq!(fs::read(&late).unwrap(), b"theirs");
        assert_eq!(names(folder.path()), ["late.txt", "report.txt"]);
    }

    #[test]
    fn a_disk_without_one_step_for_it_never_overwrites_either() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("report.txt");
        let finished = |contents: &[u8]| {
            let mut draft = draft(&path, ORDINARY).unwrap();
            draft.write_all(contents).unwrap();
            draft
        };
        claim(finished(b"first"), &path).unwrap();
        let error = claim(finished(b"second"), &path).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert_eq!(names(folder.path()), ["report.txt"]);
    }

    #[test]
    fn a_missing_folder_and_a_path_without_a_name_are_errors() {
        let folder = tempfile::tempdir().unwrap();
        assert!(replace(&folder.path().join("gone/file"), b"x").is_err());
        assert!(create(Path::new(""), b"x").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn permissions_are_kept_private_or_ordinary() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        let private = folder.path().join("private");
        replace(&private, b"x").unwrap();
        assert_eq!(mode(&private), 0o600);
        for kept in [0o644, 0o400] {
            fs::set_permissions(&private, fs::Permissions::from_mode(kept)).unwrap();
            replace(&private, b"y").unwrap();
            assert_eq!(mode(&private), kept);
        }
        // The umask of the test run is unknown, so compare with a plain file.
        let plain = folder.path().join("plain");
        File::create(&plain).unwrap();
        let created = folder.path().join("created");
        create(&created, b"x").unwrap();
        assert_eq!(mode(&created), mode(&plain));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_replaced_and_its_target_is_left_alone() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("target");
        let link = folder.path().join("link");
        fs::write(&target, "theirs").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert_eq!(
            create(&link, b"x").unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        replace(&link, b"ours").unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_file());
        assert_eq!(fs::read(&target).unwrap(), b"theirs");
    }

    /// The formats of USB sticks, which know no hard links.
    #[cfg(target_os = "macos")]
    #[test]
    fn new_files_can_be_saved_on_fat_and_exfat() {
        use std::process::Command;
        let hdiutil = |arguments: &[&str], path: &Path| {
            let output = Command::new("hdiutil")
                .args(arguments)
                .arg(path)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
        };
        let folder = tempfile::tempdir().unwrap();
        let mut results = Vec::new();
        for format in ["ExFAT", "MS-DOS"] {
            let image = folder.path().join(format).with_extension("dmg");
            let stick = folder.path().join(format);
            fs::create_dir(&stick).unwrap();
            hdiutil(
                &["create", "-size", "40m", "-volname", "WIZ", "-fs", format],
                &image,
            );
            let mount = stick.to_str().unwrap();
            hdiutil(&["attach", "-nobrowse", "-mountpoint", mount], &image);
            let path = stick.join("report.txt");
            let first = create(&path, b"first");
            let second = create(&path, b"second").map_err(|error| error.kind());
            let contents = fs::read(&path).unwrap_or_default();
            hdiutil(&["detach", "-force"], &stick);
            results.push((format, first, second, contents));
        }
        // Checked after both are detached.
        for (format, first, second, contents) in results {
            assert!(first.is_ok(), "{format}: {first:?}");
            assert_eq!(second, Err(io::ErrorKind::AlreadyExists), "{format}");
            assert_eq!(contents, b"first", "{format}");
        }
    }
}
