use std::io;
use std::path::Path;

use crate::windows_apps;

pub(super) fn folder(path: &Path) -> io::Result<()> {
    windows_apps::open(path)
}

pub(super) fn file(path: &Path) -> io::Result<()> {
    windows_apps::select(path)
}

/// Opens Explorer windows, so it only runs in CI.
#[cfg(test)]
#[test]
fn explorer_shows_folders_with_commas_and_spaces() {
    if std::env::var_os("CI").is_none() {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    for (name, select) in [("photos,root", false), ("a b, c", true), ("Report", false)] {
        let folder = root.path().join(name);
        std::fs::create_dir(&folder).unwrap();
        if select {
            let item = folder.join(format!("{name}.log"));
            std::fs::write(&item, "x").unwrap();
            super::file(&item).unwrap();
        } else {
            super::folder(&folder).unwrap();
        }
        let script = format!(
            "foreach ($try in 1..40) {{ \
               foreach ($window in (New-Object -ComObject Shell.Application).Windows()) {{ \
                 if ((Split-Path -Leaf $window.Document.Folder.Self.Path) -eq '{name}') {{ $window.Quit(); exit 0 }} \
               }}; Start-Sleep -Milliseconds 500 }}; \
             (New-Object -ComObject Shell.Application).Windows() | % {{ $_.Document.Folder.Self.Path }}; exit 1"
        );
        let output = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .unwrap();
        let shown = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{name} is not shown, only: {shown}"
        );
    }
}
