// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// A command to run: a program, its arguments and the folder it runs in. It has the gate's
/// environment and an empty standard input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    command: Vec<OsString>,
    folder: PathBuf,
}

impl Job {
    /// The job that runs `program` in `folder`, without an argument.
    #[must_use]
    pub fn new(program: impl Into<OsString>, folder: impl Into<PathBuf>) -> Self {
        Self {
            command: vec![program.into()],
            folder: folder.into(),
        }
    }

    /// The job with the argument `arg` more.
    #[must_use]
    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.command.push(arg.into());
        self
    }

    /// The job with the arguments `args` more.
    #[must_use]
    pub fn args<A: Into<OsString>>(mut self, args: impl IntoIterator<Item = A>) -> Self {
        self.command.extend(args.into_iter().map(Into::into));
        self
    }

    /// The program and its arguments.
    #[must_use]
    pub fn command(&self) -> &[OsString] {
        &self.command
    }

    /// The folder the command runs in.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }
}
