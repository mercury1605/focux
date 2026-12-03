//! Keeps the fast folder and file indexes current for the folders users create things in most.
//! Everything else is refreshed by age on search (see `Index::begin_or_refresh`).

use super::index::Change;
use super::{files, folders};
use directories::UserDirs;
use notify::event::{ModifyKind, RenameMode};
use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

const BATCH_WINDOW: Duration = Duration::from_secs(1);
/// A batch with more changed paths than this (a build, an unzip) marks the indexes stale instead:
/// one rescan is cheaper than thousands of edits.
// ponytail: guessed threshold, logged when hit; tune from real batches.
const MAX_BATCH_PATHS: usize = 2_000;

fn live_roots() -> Vec<PathBuf> {
    let Some(dirs) = UserDirs::new() else {
        return Vec::new();
    };
    let home = dirs.home_dir().to_path_buf();
    let mut roots: Vec<PathBuf> = [
        dirs.desktop_dir(),
        dirs.document_dir(),
        dirs.download_dir(),
        dirs.picture_dir(),
        dirs.video_dir(),
        dirs.audio_dir(),
    ]
    .into_iter()
    .flatten()
    .map(Path::to_path_buf)
    .chain(["OneDrive", "Dev", "Projects", "Workspace", "Source"].map(|n| home.join(n)))
    .filter(|r| r.is_dir())
    .collect();
    roots.sort();
    roots.dedup();
    // A root inside another (Documents inside OneDrive) would report every change twice.
    let all = roots.clone();
    roots.retain(|r| !all.iter().any(|o| o != r && r.starts_with(o)));
    roots
}

/// Starts watching the live roots in the background. On failure the indexes still refresh by age.
pub fn start_index_watcher() {
    let (tx, rx) = channel();
    let mut watcher = match notify::recommended_watcher(move |event| {
        let _ = tx.send(event);
    }) {
        Ok(watcher) => watcher,
        Err(e) => {
            eprintln!("index watcher: cannot start: {e}");
            return;
        }
    };

    let mut roots = live_roots();
    roots.retain(|root| match watcher.watch(root, RecursiveMode::Recursive) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("index watcher: cannot watch a folder: {e}");
            false
        }
    });
    if roots.is_empty() {
        return;
    }

    thread::spawn(move || {
        let _watcher = watcher; // dropping it would stop the events
        run(&rx, &roots);
    });
}

fn run(rx: &Receiver<notify::Result<Event>>, roots: &[PathBuf]) {
    while let Ok(first) = rx.recv() {
        let mut batch = Batch::default();
        batch.add(first);
        let deadline = Instant::now() + BATCH_WINDOW;
        loop {
            match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                Ok(event) => batch.add(event),
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        batch.apply(roots);
    }
}

#[derive(Default)]
struct Batch {
    /// Changed path -> created or renamed into place.
    changes: HashMap<PathBuf, bool>,
    missed: bool,
}

impl Batch {
    fn add(&mut self, event: notify::Result<Event>) {
        let event = match event {
            Ok(event) => event,
            Err(e) => {
                eprintln!("index watcher: {e}");
                self.missed = true;
                return;
            }
        };
        if event.need_rescan() {
            self.missed = true;
            return;
        }
        if self.missed
            || self.changes.len() > MAX_BATCH_PATHS
            || matches!(event.kind, EventKind::Access(_))
        {
            return;
        }

        let rename_both = matches!(
            event.kind,
            EventKind::Modify(ModifyKind::Name(RenameMode::Both))
        );
        let created = rename_both
            || matches!(
                event.kind,
                EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(RenameMode::To))
            );
        let last = event.paths.len().saturating_sub(1);
        for (i, path) in event.paths.into_iter().enumerate() {
            // A two-path rename is [from, to]: only the target is new.
            let is_new = created && (!rename_both || i == last);
            *self.changes.entry(path).or_default() |= is_new;
        }
    }

    fn apply(self, roots: &[PathBuf]) {
        if self.missed || self.changes.len() > MAX_BATCH_PATHS {
            eprintln!(
                "index watcher: missed or too many changes ({} paths), rescanning on next search",
                self.changes.len()
            );
            folders::mark_stale();
            files::mark_stale();
            return;
        }
        for root in roots {
            let changes: Vec<Change> = self
                .changes
                .iter()
                .filter(|(path, _)| path.starts_with(root))
                .map(|(path, &created)| Change {
                    path: path.clone(),
                    created,
                })
                .collect();
            if !changes.is_empty() {
                folders::apply_changes(root, &changes);
                files::apply_changes(root, &changes);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{CreateKind, Flag, RemoveKind};

    fn event(kind: EventKind, paths: &[&str]) -> notify::Result<Event> {
        Ok(paths
            .iter()
            .fold(Event::new(kind), |e, p| e.add_path(PathBuf::from(p))))
    }

    fn created(batch: &Batch, path: &str) -> Option<bool> {
        batch.changes.get(Path::new(path)).copied()
    }

    #[test]
    fn marks_created_and_renamed_in_paths_only() {
        let mut batch = Batch::default();
        batch.add(event(EventKind::Create(CreateKind::Any), &["a"]));
        batch.add(event(EventKind::Remove(RemoveKind::Any), &["b"]));
        batch.add(event(
            EventKind::Modify(ModifyKind::Name(RenameMode::Both)),
            &["from", "to"],
        ));
        batch.add(event(
            EventKind::Modify(ModifyKind::Name(RenameMode::To)),
            &["c"],
        ));
        batch.add(event(EventKind::Modify(ModifyKind::Any), &["a", "d"]));

        assert_eq!(
            created(&batch, "a"),
            Some(true),
            "a later modify keeps created"
        );
        assert_eq!(created(&batch, "b"), Some(false));
        assert_eq!(created(&batch, "from"), Some(false));
        assert_eq!(created(&batch, "to"), Some(true));
        assert_eq!(created(&batch, "c"), Some(true));
        assert_eq!(created(&batch, "d"), Some(false));
        assert!(!batch.missed);
    }

    #[test]
    fn rescan_flag_and_errors_mark_the_batch_missed() {
        let mut batch = Batch::default();
        batch.add(Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)));
        assert!(batch.missed);

        let mut batch = Batch::default();
        batch.add(Err(notify::Error::generic("overflow")));
        assert!(batch.missed);
    }

    #[test]
    fn stops_collecting_past_the_limit() {
        let mut batch = Batch::default();
        for i in 0..MAX_BATCH_PATHS + 10 {
            batch.add(event(EventKind::Create(CreateKind::Any), &[&i.to_string()]));
        }
        assert_eq!(batch.changes.len(), MAX_BATCH_PATHS + 1);
    }
}
