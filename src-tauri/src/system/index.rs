use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IndexOptions {
    pub max_depth: usize,
    pub max_entries: usize,
}

impl IndexOptions {
    pub const DEFAULT: Self = Self {
        max_depth: 6,
        max_entries: 25_000,
    };

    pub fn clamped(max_depth: usize, max_entries: usize) -> Self {
        Self {
            max_depth: max_depth.clamp(1, 20),
            max_entries: max_entries.clamp(2_000, 200_000),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Idle,
    Building,
    Ready,
}

struct State<T> {
    status: Status,
    entries: Vec<T>,
}

/// Entries produced by a background scan. Each scan holds the generation it started with;
/// `reset` bumps it, so a scan started earlier can neither publish nor affect a newer one.
pub struct Index<T> {
    /// Only changes under the `state` write lock.
    generation: AtomicU64,
    state: RwLock<State<T>>,
}

impl<T> Index<T> {
    pub const fn new() -> Self {
        Self {
            generation: AtomicU64::new(0),
            state: RwLock::new(State {
                status: Status::Idle,
                entries: Vec::new(),
            }),
        }
    }

    /// Claims the next scan, or returns `None` if one is running or done. `seed` runs without
    /// the lock held and provides the entries shown until the scan publishes.
    pub fn begin(&self, seed: impl FnOnce() -> Vec<T>) -> Option<u64> {
        if self.state.read().ok()?.status != Status::Idle {
            return None;
        }
        let seed = seed();

        let mut state = self.state.write().ok()?;
        if state.status != Status::Idle {
            return None;
        }
        state.status = Status::Building;
        if state.entries.is_empty() {
            state.entries = seed;
        }
        Some(self.generation.load(Ordering::Acquire))
    }

    pub fn is_current(&self, generation: u64) -> bool {
        self.generation.load(Ordering::Acquire) == generation
    }

    /// Stores the result of a scan unless a reset has outdated it.
    pub fn publish(&self, generation: u64, entries: Vec<T>) -> bool {
        let Ok(mut state) = self.state.write() else {
            return false;
        };
        if !self.is_current(generation) {
            return false;
        }
        state.entries = entries;
        state.status = Status::Ready;
        true
    }

    pub fn reset(&self) -> Result<(), String> {
        let mut state = self.state.write().map_err(|_| "index lock poisoned")?;
        self.generation.fetch_add(1, Ordering::AcqRel);
        state.entries.clear();
        state.status = Status::Idle;
        Ok(())
    }

    /// Read access to the entries; never waits for a running scan.
    pub fn read<R>(&self, f: impl FnOnce(&[T]) -> R) -> Result<R, String> {
        let state = self.state.read().map_err(|_| "index lock poisoned")?;
        Ok(f(&state.entries))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begin(index: &Index<u8>) -> Option<u64> {
        index.begin(Vec::new)
    }

    fn entries(index: &Index<u8>) -> Vec<u8> {
        index.read(|e| e.to_vec()).unwrap()
    }

    #[test]
    fn scan_started_before_reset_cannot_publish() {
        let index = Index::new();
        let old = begin(&index).unwrap();
        index.reset().unwrap();

        assert!(!index.publish(old, vec![1]));
        assert!(entries(&index).is_empty());
        assert!(begin(&index).is_some(), "index must not be marked ready");
    }

    #[test]
    fn outdated_publish_leaves_the_newer_scan_untouched() {
        let index = Index::new();
        let old = begin(&index).unwrap();
        index.reset().unwrap();
        let new = begin(&index).unwrap();

        index.publish(old, vec![1]);
        assert!(entries(&index).is_empty());
        assert_eq!(begin(&index), None, "newer scan must still be running");
        assert!(index.publish(new, vec![2]));
        assert_eq!(entries(&index), [2]);
    }

    #[test]
    fn newer_result_survives_a_late_outdated_publish() {
        let index = Index::new();
        let old = begin(&index).unwrap();
        index.reset().unwrap();
        let new = begin(&index).unwrap();

        index.publish(new, vec![2]);
        index.publish(old, vec![1]);
        assert_eq!(entries(&index), [2]);
    }

    #[test]
    fn reset_outdates_the_running_scan() {
        let index: Index<u8> = Index::new();
        let old = begin(&index).unwrap();
        assert!(index.is_current(old));
        index.reset().unwrap();
        assert!(!index.is_current(old));
    }

    #[test]
    fn only_one_scan_until_reset() {
        let index = Index::new();
        let generation = begin(&index).unwrap();
        assert_eq!(begin(&index), None);
        index.publish(generation, vec![1]);
        assert_eq!(begin(&index), None);
        index.reset().unwrap();
        assert!(begin(&index).is_some());
    }

    #[test]
    fn seed_is_readable_while_building() {
        let index = Index::new();
        let generation = index.begin(|| vec![7]).unwrap();
        assert_eq!(entries(&index), [7]);
        index.publish(generation, vec![1, 2]);
        assert_eq!(entries(&index), [1, 2]);
    }

    #[test]
    fn a_scan_claimed_during_seeding_wins() {
        let index = Index::new();
        let outer = index.begin(|| {
            index.begin(|| vec![1]).unwrap();
            vec![2]
        });
        assert_eq!(outer, None);
        assert_eq!(entries(&index), [1]);
    }
}
