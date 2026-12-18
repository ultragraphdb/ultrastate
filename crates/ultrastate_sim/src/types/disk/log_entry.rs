// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! An unsynced change to one file.

use super::log_kind::LogKind;

/// `kind`, a change to inode `inode` that no sync covered yet.
#[derive(Clone, Copy, Hash)]
pub(super) struct LogEntry {
    pub(super) inode: u32,
    pub(super) kind: LogKind,
}

impl LogEntry {
    /// A slot that holds nothing.
    pub(super) const EMPTY: Self = Self {
        inode: 0,
        kind: LogKind::Empty,
    };

    /// The bytes of the arena it holds.
    pub(super) const fn byte_len(self) -> usize {
        match self.kind {
            LogKind::Write { len, .. } => len as usize,
            LogKind::Empty | LogKind::Punch { .. } | LogKind::Truncate | LogKind::Extend { .. } => {
                0
            }
        }
    }
}
