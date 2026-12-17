// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 3969652ac96654fd54eb2c6fe3bb4f5a484417f2b4053bca8c4edfabb726ef38

//! Step agreement on the arms whose calls the obligations abstract.

use std::sync::atomic::{AtomicU64, Ordering};

use raft_sessions::{step, Event, Node, NodeOut};
use ultrastate_tla::{Obligations, Oracle};

use super::decode;
use crate::utils::node_fields::{same_field, NODE_FIELDS};
use crate::CheckError;

/// Compares `step` with what arm `index` of `Step` gives, when the obligations abstract its
/// calls, on every value of the fields the arm reads and every event of its tag. The fields it
/// does not read take two values each. Returns the pairs compared, 0 for any other arm, and the
/// failure at the least node.
///
/// # Errors
/// [`CheckError::Obligations`] on an inconsistency of the obligations.
pub(super) fn compare_classes(
    obligations: &Obligations<'_>,
    oracle: &Oracle,
    index: usize,
) -> Result<(u64, Option<String>), CheckError> {
    let Some(classes) = obligations.classes(index)? else {
        return Ok((0, None));
    };
    let events: Result<Vec<Event>, String> = classes
        .events()
        .iter()
        .map(|event| decode(oracle, event))
        .collect();
    let outcomes: Result<Vec<NodeOut>, String> = (classes.outcomes().iter())
        .map(|outcome| decode(oracle, outcome.result()))
        .collect();
    let (events, outcomes) = match (events, outcomes) {
        (Ok(events), Ok(outcomes)) => (events, outcomes),
        (Err(failure), _) | (_, Err(failure)) => return Ok((0, Some(failure))),
    };
    let compared = AtomicU64::new(0);
    let failure = classes.visit(|value, first| {
        let node: Node = match decode(oracle, value) {
            Ok(node) => node,
            Err(failure) => return Some(failure),
        };
        let expected = outcomes.iter().zip(classes.outcomes()).skip(first);
        for (event, (outcome, class)) in events.iter().zip(expected) {
            let generated = step(node, *event);
            let agrees = generated.out() == outcome.out()
                && (0..NODE_FIELDS.len())
                    .zip(class.kept())
                    .all(|(field, kept)| {
                        let from = if *kept { node } else { outcome.node() };
                        same_field(generated.node(), from, field)
                    });
            if !agrees {
                return Some(format!(
                    "step and Step disagree\nnode: {node:?}\nevent: {event:?}\ngenerated: \
                     {generated:?}\ntla-rs, but for the fields kept: {outcome:?}"
                ));
            }
        }
        let count = u64::try_from(events.len()).unwrap_or(u64::MAX);
        let _: u64 = compared.fetch_add(count, Ordering::Relaxed);
        None
    })?;
    let short = u128::from(compared.load(Ordering::Relaxed)) != classes.pairs();
    let failure = failure.or_else(|| {
        short.then(|| {
            format!(
                "fewer than the {} pairs of an abstracted arm compared",
                classes.pairs()
            )
        })
    });
    Ok((compared.into_inner(), failure))
}
