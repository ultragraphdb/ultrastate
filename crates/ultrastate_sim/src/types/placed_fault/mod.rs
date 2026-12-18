// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A fault placed on one operation.

/// A fault placed on the operation of a given number
/// ([`Disk::place`](crate::Disk::place)), whatever the rates are.
///
/// A write that lies within one sector has no sector boundary to be cut
/// at: [`PlacedFault::TornReported`] and [`PlacedFault::TornSilent`] then
/// write nothing (the first fails with [`DiskError::Io`](crate::DiskError::Io),
/// the second reports the whole length, as a silent lost write), and
/// [`PlacedFault::ShortWrite`] writes it whole, as if no fault were placed.
///
/// On a sync every kind but [`PlacedFault::FailAfter`] is
/// [`PlacedFault::Fail`]: the sync fails and the writes it would have
/// covered never become durable, as a failed sync by rate does (Linux marks
/// the dirty pages clean after a failed writeback). `FailAfter` on a sync
/// makes those writes durable, and then fails. On any other operation that
/// is no write or read, every kind but `FailAfter` is `Fail`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlacedFault {
    /// Fail before taking effect: an immediate error of the device.
    Fail,
    /// Take effect, then fail: a completion lost or failed after the
    /// device did the work.
    FailAfter,
    /// Cut a write at a sector boundary and report how much was written:
    /// a short `write(2)`. A write within one sector is written whole.
    ShortWrite,
    /// Write a prefix of whole sectors and fail: a reported torn write. A
    /// write within one sector writes nothing.
    TornReported,
    /// Write a prefix of whole sectors and report the whole length: a
    /// torn write the drive does not notice. A write within one sector
    /// writes nothing.
    TornSilent,
    /// Write nothing and fail: a reported lost write.
    LostReported,
    /// Write nothing and report the whole length: a write lost in the
    /// drive's volatile cache.
    LostSilent,
    /// Write at another offset of the file, whole sectors away, and report
    /// success: firmware that writes to the wrong block.
    MisdirectedWrite,
    /// Read from another offset of the file, whole sectors away, and
    /// report success: bytes that were written, and verify, but lie
    /// elsewhere. On an operation that is no read it is
    /// [`PlacedFault::Fail`].
    MisdirectedRead,
}
