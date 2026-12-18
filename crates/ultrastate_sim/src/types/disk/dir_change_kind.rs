// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! An unsynced change to a directory, by kind.

use super::inode::Inode;

/// An unsynced change to one directory or two: by inode, with the lengths
/// of the last parts of the names, which lie in the arena.
#[derive(Clone, Copy, Hash)]
pub(super) enum DirChangeKind {
    Empty,
    Create {
        parent: u32,
        child: u32,
        name_len: u16,
    },
    Mkdir {
        parent: u32,
        child: u32,
        name_len: u16,
    },
    Unlink {
        parent: u32,
        child: u32,
        name_len: u16,
    },
    Rename {
        old_parent: u32,
        new_parent: u32,
        moved: u32,
        replaced: Option<u32>,
        old_len: u16,
        new_len: u16,
    },
}

impl DirChangeKind {
    /// Every inode it names.
    pub(super) const fn refs(self) -> [Option<u32>; 4] {
        match self {
            Self::Empty => [None, None, None, None],
            Self::Create { parent, child, .. }
            | Self::Mkdir { parent, child, .. }
            | Self::Unlink { parent, child, .. } => [Some(parent), Some(child), None, None],
            Self::Rename {
                old_parent,
                new_parent,
                moved,
                replaced,
                ..
            } => [Some(old_parent), Some(new_parent), Some(moved), replaced],
        }
    }

    /// The directories it changes.
    pub(super) const fn parents(self) -> [Option<u32>; 2] {
        match self {
            Self::Empty => [None, None],
            Self::Create { parent, .. }
            | Self::Mkdir { parent, .. }
            | Self::Unlink { parent, .. } => [Some(parent), None],
            Self::Rename {
                old_parent,
                new_parent,
                ..
            } => [Some(old_parent), Some(new_parent)],
        }
    }

    /// The files and directories it names, made, removed or moved.
    pub(super) const fn subjects(self) -> [Option<u32>; 2] {
        match self {
            Self::Empty => [None, None],
            Self::Create { child, .. } | Self::Mkdir { child, .. } | Self::Unlink { child, .. } => {
                [Some(child), None]
            }
            Self::Rename {
                moved, replaced, ..
            } => [Some(moved), replaced],
        }
    }

    /// The directory it makes or moves, if any.
    pub(super) fn created_or_moved_dir(self, inodes: &[Inode]) -> Option<u32> {
        match self {
            Self::Mkdir { child, .. } => Some(child),
            Self::Rename { moved, .. } if inodes[moved as usize].is_dir => Some(moved),
            Self::Empty | Self::Create { .. } | Self::Unlink { .. } | Self::Rename { .. } => None,
        }
    }
}
