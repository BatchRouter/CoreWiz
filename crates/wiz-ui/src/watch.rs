//! Wakes a window when a file changes. Without this, a window would have to
//! draw itself again and again only to find out.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, SystemTime},
};

use egui::Context;

const EVERY: Duration = Duration::from_millis(500);

/// When a file was written and how long it is. Nothing while it is not there.
type State = Option<(Option<SystemTime>, u64)>;

/// Looks at these files until it is dropped.
pub struct Files {
    changed: Arc<AtomicBool>,
}

impl Files {
    /// Read the files after this call, or a change in between can be missed.
    pub fn new(context: &Context, paths: Vec<PathBuf>) -> Self {
        let changed = Arc::new(AtomicBool::new(false));
        let watched = Arc::downgrade(&changed);
        let context = context.clone();
        let mut last = look(&paths);
        let thread = thread::Builder::new().name("wiz-files".into());
        let _ = thread.spawn(move || {
            loop {
                thread::sleep(EVERY);
                let Some(changed) = watched.upgrade() else {
                    return;
                };
                let now = look(&paths);
                if now != last {
                    last = now;
                    changed.store(true, Ordering::Release);
                    context.request_repaint();
                }
            }
        });
        Self { changed }
    }

    /// True once after a change.
    pub fn changed(&self) -> bool {
        self.changed.swap(false, Ordering::AcqRel)
    }

    #[cfg(test)]
    pub(crate) fn pretend(&self) {
        self.changed.store(true, Ordering::Release);
    }
}

fn look(paths: &[PathBuf]) -> Vec<State> {
    let one = |path: &Path| {
        let found = fs::metadata(path).ok()?;
        Some((found.modified().ok(), found.len()))
    };
    paths.iter().map(|path| one(path)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn a_written_and_a_removed_file_are_noticed_once() {
        let path = std::env::temp_dir().join(format!("wiz-watch-{}", std::process::id()));
        let files = Files::new(&Context::default(), vec![path.clone()]);
        let noticed = || {
            let start = Instant::now();
            while !files.changed() {
                if start.elapsed() > Duration::from_secs(20) {
                    return false;
                }
                thread::sleep(Duration::from_millis(20));
            }
            true
        };
        fs::write(&path, "one").unwrap();
        assert!(noticed());
        assert!(!files.changed());
        fs::remove_file(&path).unwrap();
        assert!(noticed());
    }
}
