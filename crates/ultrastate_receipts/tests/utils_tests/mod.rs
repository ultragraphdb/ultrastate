// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the tests share: a scratch folder, and a small checkout with a record of each kind.

pub mod processes;
pub mod toy_checkout;
pub mod toy_cluster_gate;
pub mod toy_core_gate;
pub mod toy_gate;
pub mod toy_rocq;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub use toy_checkout::ToyCheckout;
pub use toy_rocq::ToyRocq;

/// An empty folder of its own below the system's temporary folder, removed when dropped.
pub struct Scratch {
    root: PathBuf,
}

impl Scratch {
    /// A new empty folder.
    pub fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("ultrastate_receipts-{}-{count}", std::process::id());
        let root = std::env::temp_dir().join(name);
        let _gone = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self {
            root: root.canonicalize().unwrap(),
        }
    }

    /// The folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Writes `text` to the file at `path` below the folder, with its folders.
    pub fn put(&self, path: &str, text: &str) -> PathBuf {
        let file = self.root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
        file
    }

    /// The text of the file at `path` below the folder.
    pub fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.root.join(path)).unwrap()
    }

    /// Removes the file at `path` below the folder.
    pub fn remove(&self, path: &str) {
        std::fs::remove_file(self.root.join(path)).unwrap();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _gone = std::fs::remove_dir_all(&self.root);
    }
}

/// The text of the file `name` of the fixtures the Python scripts wrote.
pub fn python_fixture(name: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/python")
        .join(name);
    std::fs::read_to_string(file).unwrap()
}
