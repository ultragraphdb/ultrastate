// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use election::{ID, NO_VOTE};

use crate::NodeError;

/// The file that keeps a node's vote across a crash.
#[derive(Debug)]
pub struct VoteFile {
    folder: PathBuf,
    path: PathBuf,
    draft: PathBuf,
}

impl VoteFile {
    /// The file of node `me` in `folder`, which must exist. Nothing is read or written yet.
    #[must_use]
    pub fn new(folder: &Path, me: i32) -> Self {
        Self {
            folder: folder.to_owned(),
            path: folder.join(format!("node-{me}.vote")),
            draft: folder.join(format!("node-{me}.draft")),
        }
    }

    /// The stored vote, or `NO_VOTE` when the node has never stored one.
    ///
    /// # Errors
    /// [`NodeError::File`] when the file cannot be read, and [`NodeError::BadVote`] when it holds
    /// something else than a vote.
    pub fn load(&self) -> Result<i32, NodeError> {
        let found = match fs::read_to_string(&self.path) {
            Ok(found) => found,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(NO_VOTE),
            Err(error) => return Err(self.error(error)),
        };
        match found.parse() {
            Ok(vote) if ID.contains(&vote) => Ok(vote),
            _ => Err(NodeError::BadVote {
                path: self.path.clone(),
                found,
            }),
        }
    }

    /// Stores `vote`. Once this returns, a crash cannot erase it.
    ///
    /// # Errors
    /// [`NodeError::File`] when a write fails. The file then holds the old vote or the new one.
    pub fn store(&self, vote: i32) -> Result<(), NodeError> {
        self.replace(vote).map_err(|error| self.error(error))
    }

    /// Writes a draft, then puts it in the file's place, so that the file is never half written.
    fn replace(&self, vote: i32) -> io::Result<()> {
        let mut draft = File::create(&self.draft)?;
        write!(draft, "{vote}")?;
        draft.sync_all()?;
        fs::rename(&self.draft, &self.path)?;
        File::open(&self.folder)?.sync_all()
    }

    /// `source` with the file it concerns.
    fn error(&self, source: io::Error) -> NodeError {
        NodeError::File {
            path: self.path.clone(),
            source,
        }
    }
}
