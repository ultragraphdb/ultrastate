// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};

use super::build_folder::BuildFolder;
use crate::{Job, ReceiptError};

/// The program `rocq` and what it prints as its version.
#[derive(Clone, Debug)]
pub(super) struct RocqTool {
    program: OsString,
    version: String,
}

impl RocqTool {
    /// The tool that `program` is; an error where it does not run or its version is not
    /// `pinned`, which names both.
    pub(super) fn find(program: &OsString, pinned: &str) -> Result<Self, ReceiptError> {
        let asked = Command::new(program)
            .arg("--version")
            .stdin(Stdio::null())
            .output()
            .map_err(|error| ReceiptError::io(Path::new(program), &error))?;
        let version = String::from_utf8_lossy(&asked.stdout).trim().to_owned();
        let mut words = version.split_whitespace();
        let given = words.by_ref().find(|word| *word == "version");
        let given = given.and_then(|_| words.next());
        if !asked.status.success() || given != Some(pinned) {
            let given = given.unwrap_or("none");
            let why = format!("rocq is of the version {given}, and rocq-version pins {pinned}");
            return Err(ReceiptError::invalid(why));
        }
        Ok(Self {
            program: program.clone(),
            version,
        })
    }

    /// What `rocq --version` prints.
    pub(super) fn version(&self) -> &str {
        &self.version
    }

    /// The job that compiles `file` in `folder`.
    pub(super) fn compile(&self, folder: &BuildFolder, file: &str) -> Job {
        self.job(folder, &["compile", "-q", "-w", "-all"])
            .args(folder.options())
            .arg(file)
    }

    /// The job that lists what each of `files` in `folder` requires.
    pub(super) fn requirements(&self, folder: &BuildFolder, files: &[String]) -> Job {
        self.job(folder, &["dep"])
            .args(folder.options())
            .args(files)
    }

    /// The job with the arguments `args`, without the folders that the user's environment adds to
    /// those in which Rocq looks.
    fn job(&self, folder: &BuildFolder, args: &[&str]) -> Job {
        Job::new("env", folder.root())
            .args(["-u", "ROCQPATH", "-u", "COQPATH"])
            .arg(self.program.clone())
            .args(args.iter().copied())
    }
}
