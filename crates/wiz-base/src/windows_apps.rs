//! The Windows shell, for apps that list the person's folders and open files.
//!
//! Items are given to the shell as ID lists, never as command lines or plain
//! paths. Given a path, the shell can prefer a program, so opening `Report`
//! could run `Report.exe` beside it. An ID list names only an item that exists.

use std::ffi::OsString;
use std::io;
use std::marker::PhantomData;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Component, Path, PathBuf, Prefix};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_NO_ASSOCIATION,
    ERROR_PATH_NOT_FOUND, RPC_E_CHANGED_MODE,
};
use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows_sys::Win32::UI::Shell::Common::ITEMIDLIST;
use windows_sys::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures,
    FOLDERID_Profile, FOLDERID_Videos, SEE_MASK_FLAG_NO_UI, SEE_MASK_IDLIST, SEE_MASK_NOASYNC,
    SHELLEXECUTEINFOW, SHGetKnownFolderPath, SHParseDisplayName, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_sys::core::GUID;

/// A folder that Windows knows by an id, such as `FOLDERID_Downloads`. It is
/// where the person moved it to.
pub fn known_folder(id: &GUID) -> Option<PathBuf> {
    let mut path = null_mut();
    // SAFETY: `path` receives a terminated string that is freed below.
    let status = unsafe { SHGetKnownFolderPath(id, 0, null_mut(), &mut path) };
    if path.is_null() {
        return None;
    }
    // SAFETY: the string is terminated, and it is read before it is freed.
    let folder = (status >= 0).then(|| unsafe {
        let mut length = 0;
        while *path.add(length) != 0 {
            length += 1;
        }
        let wide = std::slice::from_raw_parts(path, length);
        PathBuf::from(OsString::from_wide(wide))
    });
    // SAFETY: the shell allocated the string, and it is not used again.
    unsafe { CoTaskMemFree(path.cast()) };
    folder
}

/// The person's own folders that exist, each with its English name.
pub fn places() -> Vec<(&'static str, PathBuf)> {
    [
        ("Home", &FOLDERID_Profile),
        ("Desktop", &FOLDERID_Desktop),
        ("Documents", &FOLDERID_Documents),
        ("Downloads", &FOLDERID_Downloads),
        ("Pictures", &FOLDERID_Pictures),
        ("Music", &FOLDERID_Music),
        ("Videos", &FOLDERID_Videos),
    ]
    .into_iter()
    .filter_map(|(label, id)| Some((label, known_folder(id).filter(|path| path.is_dir())?)))
    .collect()
}

/// A path as the shell parser takes it: absolute, without `/`, `..` or the
/// `\\?\` prefix.
pub fn shell_path(path: &Path) -> PathBuf {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut parts = path.components();
    let Some(Component::Prefix(prefix)) = parts.next() else {
        return path;
    };
    let mut plain = OsString::new();
    match prefix.kind() {
        Prefix::VerbatimDisk(drive) => plain.push(format!("{}:", char::from(drive))),
        Prefix::VerbatimUNC(server, share) => {
            plain.push(r"\\");
            plain.push(server);
            plain.push(r"\");
            plain.push(share);
        }
        _ => return path,
    }
    plain.push(parts.as_path());
    plain.into()
}

/// Opens a file, program or folder as a double click does. Windows checks
/// downloaded programs on this way.
///
/// `path` must be absolute. Cancel in a Windows prompt is not an error. This
/// can take long, for a share that is away for example.
pub fn open(path: &Path) -> io::Result<()> {
    open_with(path, "open", None)
}

/// [`open`] with what the menu of the item calls the action, such as `runas`,
/// and arguments for a program. The arguments are one Windows command line, so
/// put no text from outside the app in them.
pub fn open_with(path: &Path, verb: &str, arguments: Option<&str>) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(invalid("the path is not absolute"));
    }
    let terminated = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let verb = terminated(verb);
    let arguments = arguments.map(terminated);
    let item = ShellItem::new(path)?;
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        // The calling thread can end right after this, and the app shows errors itself.
        fMask: SEE_MASK_IDLIST | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: verb.as_ptr(),
        lpParameters: arguments.as_ref().map_or(null(), |text| text.as_ptr()),
        nShow: SW_SHOWNORMAL,
        lpIDList: item.id_list.cast(),
        ..Default::default()
    };
    // SAFETY: the texts and the ID list live until the call returns.
    if unsafe { ShellExecuteExW(&mut info) } != 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    // The user chose Cancel in a Windows prompt.
    if error.raw_os_error() == Some(ERROR_CANCELLED as i32) {
        Ok(())
    } else {
        Err(error)
    }
}

/// A sentence for the person about an error from [`open`].
pub fn open_problem(error: &io::Error) -> String {
    let Some(code) = error.raw_os_error() else {
        return format!("Windows could not open the selected item ({error}).");
    };
    match code as u32 {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => {
            "Windows could not find the selected item.".into()
        }
        ERROR_ACCESS_DENIED => "Windows denied access to the selected item.".into(),
        ERROR_NO_ASSOCIATION => "Windows has no default app for the selected item.".into(),
        code => format!("Windows could not open the selected item (0x{code:08X})."),
    }
}

/// Opens the folder of an item in Explorer with the item selected.
#[cfg(feature = "reveal")]
pub(crate) fn select(path: &Path) -> io::Result<()> {
    use windows_sys::Win32::UI::Shell;

    let item = ShellItem::new(path)?;
    // SAFETY: the ID list lives until the call returns.
    let status = unsafe { Shell::SHOpenFolderAndSelectItems(item.id_list, 0, null(), 0) };
    if status < 0 {
        return Err(shell_error(status));
    }
    Ok(())
}

/// COM for this thread while the value lives.
struct Com {
    initialized: bool,
    // COM must be closed on the thread that opened it.
    _thread: PhantomData<*const ()>,
}

impl Com {
    fn new() -> io::Result<Self> {
        let flags = (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32;
        // SAFETY: a successful call is matched by one in `drop`.
        let status = unsafe { CoInitializeEx(null(), flags) };
        // A thread that already uses COM another way can still use the shell.
        if status < 0 && status != RPC_E_CHANGED_MODE {
            return Err(shell_error(status));
        }
        Ok(Self {
            initialized: status >= 0,
            _thread: PhantomData,
        })
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.initialized {
            // SAFETY: this thread initialized COM in `new`.
            unsafe { CoUninitialize() };
        }
    }
}

/// One shell item, named exactly.
struct ShellItem {
    id_list: *mut ITEMIDLIST,
    // Closed after `drop` has freed the list.
    _com: Com,
}

impl ShellItem {
    fn new(path: &Path) -> io::Result<Self> {
        let mut wide: Vec<u16> = shell_path(path).as_os_str().encode_wide().collect();
        // The shell would stop at a zero and name something else.
        if wide.contains(&0) {
            return Err(invalid("the path contains a zero"));
        }
        wide.push(0);
        let com = Com::new()?;
        let mut id_list = null_mut();
        // SAFETY: the path is terminated, and `drop` frees the list.
        let status =
            unsafe { SHParseDisplayName(wide.as_ptr(), null_mut(), &mut id_list, 0, null_mut()) };
        let item = Self { id_list, _com: com };
        if status < 0 || item.id_list.is_null() {
            return Err(shell_error(status));
        }
        Ok(item)
    }
}

impl Drop for ShellItem {
    fn drop(&mut self) {
        // SAFETY: the shell allocated the list, and it is not used again.
        unsafe { CoTaskMemFree(self.id_list.cast()) };
    }
}

fn shell_error(status: i32) -> io::Error {
    // 0x8007xxxx carries a plain Windows error.
    let code = if status as u32 >> 16 == 0x8007 {
        status & 0xFFFF
    } else {
        status
    };
    io::Error::from_raw_os_error(code)
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, reason)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use windows_sys::Win32::UI::Shell::SHGetPathFromIDListW;

    fn item_path(path: &Path) -> OsString {
        let item = ShellItem::new(path).unwrap();
        let mut buffer = [0; 260];
        // SAFETY: the buffer has the length the function writes at most.
        assert_ne!(
            unsafe { SHGetPathFromIDListW(item.id_list, buffer.as_mut_ptr()) },
            0
        );
        let length = buffer.iter().position(|&unit| unit == 0).unwrap();
        OsString::from_wide(&buffer[..length])
    }

    #[test]
    fn shell_items_name_the_exact_file_or_folder() {
        let fixture = tempfile::tempdir().unwrap();
        // The temporary folder can have a short name, which the shell expands.
        let root = fs::canonicalize(fixture.path()).unwrap();
        fs::create_dir(root.join("Report")).unwrap();
        for name in ["Report.exe", "README", "README.exe", "Gone.exe", "a b,c"] {
            fs::write(root.join(name), b"fixture").unwrap();
        }
        for name in ["Report", "Report.exe", "README", "README.exe", "a b,c"] {
            let path = root.join(name);
            assert_eq!(item_path(&path), shell_path(&path).as_os_str(), "{name}");
        }
        let missing = ShellItem::new(&root.join("Gone")).err().unwrap();
        assert_eq!(
            open_problem(&missing),
            "Windows could not find the selected item."
        );
    }

    #[test]
    fn shell_paths_are_plain_windows_paths() {
        for (path, plain) in [
            (r"C:\Files\README", r"C:\Files\README"),
            ("C:/Files/./Old/../README", r"C:\Files\README"),
            (r"\\?\C:\Files\README", r"C:\Files\README"),
            (r"\\?\C:\", r"C:\"),
            (r"\\server\share\README", r"\\server\share\README"),
            (r"\\?\UNC\server\share\README", r"\\server\share\README"),
        ] {
            assert_eq!(shell_path(Path::new(path)).as_os_str(), plain);
        }
    }

    #[test]
    fn relative_paths_and_zeros_open_nothing() {
        for path in [Path::new("notepad.exe"), Path::new("C:\\Windows\0\\x")] {
            let error = open(path).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{path:?}");
        }
    }

    #[test]
    fn the_home_folder_is_among_the_places() {
        let places = places();
        assert!(places.iter().any(|(label, _)| *label == "Home"));
        assert!(places.iter().all(|(_, path)| path.is_absolute()));
    }

    /// Opens windows on the desktop, so it only runs in CI.
    #[test]
    fn opening_an_item_never_starts_a_program_with_a_similar_name() {
        if std::env::var_os("CI").is_none() {
            return;
        }
        let fixture = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(fixture.path()).unwrap();
        fs::create_dir(root.join("Report")).unwrap();
        fs::write(root.join("README"), b"fixture").unwrap();
        let names = ["Report", "README", "Gone"];
        for name in names {
            // Leaves a file behind when it runs.
            fs::write(
                root.join(format!("{name}.bat")),
                "@echo ran> \"%~dpn0.ran\"\r\n",
            )
            .unwrap();
        }
        let opened = names.map(|name| open(&shell_path(&root.join(name))));
        std::thread::sleep(std::time::Duration::from_secs(5));
        let started = names.map(|name| root.join(format!("{name}.ran")).exists());
        assert_eq!(started, [false; 3], "opened: {opened:?}");
        assert!(opened[0].is_ok() && opened[2].is_err(), "{opened:?}");
    }
}
