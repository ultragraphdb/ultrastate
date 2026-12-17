// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `Store`.

use crate::{DiskOp, Finished, Identity, NodeIo, Record, StoredNode};

/// Whether the store holds its record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(clippy::exhaustive_enums, reason = "the program has to act on each")]
pub enum StoreStatus {
    /// This operation is under way.
    Working(DiskOp),
    /// The disk itself holds [`Store::held`].
    Held,
    /// There is no record, or it is not this node's.
    Refused,
    /// An operation failed. What the disk holds is known only after reading it anew.
    Failed,
}

/// The record of a node on its disk.
///
/// A new record is written beside the old one and synced, and only then takes its name. So under this
/// name there is always a whole record, and a crash leaves the old one or the new one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Store {
    identity: Identity,
    held: StoredNode,
    /// Whether to make a record if there is none.
    make: bool,
    status: StoreStatus,
}

impl Store {
    /// Makes the record of a new node, `first`. If there is a record already, it stays.
    pub fn create(identity: Identity, first: StoredNode, io: &mut impl NodeIo) -> Self {
        Self::read(identity, first, true, io)
    }

    /// Reads the record of a node, and stores it again: after a crash or a failed sync, what was read
    /// may be in the system's memory alone, and never reach the disk.
    pub fn open(identity: Identity, io: &mut impl NodeIo) -> Self {
        if cfg!(ultrastate_mutant = "node_starts_anew") {
            let first = StoredNode::of(&paxos_single::init_node(identity.me()));
            return Self::create(identity, first, io);
        }
        let unknown = StoredNode::from_fields([0; StoredNode::FIELDS]);
        Self::read(identity, unknown, false, io)
    }

    fn read(identity: Identity, held: StoredNode, make: bool, io: &mut impl NodeIo) -> Self {
        let status = start(DiskOp::Read, io);
        Self {
            identity,
            held,
            make,
            status,
        }
    }

    /// Replaces the record. Only to be called while the status is [`StoreStatus::Held`].
    pub fn put(&mut self, stored: StoredNode, io: &mut impl NodeIo) {
        self.status = self.write(stored, io);
    }

    /// Goes on if the operation under way has finished, and says how things stand.
    pub fn poll(&mut self, io: &mut impl NodeIo) -> StoreStatus {
        if let StoreStatus::Working(op) = self.status {
            if let Some(end) = io.finished() {
                self.status = self.next(op, end, io);
            }
        }
        self.status
    }

    /// The record the disk holds once the status is [`StoreStatus::Held`].
    #[must_use]
    pub const fn held(&self) -> &StoredNode {
        &self.held
    }

    fn next(&mut self, op: DiskOp, end: Finished, io: &mut impl NodeIo) -> StoreStatus {
        match (op, end) {
            (DiskOp::Read, Finished::Done)
                if cfg!(ultrastate_mutant = "node_trusts_read")
                    || cfg!(ultrastate_mutant = "node_only_syncs") =>
            {
                match Record::read(io.record(), &self.identity) {
                    Ok(stored) => self.held = stored,
                    Err(_) => return StoreStatus::Refused,
                }
                if cfg!(ultrastate_mutant = "node_trusts_read") {
                    StoreStatus::Held
                } else {
                    start(DiskOp::SyncDirectory, io)
                }
            }
            (DiskOp::Write, Finished::Done) if cfg!(ultrastate_mutant = "node_no_sync") => {
                start(DiskOp::Rename, io)
            }
            (DiskOp::Rename, Finished::Done)
                if cfg!(ultrastate_mutant = "node_directory_unsynced")
                    || cfg!(ultrastate_mutant = "node_made_early") && self.make =>
            {
                StoreStatus::Held
            }
            (DiskOp::Sync, Finished::Failed)
                if cfg!(ultrastate_mutant = "node_after_failed_sync") =>
            {
                start(DiskOp::Rename, io)
            }
            (DiskOp::Read, Finished::Done) => match Record::read(io.record(), &self.identity) {
                Ok(stored) => self.write(stored, io),
                Err(_) => StoreStatus::Refused,
            },
            (DiskOp::Read, Finished::Missing) if self.make => self.write(self.held, io),
            (DiskOp::Read, Finished::Missing) => StoreStatus::Refused,
            (_, Finished::Missing | Finished::Failed) => StoreStatus::Failed,
            (DiskOp::Write, Finished::Done) => start(DiskOp::Sync, io),
            (DiskOp::Sync, Finished::Done) => start(DiskOp::Rename, io),
            (DiskOp::Rename, Finished::Done) => start(DiskOp::SyncDirectory, io),
            (DiskOp::SyncDirectory, Finished::Done) => StoreStatus::Held,
        }
    }

    fn write(&mut self, stored: StoredNode, io: &mut impl NodeIo) -> StoreStatus {
        self.make &= cfg!(ultrastate_mutant = "node_made_early");
        self.held = stored;
        Record::write(io.record(), &self.identity, &stored);
        start(DiskOp::Write, io)
    }
}

fn start(op: DiskOp, io: &mut impl NodeIo) -> StoreStatus {
    io.start(op);
    StoreStatus::Working(op)
}
