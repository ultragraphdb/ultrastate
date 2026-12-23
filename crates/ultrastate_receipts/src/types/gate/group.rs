// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One job's process group.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};

use crate::{Job, ReceiptError};

/// The shell that leads each group.
const SHELL: &str = "/bin/sh";

/// What the shell runs, the job's command as its arguments. Its standard input is the pipe that
/// the gate holds open, its standard output takes the job's output, and its standard error takes
/// one line `status <n>`. A second shell waits for the pipe to close and then ends the group. The
/// signal 0 of `kill` names the group of the shell itself, so it reaches no other process.
const SCRIPT: &str = r#"
exec 3<&0 </dev/null
{ read -r line; kill -s KILL 0; } <&3 >/dev/null 2>&1 &
"$@" 2>&1 3<&-
echo "status $?" >&2
kill -s KILL 0
"#;

/// What the threads that read a job's two pipes report of the job with a number.
#[derive(Clone, Copy, Debug)]
pub(super) enum Event {
    /// The shell ended, after the job with this status, or before it.
    Ended(u64, Option<i32>),
    /// Every process that held the output ended.
    Closed(u64),
}

/// The process group of a job. Dropping it closes the pipe, which ends the group.
#[derive(Debug)]
pub(super) struct Group {
    shell: Child,
    pipe: Option<ChildStdin>,
    output: Arc<Mutex<Vec<u8>>>,
}

impl Group {
    /// Starts `job` under a shell in a group of its own; `events` hears of it by `number`.
    pub(super) fn start(
        job: &Job,
        number: u64,
        events: &Sender<Event>,
    ) -> Result<Self, ReceiptError> {
        let mut shell = Command::new(SHELL)
            .args(["-c", SCRIPT, "gate"])
            .args(job.command())
            .current_dir(job.folder())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|error| {
                let program = job.command().first().map(Path::new);
                ReceiptError::io(program.unwrap_or(Path::new(SHELL)), &error)
            })?;
        let pipe = shell.stdin.take();
        let output = Arc::new(Mutex::new(Vec::new()));
        if let Some(printed) = shell.stdout.take() {
            let (held, sender) = (Arc::clone(&output), events.clone());
            let _reader = std::thread::spawn(move || {
                collect(printed, &held);
                let _heard = sender.send(Event::Closed(number)).is_ok();
            });
        }
        if let Some(mut lines) = shell.stderr.take() {
            let sender = events.clone();
            let _reader = std::thread::spawn(move || {
                let mut bytes = Vec::new();
                let _length = lines.read_to_end(&mut bytes).unwrap_or_default();
                let status = status_of(&String::from_utf8_lossy(&bytes));
                let _heard = sender.send(Event::Ended(number, status)).is_ok();
            });
        }
        Ok(Self {
            shell,
            pipe,
            output,
        })
    }

    /// The group's number, which is the process number of its shell. No other process or group
    /// takes it before [`Self::collect`].
    pub(super) fn id(&self) -> u32 {
        self.shell.id()
    }

    /// Ends every process of the group, by closing the pipe.
    pub(super) fn end(&mut self) {
        drop(self.pipe.take());
    }

    /// Ends every process of the group by a signal: for one that was being created while the
    /// shell ended the group.
    pub(super) fn end_again(&mut self) -> Result<(), ReceiptError> {
        self.end();
        let _status = Command::new(SHELL)
            .args(["-c", r#"kill -s KILL -- "-$1""#, "gate"])
            .arg(self.id().to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|error| ReceiptError::io(Path::new(SHELL), &error))?;
        Ok(())
    }

    /// Collects the shell, which has ended, and frees the group's number.
    pub(super) fn collect(mut self) -> Result<(), ReceiptError> {
        self.end();
        let _status = self
            .shell
            .wait()
            .map_err(|error| ReceiptError::io(Path::new(SHELL), &error))?;
        Ok(())
    }

    /// How many bytes of output the gate holds for the job.
    pub(super) fn held(&self) -> usize {
        let output = self.output.lock();
        output.unwrap_or_else(PoisonError::into_inner).len()
    }

    /// Takes the output read so far.
    pub(super) fn take_output(&self) -> Vec<u8> {
        let output = self.output.lock();
        std::mem::take(&mut *output.unwrap_or_else(PoisonError::into_inner))
    }
}

/// Appends what `from` gives to `held` until it ends or fails.
fn collect(mut from: impl Read, held: &Mutex<Vec<u8>>) {
    let mut buffer = vec![0_u8; 64 * 1024];
    loop {
        match from.read(&mut buffer) {
            Ok(0) => return,
            Ok(length) => held
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .extend_from_slice(&buffer[..length]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return,
        }
    }
}

/// The number of the last line `status <n>`; other lines are the shell's own, such as the one
/// for a job that a signal ended.
fn status_of(text: &str) -> Option<i32> {
    text.lines()
        .rev()
        .find_map(|line| line.strip_prefix("status ")?.parse().ok())
}
