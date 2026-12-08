#![cfg_attr(not(windows), allow(dead_code))]
//! Paths of tabs the user closed, so the most recent one can be reopened.
//!
//! Nothing here calls Win32. [`ClosedTabs`] stores each path it is given and
//! does not read the disk or the USN journal. The most recent path is last.
//! The stack holds at most [`ClosedTabs::CAPACITY`] paths. When it is full,
//! remembering another path drops the oldest one.

use std::collections::VecDeque;

/// Closed paths. The most recent path is last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedTabs {
    /// Closed paths in the order they were closed. Oldest at the front.
    paths: VecDeque<String>,
}

impl ClosedTabs {
    /// Most paths a pane remembers. The oldest is dropped past this.
    pub const CAPACITY: usize = 25;

    /// An empty stack. Each pane owns one.
    pub fn new() -> Self {
        Self {
            paths: VecDeque::with_capacity(Self::CAPACITY),
        }
    }

    /// How many closed paths are remembered. Test-only.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.paths.len()
    }

    /// True when nothing can be reopened. Test-only.
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    /// Remember `path`. Empty or whitespace-only is ignored. Does not
    /// normalize. When the stack is full, the oldest path is dropped.
    pub fn remember(&mut self, path: &str) {
        if path.trim().is_empty() {
            return;
        }
        if self.paths.len() == Self::CAPACITY {
            self.paths.pop_front();
        }
        self.paths.push_back(path.to_string());
    }

    /// Pop the most recent path.
    pub fn reopen(&mut self) -> Option<String> {
        self.paths.pop_back()
    }
}

impl Default for ClosedTabs {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_is_empty() {
        let tabs = ClosedTabs::new();
        assert!(tabs.is_empty());
        assert_eq!(tabs.len(), 0);
        assert_eq!(tabs, ClosedTabs::default());
        assert_eq!(tabs.clone(), ClosedTabs::new());
    }

    #[test]
    fn remember_then_reopen_returns_that_path_and_leaves_empty() {
        let mut tabs = ClosedTabs::new();
        tabs.remember("C:/Windows");
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs.reopen(), Some("C:/Windows".to_string()));
        assert!(tabs.is_empty());
        assert_eq!(tabs.len(), 0);
    }

    #[test]
    fn two_remembers_reopen_in_lifo_order() {
        let mut tabs = ClosedTabs::new();
        tabs.remember("C:\\a");
        tabs.remember("C:\\b");
        assert_eq!(tabs.reopen(), Some("C:\\b".to_string()));
        assert_eq!(tabs.reopen(), Some("C:\\a".to_string()));
        assert!(tabs.is_empty());
    }

    #[test]
    fn remember_empty_and_whitespace_does_not_grow_len() {
        let mut tabs = ClosedTabs::new();
        tabs.remember("");
        tabs.remember("   ");
        assert_eq!(tabs.len(), 0);
        assert!(tabs.is_empty());
    }

    #[test]
    fn reopen_on_empty_is_none() {
        let mut tabs = ClosedTabs::new();
        assert_eq!(tabs.reopen(), None);
        assert!(tabs.is_empty());
    }

    #[test]
    fn a_third_remember_after_reopen_keeps_the_earlier_path() {
        let mut tabs = ClosedTabs::new();
        tabs.remember("C:\\a");
        tabs.remember("C:\\b");
        assert_eq!(tabs.reopen(), Some("C:\\b".to_string()));
        tabs.remember("C:\\c");
        assert_eq!(tabs.len(), 2);
        assert_eq!(tabs.reopen(), Some("C:\\c".to_string()));
        assert_eq!(tabs.reopen(), Some("C:\\a".to_string()));
        assert_eq!(tabs.reopen(), None);
    }

    #[test]
    fn a_full_stack_reopens_every_path() {
        let mut tabs = ClosedTabs::new();
        for i in 0..ClosedTabs::CAPACITY {
            tabs.remember(&format!("C:\\dir\\{i}"));
        }
        assert_eq!(tabs.len(), ClosedTabs::CAPACITY);
        for i in (0..ClosedTabs::CAPACITY).rev() {
            assert_eq!(tabs.reopen(), Some(format!("C:\\dir\\{i}")));
        }
        assert!(tabs.is_empty());
    }

    #[test]
    fn past_capacity_the_oldest_paths_are_dropped() {
        let mut tabs = ClosedTabs::new();
        let total = ClosedTabs::CAPACITY + 975;
        for i in 0..total {
            tabs.remember(&format!("C:\\dir\\{i}"));
        }
        assert_eq!(tabs.len(), ClosedTabs::CAPACITY);
        for i in (total - ClosedTabs::CAPACITY..total).rev() {
            assert_eq!(tabs.reopen(), Some(format!("C:\\dir\\{i}")));
        }
        assert_eq!(tabs.reopen(), None);
    }
}
