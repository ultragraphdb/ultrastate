// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A file or a directory of the disk.

/// A file or a directory: whether it is a directory, which data slot holds
/// its bytes, what is durable of it, and what keeps it alive.
#[derive(Clone, Copy, Hash)]
pub(super) struct Inode {
    pub(super) used: bool,
    pub(super) is_dir: bool,
    pub(super) data_idx: u32,
    pub(super) durable_size: u64,
    pub(super) live_links: u32,
    pub(super) durable_links: u32,
    pub(super) opens: u32,
    pub(super) dir_log_refs: u32,
    pub(super) ino: u64,
}

impl Inode {
    /// A slot that holds nothing.
    pub(super) const EMPTY: Self = Self {
        used: false,
        is_dir: false,
        data_idx: 0,
        durable_size: 0,
        live_links: 0,
        durable_links: 0,
        opens: 0,
        dir_log_refs: 0,
        ino: 0,
    };
}
