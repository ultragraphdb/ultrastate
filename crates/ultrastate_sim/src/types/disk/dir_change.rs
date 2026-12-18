// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! An unsynced change to a directory.

use super::dir_change_kind::DirChangeKind;

/// `kind`, whose names lie in slot `arena_slot` of the arena, with whether
/// each directory it changes was synced since, and whether a failed sync
/// of one of them poisoned it: a poisoned change is never made durable.
#[derive(Clone, Copy, Hash)]
pub(super) struct DirChange {
    pub(super) kind: DirChangeKind,
    pub(super) arena_slot: u32,
    pub(super) old_dir_synced: bool,
    pub(super) new_dir_synced: bool,
    pub(super) poisoned: bool,
}

impl DirChange {
    /// A slot that holds nothing.
    pub(super) const EMPTY: Self = Self {
        kind: DirChangeKind::Empty,
        arena_slot: 0,
        old_dir_synced: false,
        new_dir_synced: false,
        poisoned: false,
    };
}
