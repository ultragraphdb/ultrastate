// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::PublishReport;

impl fmt::Display for PublishReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "published {}: {} written, {} unchanged, {} removed",
            self.dir.display(),
            self.written.len(),
            self.kept.len(),
            self.removed.len()
        )
    }
}
