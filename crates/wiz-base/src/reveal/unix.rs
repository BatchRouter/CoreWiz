use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

pub(super) fn folder(path: &Path) -> io::Result<()> {
    if ask_file_manager("ShowFolders", path) {
        return Ok(());
    }
    xdg_open(path)
}

pub(super) fn file(path: &Path) -> io::Result<()> {
    if ask_file_manager("ShowItems", path) {
        return Ok(());
    }
    let holder = path.parent().unwrap_or(path);
    if !holder.is_dir() {
        return Err(io::Error::other("the folder is no longer there"));
    }
    xdg_open(holder)
}

/// Whether a file manager took the request over the session bus.
fn ask_file_manager(method: &str, path: &Path) -> bool {
    Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--timeout",
            "3",
            "--dest",
            "org.freedesktop.FileManager1",
            "--object-path",
            "/org/freedesktop/FileManager1",
            "--method",
        ])
        .arg(format!("org.freedesktop.FileManager1.{method}"))
        .arg(format!("['{}']", file_uri(path)))
        .arg("''")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Escapes every byte that could end the address or the text around it.
fn file_uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    for &byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            uri.push(char::from(byte));
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

fn xdg_open(folder: &Path) -> io::Result<()> {
    launch(
        Command::new("xdg-open")
            .arg(folder)
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
        Duration::from_secs(2),
    )
}

/// `xdg-open` can run the application itself and return only when it closes.
/// Report a failure that comes early and otherwise take the folder as opened.
fn launch(command: &mut Command, wait: Duration) -> io::Result<()> {
    let mut child = command.spawn()?;
    let (send, receive) = mpsc::channel();
    // Waits for the program to end, however late.
    std::thread::spawn(move || {
        let _ = send.send(child.wait());
    });
    if let Ok(status) = receive.recv_timeout(wait)
        && !status?.success()
    {
        return Err(io::Error::other("the desktop could not open this folder"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::time::Instant;

    #[test]
    fn a_file_address_escapes_raw_bytes_and_argument_syntax() {
        let path = Path::new(OsStr::from_bytes(b"/tmp/a b,'#%\xff"));
        assert_eq!(file_uri(path), "file:///tmp/a%20b%2C%27%23%25%FF");
    }

    #[test]
    fn a_handler_that_stays_open_does_not_hold_the_action() {
        let started = Instant::now();
        launch(Command::new("sleep").arg("1"), Duration::from_millis(20)).unwrap();
        assert!(started.elapsed() < Duration::from_millis(900));
        assert!(launch(&mut Command::new("false"), Duration::from_secs(5)).is_err());
    }
}
