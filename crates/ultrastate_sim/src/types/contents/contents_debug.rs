// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Contents as a reader sees them in a test.

use crate::Contents;
use std::fmt;

/// Whether all is durable, and each path with the length of its bytes, or
/// `dir` for a directory.
impl fmt::Debug for Contents {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut list = f.debug_map();
        for i in 0..self.len() {
            let path = String::from_utf8_lossy(self.path(i));
            let _: &mut fmt::DebugMap<'_, '_> = match self.bytes(i) {
                Some(bytes) => list.entry(&path, &bytes.len()),
                None => list.entry(&path, &"dir"),
            };
        }
        list.finish()?;
        if !self.durable() {
            f.write_str(" (not all durable)")?;
        }
        Ok(())
    }
}
