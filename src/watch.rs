//! Native events wake the watcher. File stamps remain the source of truth.
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc::{sync_channel, Receiver};
use std::time::Duration;

pub struct Changes {
    _watcher: RecommendedWatcher,
    events: Receiver<()>,
}

impl Changes {
    pub fn open(root: &Path) -> notify::Result<Self> {
        // A single pending wakeup covers the whole project, including saves
        // that arrive while TeX is still busy.
        let (send, events) = sync_channel(1);
        let mut watcher = RecommendedWatcher::new(
            move |event: notify::Result<Event>| {
                if !matches!(event, Ok(Event { kind: EventKind::Access(_), .. })) {
                    let _ = send.try_send(());
                }
            },
            Config::default().with_follow_symlinks(false),
        )?;
        watcher.watch(root, RecursiveMode::Recursive)?;
        Ok(Self { _watcher: watcher, events })
    }

    pub fn wait(&self, timeout: Duration) {
        // Also rescan periodically for dropped events or network filesystems.
        if self.events.recv_timeout(timeout).is_ok() {
            std::thread::sleep(Duration::from_millis(5));
            let _ = self.events.try_recv();
        }
    }
}

fn scratch(path: &Path) -> bool {
    path.file_name().and_then(|s| s.to_str()).is_some_and(|s| {
        s.ends_with('~') || s.ends_with(".tmp") || s.ends_with(".swp") || (s.starts_with('#') && s.ends_with('#'))
    })
}

pub fn only_scratch_changed(before: &crate::project::Stamps, after: &crate::project::Stamps) -> bool {
    before != after && before.iter().filter(|(p, _)| !scratch(p)).eq(after.iter().filter(|(p, _)| !scratch(p)))
}
