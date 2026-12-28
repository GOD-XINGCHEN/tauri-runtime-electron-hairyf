use std::sync::Mutex;

pub use electron_rs::{ExitDiagnostics, ExitStatusInfo, OrphanCleanup};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RuntimeExitDiagnostics {
  pub reason: &'static str,
  pub runtime_exit_code: i32,
  pub electron: ExitDiagnostics,
}

static LAST_EXIT: Mutex<Option<RuntimeExitDiagnostics>> = Mutex::new(None);

pub(crate) fn reset_last_exit() {
  *LAST_EXIT.lock().unwrap_or_else(|error| error.into_inner()) = None;
}

pub(crate) fn record_last_exit(diagnostics: RuntimeExitDiagnostics) {
  *LAST_EXIT.lock().unwrap_or_else(|error| error.into_inner()) = Some(diagnostics);
}

/// Why the Electron runtime run loop ended and what the Electron process reported.
pub fn last_exit_diagnostics() -> Option<RuntimeExitDiagnostics> {
  LAST_EXIT
    .lock()
    .unwrap_or_else(|error| error.into_inner())
    .clone()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn last_exit_round_trips_the_latest_snapshot() {
    reset_last_exit();
    assert_eq!(last_exit_diagnostics(), None);
    let snapshot = RuntimeExitDiagnostics {
      reason: "electron-ipc-closed",
      runtime_exit_code: 0,
      electron: ExitDiagnostics {
        exit: Some(ExitStatusInfo {
          code: None,
          signal: Some(9),
        }),
        terminated_by_host: false,
        orphan_cleanup: OrphanCleanup::Terminated,
        stderr_tail: vec!["marker".into()],
      },
    };
    record_last_exit(snapshot.clone());
    assert_eq!(last_exit_diagnostics(), Some(snapshot));
    let serialized = serde_json::to_value(last_exit_diagnostics().unwrap()).unwrap();
    assert_eq!(serialized["reason"], "electron-ipc-closed");
    assert_eq!(serialized["electron"]["exit"]["signal"], 9);
    assert_eq!(serialized["electron"]["orphan_cleanup"], "terminated");
    reset_last_exit();
  }
}
