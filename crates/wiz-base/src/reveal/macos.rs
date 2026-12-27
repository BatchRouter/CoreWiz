use std::io;
use std::path::Path;
use std::process::Command;

use objc2_app_kit::NSWorkspace;
use objc2_foundation::NSString;

pub(super) fn folder(path: &Path) -> io::Result<()> {
    // Finder launches an application bundle that it is asked to open. Select
    // bundles in their parent folder instead, links to them included.
    let resolved = path.canonicalize()?;
    if is_package(path) || is_package(&resolved) {
        return file(path);
    }
    open(
        Command::new("/usr/bin/open")
            .args(["-a", "Finder"])
            .arg(path),
    )
}

pub(super) fn file(path: &Path) -> io::Result<()> {
    open(Command::new("/usr/bin/open").arg("-R").arg(path))
}

fn open(command: &mut Command) -> io::Result<()> {
    if command.status()?.success() {
        Ok(())
    } else {
        Err(io::Error::other("Finder could not show this item"))
    }
}

/// A name that cannot be asked about counts as a package.
fn is_package(path: &Path) -> bool {
    path.to_str().is_none_or(|path| {
        NSWorkspace::sharedWorkspace().isFilePackageAtPath(&NSString::from_str(path))
    })
}

#[cfg(test)]
#[test]
fn application_bundles_are_packages_and_plain_folders_are_not() {
    assert!(is_package(Path::new(
        "/System/Library/CoreServices/Finder.app"
    )));
    assert!(!is_package(Path::new("/usr/bin")));
}
