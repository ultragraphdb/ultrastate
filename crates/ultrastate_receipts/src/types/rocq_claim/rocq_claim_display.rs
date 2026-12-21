// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt::{self, Display, Formatter};

use crate::{Kind, RocqClaim, RocqSubject};

/// The claim's line in a record, without its line break: what was accepted, a colon, and the
/// files it rests on, those of one kind after the kind's name.
impl Display for RocqClaim {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.subject() {
            RocqSubject::Comparison(cases) => {
                let mut before = "- Comparison of ";
                for (name, count) in cases {
                    write!(f, "{before}{count} `{name}`")?;
                    before = ", ";
                }
            }
            RocqSubject::Lemma { name, file } => write!(f, "- Lemma `{name}` by `{file}`")?,
            RocqSubject::Theorem { name, file } => write!(f, "- Theorem `{name}` by `{file}`")?,
        }
        let mut last: Option<Kind> = None;
        for (kind, name) in self.rests_on() {
            if *kind == Kind::Proof && Some(name.as_str()) == self.subject().file() {
                continue;
            }
            match last {
                Some(known) if known == *kind => write!(f, ", `{name}`")?,
                Some(_) => write!(f, "; {kind} `{name}`")?,
                None => write!(f, ": {kind} `{name}`")?,
            }
            last = Some(*kind);
        }
        Ok(())
    }
}
