// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A name of the disk: a whole path, and the inode it names.

/// A path of `len` bytes, kept in the name arena at the same index, that
/// names inode `inode`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Name {
    pub(super) used: bool,
    pub(super) len: u16,
    pub(super) inode: u32,
}

impl Name {
    /// A slot that names nothing.
    pub(super) const EMPTY: Self = Self {
        used: false,
        len: 0,
        inode: 0,
    };
}
