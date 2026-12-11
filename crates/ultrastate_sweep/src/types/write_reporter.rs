// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A reporter that writes lines of text.

use crate::{Model, Receipt, ReportDiscovery, Reporter, SweepError};
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::io::Write;

/// A [`Reporter`] that writes to `W`: a line of counts for each report, a
/// line of the outcome, and each discovery with its actions and action
/// indices. Errors writing
/// are ignored.
pub struct WriteReporter<'a, W> {
    writer: &'a mut W,
}

impl<'a, W> WriteReporter<'a, W> {
    /// A reporter writing to `writer`.
    pub fn new(writer: &'a mut W) -> Self {
        Self { writer }
    }
}

impl<M: Model, W: Write> Reporter<M> for WriteReporter<'_, W> {
    fn report_checking(&mut self, receipt: &Receipt, done: bool) {
        let status = if done { "Done" } else { "Checking" };
        let _written: std::io::Result<()> = writeln!(self.writer, "{status}. {receipt}");
    }

    fn report_outcome(&mut self, outcome: &Result<Receipt, SweepError>) {
        let _written: std::io::Result<()> = match outcome {
            Ok(_) => writeln!(
                self.writer,
                "Complete: every state within the bounds was visited."
            ),
            Err(error) => writeln!(self.writer, "Incomplete: {error}."),
        };
    }

    fn report_discoveries(
        &mut self,
        model: &M,
        discoveries: BTreeMap<&'static str, ReportDiscovery<M>>,
    ) where
        M::Action: Debug + PartialEq,
        M::State: PartialEq,
    {
        for (name, discovery) in discoveries {
            let encoded = discovery
                .path()
                .encode(model)
                .unwrap_or_else(|error| error.to_string());
            let _written: std::io::Result<()> = writeln!(
                self.writer,
                "Discovered \"{}\" {} {}Action index path: {encoded}",
                name,
                discovery.classification(),
                discovery.path(),
            );
        }
    }
}
