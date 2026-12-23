// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What `ps` says of the process groups.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::ReceiptError;

/// The resident size of each process group with a process that has not ended, in kilobytes, by
/// the group's number.
#[derive(Clone, Debug, Default)]
pub(super) struct Sample {
    groups: BTreeMap<u32, u64>,
}

impl Sample {
    /// The groups of every process, by one run of `ps`.
    pub(super) fn take() -> Result<Self, ReceiptError> {
        let ps = Path::new("ps");
        let done = Command::new(ps)
            .args(["-A", "-o", "pgid=", "-o", "rss=", "-o", "stat="])
            .stdin(Stdio::null())
            .output()
            .map_err(|error| ReceiptError::io(ps, &error))?;
        if !done.status.success() {
            let why = String::from_utf8_lossy(&done.stderr);
            return Err(ReceiptError::invalid(format!("ps failed: {}", why.trim())));
        }
        Ok(Self::read(&String::from_utf8_lossy(&done.stdout)))
    }

    /// The groups in the lines `<group> <kilobytes> <state>` of `text`. A process in the state
    /// `Z` has ended and only waits to be collected.
    fn read(text: &str) -> Self {
        let mut groups: BTreeMap<u32, u64> = BTreeMap::new();
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            let (Some(group), Some(size), Some(state)) =
                (fields.next(), fields.next(), fields.next())
            else {
                continue;
            };
            let (Ok(group), Ok(size), false) =
                (group.parse(), size.parse::<u64>(), state.starts_with('Z'))
            else {
                continue;
            };
            let sum = groups.entry(group).or_default();
            *sum = sum.saturating_add(size);
        }
        Self { groups }
    }

    /// The resident size of `group` in kilobytes; `None` where none of its processes runs.
    pub(super) fn size(&self, group: u32) -> Option<u64> {
        self.groups.get(&group).copied()
    }
}
