#![allow(dead_code)]
//! Shared helpers for server integration tests (each test binary includes
//! this module, so unused items in one binary must not warn).

use std::path::{Path, PathBuf};
use std::process::{Child, ExitStatus};

/// A temp directory (in `TMPDIR`) holding one not-yet-created db file.
/// Dropping it recursively removes the db plus any `-wal`/`-shm` side
/// files and (for the SIGTERM test) the server log next to the db.
#[derive(Debug)]
pub struct TempDb {
    dir: tempfile::TempDir,
    path: PathBuf,
}

impl TempDb {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Fresh empty db path under a new temp dir; `tag` is kept only for
/// debuggability in the file name.
pub fn temp_db(tag: &str) -> TempDb {
    let dir = tempfile::TempDir::new().expect("create temp dir for db");
    // tempfile names are unique; tag+pid only aid eyeballing leftovers.
    let name = format!("one-server-{tag}-{}.db", std::process::id());
    let path = dir.path().join(name);
    TempDb { dir, path }
}

/// Fresh empty temp dir, kept alive by the caller (e.g. readonly-dir and
/// missing-dir boundary cases that need a directory, not a db file).
pub fn temp_dir() -> tempfile::TempDir {
    tempfile::TempDir::new().expect("create temp dir")
}

/// RAII for a spawned child: on drop (including panic unwind) kill and
/// reap it unless it has already been observed exited via `try_wait`/
/// `wait`. Callers that poll `try_wait` keep their existing assertions
/// and panic messages; the guard only guarantees no leak on failure.
pub struct ChildGuard {
    child: Child,
    reaped: bool,
}

impl ChildGuard {
    pub fn new(child: Child) -> Self {
        Self {
            child,
            reaped: false,
        }
    }
    pub fn id(&self) -> u32 {
        self.child.id()
    }
    pub fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        let status = self.child.try_wait()?;
        if status.is_some() {
            self.reaped = true;
        }
        Ok(status)
    }
    pub fn kill_and_wait(&mut self) {
        if !self.reaped {
            let _ = self.child.kill();
            let _ = self.child.wait();
            self.reaped = true;
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        self.kill_and_wait();
    }
}
