// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the tests share: a folder and three ports of their own.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, Ordering};

/// A folder for the votes of one test, empty at first and removed at the end.
pub struct Votes(PathBuf);

impl Votes {
    /// The folder of the test `name`.
    pub fn new(name: &str) -> Self {
        let folder = format!("election_node-{}-{name}", std::process::id());
        let path = std::env::temp_dir().join(folder);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// The folder.
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The file of node `me`'s vote.
    pub fn vote(&self, me: i32) -> PathBuf {
        self.0.join(format!("node-{me}.vote"))
    }
}

impl Drop for Votes {
    fn drop(&mut self) {
        drop(std::fs::remove_dir_all(&self.0));
    }
}

/// The sets of three ports this process has handed out.
static HANDED_OUT: AtomicU16 = AtomicU16::new(0);

/// The first of three ports for one test. They lie between 20,000 and 32,000, below those the
/// system hands out itself.
pub fn three_ports() -> u16 {
    let first = u16::try_from(std::process::id() % 4000).unwrap();
    20_000 + 3 * ((first + HANDED_OUT.fetch_add(1, Ordering::Relaxed)) % 4000)
}
