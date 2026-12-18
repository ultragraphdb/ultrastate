// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! An unsynced change to a file.

/// An unsynced change to a file: a write, whose bytes lie in the log's
/// arena at `buf_off`, a punched hole, an emptying, or a growth.
#[derive(Clone, Copy, Hash)]
pub(super) enum LogKind {
    Empty,
    Write {
        file_off: u64,
        len: u32,
        buf_off: usize,
    },
    Punch {
        file_off: u64,
        len: u64,
    },
    Truncate,
    Extend {
        end: u64,
    },
}
