// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Running a gate's commands in parallel under caps, so that none of them leaves a process
//! behind.
//!
//! Each [`Job`] runs in a process group of its own, led by a small `sh`. The shell ends the whole
//! group when the job ends, and when the pipe closes that the gate alone holds open: the gate
//! closes it at a cap, and the system closes it when the gate ends, by an error, by Ctrl-C or by
//! `kill -9`. One `ps` every 200 ms measures all groups. A process that leaves its group is
//! neither measured nor ended.

mod caps;
mod group;
mod job;
mod job_end;
mod job_report;
mod runner;
mod sample;

pub use caps::Caps;
pub use job::Job;
pub use job_end::JobEnd;
pub use job_report::JobReport;
pub use runner::Runner;
