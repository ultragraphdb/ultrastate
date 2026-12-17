// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use election::{ID, NO_VOTE};

use crate::Status;

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "node {}: ", self.node.me())?;
        match self.node.vote() {
            NO_VOTE => write!(f, "has not voted")?,
            vote => write!(f, "voted for {vote}")?,
        }
        if self.node.backers() != 0 {
            write!(f, ", has the votes of")?;
            for id in ID
                .into_iter()
                .filter(|id| self.node.backers() >> id & 1 == 1)
            {
                write!(f, " {id}")?;
            }
        }
        if self.node.leader() {
            write!(f, ", LEADS")?;
        }
        Ok(())
    }
}
