// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Finds, in the Rust source of a generated core, the fields of the node each arm of `step` reads.
//!
//! [`CoreSource::parse`] takes the core's files and [`CoreSource::arm_reads`] walks `step` arm by
//! arm. For every node and event, the fields an arm reads and the event decide
//! - whether the arm's evaluation ends, and the message it sends;
//! - for each part of each other field of the next node, whether the step keeps that part of the
//!   node it took or writes a value, and which value.
//!
//! The walk knows the expressions the generator prints. Any other counts as a read of the whole
//! node, so a construct it does not know can make a check fail and never pass.

#![forbid(unsafe_code)]
#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "syn's enums may grow: a form not named is one the walk does not follow"
)]

mod errors;
mod types;

pub use errors::SourceError;
pub use types::{ArmReads, CoreSource};
