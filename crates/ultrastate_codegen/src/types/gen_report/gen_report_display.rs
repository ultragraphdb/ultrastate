// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::GenReport;

impl fmt::Display for GenReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "wrote {} (Int = {}, Set = {})",
            self.path.display(),
            self.int_type,
            self.set_type
        )?;
        write!(f, "\n{}", self.publish)?;
        if let Some(check) = &self.check {
            write!(f, "\n{check}")?;
        }
        if let Some(paths) = &self.paths {
            write!(f, "\nwrote {}", paths.display())?;
        }
        Ok(())
    }
}
