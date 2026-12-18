// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A simulated disk, and the chooser that answers every random decision of
//! a simulation or an exploration. For tests alone: the crate has no
//! dependencies, names no I/O interface, and is not published.
//!
//! Every random decision goes through a [`Chooser`]: one drawn from a seed,
//! or one whose answers come from a [`Script`], so that an explorer can try
//! every answer to every decision and a list of answers replays as an
//! ordinary test. A [`Digester`] folds what decides a world's future into
//! 128 bits, and a part that leaves out its history implements [`Digest`].
//!
//! A [`Disk`] holds files and directories, with what is written apart from
//! what is durable, and the faults of a real disk, each drawn at a rate or
//! placed on an operation. Its [`Contents`] compare two disks by what they
//! hold.
//!
//! The design follows TigerBeetle's deterministic simulation testing
//! (<https://github.com/tigerbeetle/tigerbeetle>): one seed decides every
//! random choice, so a run replays exactly, and simulated storage injects
//! the faults of real disks.

#![deny(unsafe_code)]

mod errors;
mod traits;
mod types;

pub use errors::DiskError;
pub use traits::{Digest, Gather};
pub use types::{
    Asked, Branch, Chooser, Contents, Decision, Digester, Disk, DiskConfig, DiskFaultCounters,
    DiskFaults, Fault, Kind, OpenFlags, PlacedFault, Prng, Script, Status,
};
