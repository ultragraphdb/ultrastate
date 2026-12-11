// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A run reported to a reporter.

use crate::utils_tests::linear_equation::LinearEquation;
use crate::utils_tests::unbounded::Unbounded;
use std::collections::BTreeMap;
use std::time::Duration;
use ultrastate_sweep::{
    Bound, Model, Receipt, ReportDiscovery, Reporter, SweepError, WriteReporter,
};

#[test]
fn report_includes_counts_property_names_and_paths() {
    let mut written: Vec<u8> = Vec::new();
    let _checker = LinearEquation { a: 2, b: 10, c: 14 }
        .checker()
        .spawn_bfs()
        .report(&mut WriteReporter::new(&mut written));
    let output = String::from_utf8(written).unwrap();
    assert!(
        output.contains("Done. states=65536, events=131072, steps=131072, depth=510, sec="),
        "{output:?}"
    );
    assert!(
        output.contains("Complete: every state within the bounds was visited.\n"),
        "{output:?}"
    );
    assert!(
        output.ends_with(
            "Discovered \"solvable\" example Path[3]:\n\
             - IncreaseX\n\
             - IncreaseX\n\
             - IncreaseY\n\
             Action index path: 0/0/0/1\n"
        ),
        "{output:?}"
    );

    let mut dfs_written: Vec<u8> = Vec::new();
    let _dfs = LinearEquation { a: 2, b: 10, c: 14 }
        .checker()
        .spawn_dfs()
        .report(&mut WriteReporter::new(&mut dfs_written));
    let dfs_output = String::from_utf8(dfs_written).unwrap();
    assert!(
        dfs_output.contains("Done. states=65536, events=131072, steps=131072, depth="),
        "{dfs_output:?}"
    );
    let expected = format!(
        "Discovered \"solvable\" example Path[27]:\n{}Action index path: 0{}\n",
        "- IncreaseY\n".repeat(27),
        "/1".repeat(27)
    );
    assert!(dfs_output.ends_with(&expected), "{dfs_output:?}");
}

/// A reporter that keeps what it receives, reporting often.
#[derive(Default)]
struct Recording {
    checking: Vec<(Receipt, bool)>,
    outcome: Option<Result<Receipt, SweepError>>,
    discoveries: Vec<&'static str>,
}

impl<M: Model> Reporter<M> for Recording {
    fn report_checking(&mut self, receipt: &Receipt, done: bool) {
        self.checking.push((*receipt, done));
    }

    fn report_outcome(&mut self, outcome: &Result<Receipt, SweepError>) {
        self.outcome = Some(outcome.clone());
    }

    fn report_discoveries(
        &mut self,
        _model: &M,
        discoveries: BTreeMap<&'static str, ReportDiscovery<M>>,
    ) where
        M::Action: std::fmt::Debug + PartialEq,
        M::State: PartialEq,
    {
        self.discoveries.extend(discoveries.keys());
    }

    fn delay(&self) -> Duration {
        Duration::from_millis(5)
    }
}

#[test]
fn a_reporter_receives_counts_until_done_then_the_discoveries() {
    let mut reporter = Recording::default();
    let checker = Unbounded
        .checker()
        .timeout(Duration::from_millis(100))
        .spawn_bfs()
        .report(&mut reporter);
    assert!(checker.is_done());
    let (last, done) = reporter.checking.last().copied().unwrap();
    assert!(done);
    assert!(reporter.checking.len() > 1, "reported while running");
    assert!(reporter.checking[..reporter.checking.len() - 1]
        .iter()
        .all(|(_, report_done)| !report_done));
    assert_eq!(last.states(), checker.receipt().states());
    assert_eq!(reporter.discoveries, vec!["depth 2"]);
    assert!(matches!(
        reporter.outcome,
        Some(Err(SweepError::Bounded {
            bound: Bound::Time(_),
            ..
        }))
    ));
}

#[test]
fn an_incomplete_run_is_reported_with_its_bound() {
    let mut written: Vec<u8> = Vec::new();
    let _checker = Unbounded
        .checker()
        .max_states(10)
        .spawn_dfs()
        .report(&mut WriteReporter::new(&mut written));
    let output = String::from_utf8(written).unwrap();
    assert!(
        output.contains("Incomplete: the run reached the bound of 10 states"),
        "{output:?}"
    );
}

#[test]
fn the_default_delay_is_a_second() {
    let mut written = Vec::<u8>::new();
    let reporter = WriteReporter::new(&mut written);
    assert_eq!(
        <WriteReporter<'_, Vec<u8>> as Reporter<LinearEquation>>::delay(&reporter),
        Duration::from_secs(1)
    );
}
