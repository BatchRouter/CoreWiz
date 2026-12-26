//! Where the settings of the signed-in person are.
//!
//! An app joins its own name to [`base`]. The names are the app's, because some
//! keep an older name or a lower-case one on Linux, and a changed name would
//! lose the settings of the people who have the app.

use std::ffi::OsString;
use std::path::PathBuf;

/// Which of the two Windows folders. Other systems have one for both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    /// `%LOCALAPPDATA%`, which stays on this computer.
    Local,
    /// `%APPDATA%`, which follows the person between the computers of a domain.
    Roaming,
}

/// The folder that holds the settings folders of the person's apps:
/// the chosen Windows folder, `~/Library/Application Support` on macOS, and
/// `$XDG_CONFIG_HOME` or `~/.config` elsewhere. Nothing is created.
///
/// `None` when the system gives no absolute path. A relative one would depend
/// on where the app was started, so it is not used.
pub fn base(base: Base) -> Option<PathBuf> {
    resolve(base, |name| std::env::var_os(name), std::env::home_dir())
}

fn resolve(
    base: Base,
    env: impl Fn(&str) -> Option<OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    let absolute = |path: PathBuf| path.is_absolute().then_some(path);
    let variable = |name: &str| env(name).map(PathBuf::from).and_then(absolute);
    if cfg!(windows) {
        return variable(match base {
            Base::Local => "LOCALAPPDATA",
            Base::Roaming => "APPDATA",
        });
    }
    let under_home = |rest: &str| home.and_then(absolute).map(|home| home.join(rest));
    if cfg!(target_os = "macos") {
        under_home("Library/Application Support")
    } else {
        variable("XDG_CONFIG_HOME").or_else(|| under_home(".config"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(name: &str) -> PathBuf {
        PathBuf::from(if cfg!(windows) { r"C:\" } else { "/" }).join(name)
    }

    fn with(variables: &[(&str, PathBuf)], which: Base, home: Option<PathBuf>) -> Option<PathBuf> {
        let env = |name: &str| {
            variables
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.clone().into_os_string())
        };
        resolve(which, env, home)
    }

    #[cfg(windows)]
    #[test]
    fn windows_has_a_local_and_a_roaming_folder() {
        let variables = [
            ("LOCALAPPDATA", root("local")),
            ("APPDATA", root("roaming")),
        ];
        assert_eq!(with(&variables, Base::Local, None), Some(root("local")));
        assert_eq!(with(&variables, Base::Roaming, None), Some(root("roaming")));
        let relative = [("LOCALAPPDATA", PathBuf::from("local"))];
        assert_eq!(with(&relative, Base::Local, Some(root("home"))), None);
        assert_eq!(with(&[], Base::Roaming, Some(root("home"))), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_uses_application_support_under_home() {
        let folder = Some(root("home").join("Library/Application Support"));
        for which in [Base::Local, Base::Roaming] {
            assert_eq!(with(&[], which, Some(root("home"))), folder);
        }
        assert_eq!(with(&[], Base::Local, Some("home".into())), None);
        assert_eq!(with(&[], Base::Local, None), None);
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn xdg_wins_over_home_only_when_it_is_absolute() {
        let home = || Some(root("home"));
        let set = [("XDG_CONFIG_HOME", root("config"))];
        assert_eq!(with(&set, Base::Local, home()), Some(root("config")));
        assert_eq!(with(&set, Base::Roaming, None), Some(root("config")));
        for value in ["config", ""] {
            let unusable = [("XDG_CONFIG_HOME", PathBuf::from(value))];
            let fallback = Some(root("home").join(".config"));
            assert_eq!(with(&unusable, Base::Local, home()), fallback);
        }
        assert_eq!(with(&[], Base::Local, Some("home".into())), None);
    }
}
