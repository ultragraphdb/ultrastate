// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// How a job ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JobEnd {
    /// The command ended by itself, with this exit status as a shell gives it: 128 and the
    /// signal's number after a signal, 127 for a program that does not exist. `None` where
    /// something other than the gate ended the shell that leads the job.
    Finished(Option<i32>),
    /// The gate ended it above the memory cap.
    MemoryCap,
    /// The gate ended it past the time cap.
    TimeCap,
}
