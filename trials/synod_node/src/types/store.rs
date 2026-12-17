// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `Store`.

use crate::{DiskOp, Finished, Identity, NodeIo, Place, Record, StoredNode};

/// Whether the store holds its record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(clippy::exhaustive_enums, reason = "the program has to act on each")]
pub enum StoreStatus {
    /// An operation is under way.
    Working,
    /// Both copies hold [`Store::held`], on the disk itself, and were read back.
    Held,
    /// There is no file, or neither copy can be used.
    Refused,
    /// An operation failed, or a copy read back is not what was written. What the disk holds is
    /// known only after reading it anew.
    Failed,
}

/// The record of a node in two copies, so that no single damaged block destroys it.
///
/// At any moment, one copy is whole on the disk itself. So the second is not touched before the first
/// was written, synced and read back; and a start finds out first which copy the disk surely holds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Store {
    identity: Identity,
    held: StoredNode,
    job: Job,
    at: usize,
    status: StoreStatus,
}

/// A row of disk operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Job {
    /// Makes the file with both copies.
    Create,
    /// Reads both copies. Once the first has been read, it is kept here if it can be used.
    Find(Option<StoredNode>),
    /// Writes both copies, beginning with the one at this place.
    Rewrite(Place),
}

impl Store {
    /// Makes the file of a new node.
    pub fn create(identity: Identity, stored: StoredNode, io: &mut impl NodeIo) -> Self {
        Self::begin(identity, stored, Job::Create, io)
    }

    /// Opens the file of a node, takes a copy that can be used, and writes both again: after a failed
    /// sync, what was read may be in the system's memory alone, and never reach the disk.
    pub fn open(identity: Identity, io: &mut impl NodeIo) -> Self {
        let unknown = StoredNode::from_fields([0; StoredNode::FIELDS]);
        Self::begin(identity, unknown, Job::Find(None), io)
    }

    fn begin(identity: Identity, held: StoredNode, job: Job, io: &mut impl NodeIo) -> Self {
        let mut store = Self {
            identity,
            held,
            job,
            at: 0,
            status: StoreStatus::Working,
        };
        store.status = store.run(job, io);
        store
    }

    /// Replaces the record. Only to be called while the status is [`StoreStatus::Held`].
    pub fn put(&mut self, stored: StoredNode, io: &mut impl NodeIo) {
        self.held = stored;
        self.status = self.run(Job::Rewrite(Place::First), io);
    }

    /// Goes on if an operation has finished, and says how things stand.
    pub fn poll(&mut self, io: &mut impl NodeIo) -> StoreStatus {
        if self.status == StoreStatus::Working {
            if let Some(end) = io.finished() {
                self.status = self.next(end, io);
            }
        }
        self.status
    }

    /// The record both copies hold once the status is [`StoreStatus::Held`].
    #[must_use]
    pub const fn held(&self) -> &StoredNode {
        &self.held
    }

    fn next(&mut self, end: Finished, io: &mut impl NodeIo) -> StoreStatus {
        match (self.job, self.op(), end) {
            (Job::Find(_), Some(DiskOp::Read(Place::First)), _) => {
                self.job = Job::Find(self.copy_at(Place::First, end, io));
            }
            (Job::Find(first), Some(DiskOp::Read(Place::Second)), _) => {
                let second = self.copy_at(Place::Second, end, io);
                return self.choose(first, second, io);
            }
            (Job::Find(_), _, Finished::Missing) => return StoreStatus::Refused,
            (_, _, Finished::Missing | Finished::Failed) => return StoreStatus::Failed,
            (Job::Create | Job::Rewrite(_), Some(DiskOp::Read(place)), Finished::Done) => {
                if self.copy_at(place, end, io) != Some(self.held) {
                    return StoreStatus::Failed;
                }
            }
            (_, _, Finished::Done) => {}
        }
        self.at += 1;
        self.start(io)
    }

    /// Takes the first copy if it can be used, else the second, and begins with the other.
    ///
    /// Two copies that differ are from a put that was cut off before its second write. The second is
    /// on the disk, and the first perhaps not, so there the first is written first.
    fn choose(
        &mut self,
        first: Option<StoredNode>,
        second: Option<StoredNode>,
        io: &mut impl NodeIo,
    ) -> StoreStatus {
        let (taken, begin) = match (first, second) {
            (Some(new), Some(old)) if new != old => (new, Place::First),
            (Some(stored), _) => (stored, Place::Second),
            (None, Some(stored)) => (stored, Place::First),
            (None, None) => return StoreStatus::Refused,
        };
        self.held = taken;
        self.run(Job::Rewrite(begin), io)
    }

    /// The copy just read from `place`, if it can be used.
    fn copy_at(&self, place: Place, end: Finished, io: &mut impl NodeIo) -> Option<StoredNode> {
        match end {
            Finished::Done => Record::read(io.block(), &self.identity, place).ok(),
            Finished::Missing | Finished::Failed => None,
        }
    }

    fn run(&mut self, job: Job, io: &mut impl NodeIo) -> StoreStatus {
        self.job = job;
        self.at = 0;
        self.start(io)
    }

    /// Starts the operation that is due, or ends the job: every job but `Find` ends after its last.
    fn start(&self, io: &mut impl NodeIo) -> StoreStatus {
        let Some(op) = self.op() else {
            return StoreStatus::Held;
        };
        if let DiskOp::Write(place) = op {
            Record::write(io.block(), &self.identity, place, &self.held);
        }
        io.start(op);
        StoreStatus::Working
    }

    /// The operation that is due; `None` after the job's last.
    fn op(&self) -> Option<DiskOp> {
        use DiskOp::{Create, Open, Read, Sync, SyncDirectory, Write};
        use Place::{First, Second};
        match self.job {
            Job::Create => {
                let ops = [
                    Create,
                    Write(First),
                    Write(Second),
                    Sync,
                    SyncDirectory,
                    Read(First),
                    Read(Second),
                ];
                ops.get(self.at).copied()
            }
            // The sync: a copy read may otherwise be in the system's memory alone.
            Job::Find(_) => {
                let ops = [Open, Sync, Read(First), Read(Second)];
                ops.get(self.at).copied()
            }
            // The last read: the second write may have hit the first copy.
            Job::Rewrite(place) => {
                let ops = [
                    Write(place),
                    Sync,
                    Read(place),
                    Write(place.other()),
                    Sync,
                    Read(place.other()),
                    Read(place),
                ];
                ops.get(self.at).copied()
            }
        }
    }
}
