// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_rocq::{GeneratedFile, RocqError, Translation};

/// A scratch copy of the specification and the proof folder of `raft_transfer`.
pub struct Example {
    root: PathBuf,
}

impl Example {
    /// The copy under the name `name`, which no other test has.
    pub fn new(name: &str) -> Self {
        let source =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/raft/raft_transfer");
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("rocq_examples")
            .join(name);
        let _gone = std::fs::remove_dir_all(&root);
        for file in [
            "spec/RaftTransfer.tla",
            "spec/RaftTransferCluster.tla",
            "rocq/RaftTransferInvariant.tla",
            "rocq/proof.txt",
            "rocq/config/Two.cfg",
            "rocq/config/ThreeBuggy.cfg",
        ] {
            let to = root.join(file);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            let _bytes = std::fs::copy(source.join(file), to).unwrap();
        }
        Self { root }
    }

    /// The copy with the one occurrence of `from` in the invariant's module replaced by `to`.
    pub fn with(self, from: &str, to: &str) -> Self {
        let path = self.root.join("rocq/RaftTransferInvariant.tla");
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches(from).count(), 1, "{from:?} once");
        std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
        self
    }

    /// The copy with the file `path` of the proof folder, which holds `text`.
    pub fn file(self, path: &str, text: &str) -> Self {
        let path = self.root.join("rocq").join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        self
    }

    /// The generated files.
    pub fn files(&self) -> Result<Vec<GeneratedFile>, RocqError> {
        Translation::read(&self.root.join("rocq"))?.files()
    }

    /// The paths of the generated files.
    pub fn paths(&self) -> Vec<String> {
        let files = self.files().unwrap();
        files
            .iter()
            .map(|file| file.path().display().to_string())
            .collect()
    }

    /// The text of the generated file `path`.
    pub fn text(&self, path: &str) -> String {
        let files = self.files().unwrap();
        let found = files.iter().find(|file| file.path() == Path::new(path));
        found
            .unwrap_or_else(|| panic!("no {path}"))
            .text()
            .to_owned()
    }

    /// The message with which the generator refuses the copy.
    pub fn refusal(&self) -> String {
        self.files().unwrap_err().to_string()
    }
}
