// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

/// How many cases one configuration gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseCounts {
    configuration: String,
    compared: Vec<(&'static str, u64)>,
    pairs_left_out: Option<u128>,
    undefined: u64,
}

impl CaseCounts {
    pub(super) fn new(
        configuration: &str,
        compared: Vec<(&'static str, u64)>,
        pairs_left_out: Option<u128>,
        undefined: u64,
    ) -> Self {
        Self {
            configuration: configuration.to_owned(),
            compared,
            pairs_left_out,
            undefined,
        }
    }

    /// The configuration, as `proof.txt` names it.
    #[must_use]
    pub fn configuration(&self) -> &str {
        &self.configuration
    }

    /// Each kind of case with the number of its cases.
    #[must_use]
    pub fn compared(&self) -> &[(&'static str, u64)] {
        &self.compared
    }

    /// The pairs of a node in `Node` and an event in `Event` on which `Step` is not compared;
    /// `None` if there are more than 2^128.
    #[must_use]
    pub fn pairs_left_out(&self) -> Option<u128> {
        self.pairs_left_out
    }

    /// The changed states and the pairs that were drawn and dropped, because `tla-rs` finds no
    /// value for them, as TLA+ leaves it open.
    #[must_use]
    pub fn undefined(&self) -> u64 {
        self.undefined
    }
}

impl fmt::Display for CaseCounts {
    /// `config/Two.cfg: InitNode 2, Step 672 (0 pairs left out), ...`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:", self.configuration)?;
        for (at, (kind, count)) in self.compared.iter().enumerate() {
            let comma = if at == 0 { "" } else { "," };
            write!(f, "{comma} {kind} {count}")?;
        }
        match self.pairs_left_out {
            Some(count) => write!(f, "; pairs left out {count}")?,
            None => f.write_str("; pairs left out more than 2^128")?,
        }
        write!(f, "; undefined {}", self.undefined)
    }
}
