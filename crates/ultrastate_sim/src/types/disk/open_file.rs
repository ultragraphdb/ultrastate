// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A file open under a handle.

use crate::OpenFlags;

/// The inode open under a handle, and how it was opened.
#[derive(Clone, Copy, Hash)]
pub(super) struct OpenFile {
    pub(super) inode: u32,
    pub(super) flags: OpenFlags,
}
