//! Continuous filesystem monitoring (planned for v0.2.0).
//!
//! This module defines the monitoring seam. The concrete implementation
//! based on `notify` + `tokio` is scheduled for v0.2.0; until then the
//! `watch` CLI command reports that the feature is planned, rather than
//! failing silently.

use crate::error::Result;

/// A filesystem monitor.
pub trait Monitor: Send + Sync {
    /// Start watching `directory` for changes.
    fn start(&self, directory: &std::path::Path) -> Result<()>;
    /// Stop watching.
    fn stop(&self) -> Result<()>;
}

/// Placeholder monitor that reports the feature as planned for v0.2.0.
#[derive(Debug, Clone, Default)]
pub struct PlannedMonitor;

impl Monitor for PlannedMonitor {
    fn start(&self, _directory: &std::path::Path) -> Result<()> {
        Err(crate::error::SentinelError::not_implemented(
            "continuous monitoring (watch) is planned for v0.2.0",
        ))
    }

    fn stop(&self) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watch_is_planned_not_implemented() {
        let monitor = PlannedMonitor;
        let err = monitor.start(std::path::Path::new("/tmp")).unwrap_err();
        assert!(err.to_string().contains("v0.2.0"));
    }
}
