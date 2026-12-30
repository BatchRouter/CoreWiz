//! Writing a file so that it is there whole or not at all, and giving a file a
//! new name without replacing anything.
//!
//! The bytes go to a new file in the same folder, which is flushed to the disk
//! and then takes the name. When anything fails, the new file is removed and
//! what was there stays. The folder must exist.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use tempfile::{Builder, NamedTempFile, TempPath};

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

/// [`replace_with`] through a link: the file that a link points to gets the
/// contents, and the link stays. Where there is nothing yet, [`create_with`].
///
/// A link that points at nothing is replaced by a file. One that cannot be
/// followed for another reason, such as a folder that may not be read, stays
/// and is an error.
pub fn through_link_with(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let target = match fs::canonicalize(path) {
        Ok(target) => target,
        Err(error)
            if error.kind() != io::ErrorKind::NotFound
                && fs::symlink_metadata(path).is_ok_and(|meta| meta.is_symlink()) =>
        {
            return Err(error);
        }
        // Some Windows drives cannot tell the full path of an ordinary file.
        Err(_) => path.to_owned(),
    };
    if fs::symlink_metadata(&target).is_ok() {
        replace_with(&target, write)
    } else {
        create_with(&target, write)
    }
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
    persist_new(draft.into_temp_path(), path)
}

/// Gives a finished temporary file its name, on any disk, without replacing
/// anything. Fails with [`io::ErrorKind::AlreadyExists`] when the name is
/// taken. The temporary file is removed when this fails.
///
/// Flush the file to the disk first, and stage it in the folder of `path`.
pub fn persist_new(staged: TempPath, path: &Path) -> io::Result<()> {
    match staged.persist_noclobber(path) {
        Ok(()) => Ok(()),
        Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => Err(error.error),
        // Not every disk has one step for that: macOS has none on FAT and exFAT.
        Err(error) => claim(error.path, path),
    }
}

/// An empty new file takes the name first, which fails when there is one
/// already, and the staged file replaces it.
fn claim(mut staged: TempPath, path: &Path) -> io::Result<()> {
    drop(File::create_new(path)?);
    if let Err(error) = fs::rename(&staged, path) {
        let _ = fs::remove_file(path);
        return Err(error);
    }
    staged.disable_cleanup(true);
    Ok(())
}

/// Moves a file or a folder to a new name in one step, only if nothing has
/// that name. Fails with [`io::ErrorKind::AlreadyExists`] when something has.
///
/// Some disks have no such step (NFS, CIFS, FUSE, older ZFS). A file then gets
/// its new name as a hard link, which cannot replace anything either, and the
/// old name is removed; should that fail, the file keeps both. A folder, or a
/// disk without hard links, is refused and nothing changes. It does not move
/// from one disk to another. A NUL in either path returns
/// [`io::ErrorKind::InvalidInput`] before either name is touched.
pub fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    // A native API that expects a terminated string would stop at the first
    // NUL and move a different file. Reject both paths before any fallback.
    if from.as_os_str().as_encoded_bytes().contains(&0)
        || to.as_os_str().as_encoded_bytes().contains(&0)
    {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"));
    }
    rename_step(from, to).or_else(|error| link_instead(error, from, to))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn rename_step(from: &Path, to: &Path) -> io::Result<()> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let from = CString::new(from.as_os_str().as_bytes())?;
    let to = CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both paths are live, NUL-terminated strings.
    #[cfg(target_os = "linux")]
    let failed = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        ) != 0
    };
    // SAFETY: as above.
    #[cfg(target_os = "macos")]
    let failed = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) != 0 };
    if failed {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn rename_step(from: &Path, to: &Path) -> io::Result<()> {
    use windows_sys::Win32::Storage::FileSystem::MoveFileExW;
    let (from, to) = (wide(from)?, wide(to)?);
    // SAFETY: both strings end with a zero and live until the call returns.
    // No flags: nothing is replaced, and nothing is copied to another disk.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn rename_step(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

/// A path as Windows takes it, also past 260 letters.
#[cfg(windows)]
fn wide(path: &Path) -> io::Result<Vec<u16>> {
    use std::os::windows::ffi::OsStrExt;
    let mut full: Vec<u16> = path.as_os_str().encode_wide().collect();
    // From about this length the system wants the long form.
    if full.len() >= 248 {
        full = std::path::absolute(path)?
            .as_os_str()
            .encode_wide()
            .collect();
        let starts = |start: &str| {
            full.iter()
                .copied()
                .take(start.len())
                .eq(start.encode_utf16())
        };
        let (skip, long) = if starts(r"\\?\") {
            (0, "")
        } else if starts(r"\\") {
            (2, r"\\?\UNC\")
        } else {
            (0, r"\\?\")
        };
        full = long
            .encode_utf16()
            .chain(full.into_iter().skip(skip))
            .collect();
    }
    full.push(0);
    Ok(full)
}

fn link_instead(error: io::Error, from: &Path, to: &Path) -> io::Result<()> {
    let unsupported = matches!(
        error.kind(),
        io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
    );
    // macOS answers with this one. Rust 1.92 has no error kind for it there.
    #[cfg(unix)]
    let unsupported = unsupported || error.raw_os_error() == Some(libc::ENOTSUP);
    // Not for a link: macOS would give the file it points at a second name.
    if !unsupported || !fs::symlink_metadata(from).is_ok_and(|meta| meta.is_file()) {
        return Err(error);
    }
    fs::hard_link(from, to)?;
    let _ = fs::remove_file(from);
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
            draft.into_temp_path()
        };
        claim(finished(b"first"), &path).unwrap();
        let error = claim(finished(b"second"), &path).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert_eq!(names(folder.path()), ["report.txt"]);
    }

    #[test]
    fn a_staged_file_takes_only_a_free_name() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("report.txt");
        let staged = |contents: &str| {
            let mut file = NamedTempFile::new_in(folder.path()).unwrap();
            file.write_all(contents.as_bytes()).unwrap();
            file.into_temp_path()
        };
        persist_new(staged("first"), &path).unwrap();
        let error = persist_new(staged("second"), &path).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert!(persist_new(staged("x"), &folder.path().join("gone/x")).is_err());
        assert_eq!(names(folder.path()), ["report.txt"]);
    }

    #[test]
    fn rename_new_rejects_nul_in_either_path_without_moving_the_prefix() {
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str| folder.path().join(name);
        fs::write(at("one"), "kept").unwrap();
        for (from, to) in [("one\0tail", "two"), ("one", "two\0tail")] {
            let error = rename_new(&at(from), &at(to)).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
            assert_eq!(fs::read(at("one")).unwrap(), b"kept");
            assert_eq!(names(folder.path()), ["one"]);
        }
    }

    #[test]
    fn rename_new_moves_files_and_folders_to_free_names_only() {
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str| folder.path().join(name);
        fs::write(at("one"), "one").unwrap();
        fs::write(at("two"), "two").unwrap();
        fs::create_dir(at("full")).unwrap();
        fs::write(at("full/kept"), "kept").unwrap();
        fs::create_dir(at("empty")).unwrap();
        for (from, to) in [
            ("one", "two"),
            ("one", "empty"),
            ("full", "empty"),
            ("full", "two"),
        ] {
            let error = rename_new(&at(from), &at(to)).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists, "{from} {to}");
        }
        rename_new(&at("one"), &at("three")).unwrap();
        rename_new(&at("full"), &at("moved")).unwrap();
        assert_eq!(fs::read(at("two")).unwrap(), b"two");
        assert_eq!(fs::read(at("three")).unwrap(), b"one");
        assert_eq!(fs::read(at("moved/kept")).unwrap(), b"kept");
        assert_eq!(names(folder.path()), ["empty", "moved", "three", "two"]);
        assert!(rename_new(&at("gone"), &at("new")).is_err());
    }

    #[test]
    fn a_disk_without_the_step_links_files_and_refuses_the_rest() {
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str| folder.path().join(name);
        fs::write(at("one"), "one").unwrap();
        fs::write(at("two"), "two").unwrap();
        fs::create_dir(at("folder")).unwrap();
        let cannot = || io::Error::from(io::ErrorKind::Unsupported);
        let taken = link_instead(cannot(), &at("one"), &at("two")).unwrap_err();
        assert_eq!(taken.kind(), io::ErrorKind::AlreadyExists);
        let refused = link_instead(cannot(), &at("folder"), &at("new")).unwrap_err();
        assert_eq!(refused.kind(), io::ErrorKind::Unsupported);
        // Any other failure stays as it was.
        let denied = io::Error::from(io::ErrorKind::PermissionDenied);
        assert!(link_instead(denied, &at("one"), &at("new")).is_err());
        link_instead(cannot(), &at("one"), &at("new")).unwrap();
        assert_eq!(fs::read(at("new")).unwrap(), b"one");
        assert_eq!(names(folder.path()), ["folder", "new", "two"]);
    }

    #[cfg(windows)]
    #[test]
    fn rename_new_takes_long_paths() {
        let folder = tempfile::tempdir().unwrap();
        let deep = folder.path().join("a".repeat(120)).join("b".repeat(120));
        fs::create_dir_all(&deep).unwrap();
        fs::write(deep.join("one"), "one").unwrap();
        rename_new(&deep.join("one"), &deep.join("two")).unwrap();
        assert_eq!(fs::read(deep.join("two")).unwrap(), b"one");
    }

    #[test]
    fn through_a_link_creates_and_replaces() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("report.txt");
        for contents in ["first", "second"] {
            through_link_with(&path, |file| file.write_all(contents.as_bytes())).unwrap();
            assert_eq!(fs::read_to_string(&path).unwrap(), contents);
        }
        assert_eq!(names(folder.path()), ["report.txt"]);
    }

    #[cfg(unix)]
    #[test]
    fn through_a_link_keeps_the_link_and_the_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("target");
        let link = folder.path().join("link");
        fs::write(&target, "old").unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o640)).unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        through_link_with(&link, |file| file.write_all(b"new")).unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read(&target).unwrap(), b"new");
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o640
        );
        // A link to nothing becomes a file.
        fs::remove_file(&target).unwrap();
        through_link_with(&link, |file| file.write_all(b"made")).unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_file());
        assert!(!target.exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_that_cannot_be_followed_is_left_alone() {
        let folder = tempfile::tempdir().unwrap();
        let link = folder.path().join("link");
        // A link to itself fails for everyone, also for root.
        std::os::unix::fs::symlink(&link, &link).unwrap();
        assert!(through_link_with(&link, |file| file.write_all(b"new")).is_err());
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(names(folder.path()), ["link"]);
    }

    #[cfg(unix)]
    #[test]
    fn rename_new_keeps_links_as_links() {
        let folder = tempfile::tempdir().unwrap();
        let at = |name: &str| folder.path().join(name);
        fs::write(at("target"), "theirs").unwrap();
        std::os::unix::fs::symlink(at("target"), at("link")).unwrap();
        std::os::unix::fs::symlink(at("nothing"), at("dangling")).unwrap();
        // A link to nothing has its name all the same.
        let taken = rename_new(&at("target"), &at("dangling")).unwrap_err();
        assert_eq!(taken.kind(), io::ErrorKind::AlreadyExists);
        let cannot = io::Error::from(io::ErrorKind::Unsupported);
        assert!(link_instead(cannot, &at("link"), &at("new")).is_err());
        rename_new(&at("link"), &at("moved")).unwrap();
        assert!(fs::symlink_metadata(at("moved")).unwrap().is_symlink());
        assert_eq!(fs::read(at("target")).unwrap(), b"theirs");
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
