// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An I/O on which nothing ever finishes.

use synod_node::{DiskOp, Finished, NodeIo, RECORD};

/// Notes whether the program asked anything of it.
pub struct StillIo {
    record: [u8; RECORD],
    touched: bool,
}

impl StillIo {
    pub const fn new() -> Self {
        Self {
            record: [0; RECORD],
            touched: false,
        }
    }

    /// Whether an operation was started, a message sent, or a decree told.
    pub const fn is_touched(&self) -> bool {
        self.touched
    }
}

impl NodeIo for StillIo {
    fn record(&mut self) -> &mut [u8; RECORD] {
        &mut self.record
    }

    fn start(&mut self, _: DiskOp) {
        self.touched = true;
    }

    fn finished(&mut self) -> Option<Finished> {
        None
    }

    fn send(&mut self, _: i32, _: &[u8]) {
        self.touched = true;
    }

    fn tell(&mut self, _: i32) {
        self.touched = true;
    }
}
