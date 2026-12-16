// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 642ace1029bcec51695fe1a091c9edfc24f709f6ee94ecf7beda3466c039c271

//! The type `StepAgreement`.

mod pairs;
mod step_agreement_observer;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use dashmap::DashSet;
use ultrastate_tla::{Oracle, OracleError, ValueKey};
use vsr::{step, Event, Node};

use crate::Alpha;

use self::pairs::Pairs;

/// Step agreement: for each distinct pair of node and event it is given, the generated `step`
/// and `tla-rs`'s `Step` agree through α, on the node's next state and its outbox. As the
/// observer of an exploration it is given every pair the exploration applies.
///
/// It counts the pairs given, repeats included, the distinct pairs given and those checked, and
/// keeps the first disagreement, naming the node, the event and both results; after it, no
/// pair is checked. Clones share the pairs and counts: one observes the exploration, another
/// reads them after.
#[derive(Clone)]
pub struct StepAgreement {
    shared: Arc<Pairs>,
}

impl StepAgreement {
    /// Step agreement through `oracle`, with no pair given.
    #[must_use]
    pub fn new(oracle: Oracle) -> Self {
        Self {
            shared: Arc::new(Pairs {
                oracle,
                given: DashSet::new(),
                shown: AtomicUsize::new(0),
                checked: AtomicUsize::new(0),
                failure: Mutex::new(None),
            }),
        }
    }

    /// Checks `node` taking `event`, unless the pair was given before or a disagreement was
    /// found.
    pub fn check(&self, node: Node, event: Event) {
        let _: usize = self.shared.shown.fetch_add(1, Ordering::Relaxed);
        if !self.shared.given.insert((node, event)) || self.failure().is_some() {
            return;
        }
        match self.compare(node, event) {
            Ok(None) => {}
            Ok(Some(disagreement)) => self.fail(disagreement),
            Err(error) => self.fail(format!(
                "the oracle failed on the node {node:?} taking {event:?}: {error}"
            )),
        }
    }

    /// The pairs given, repeats included: as the observer of an exploration, the actions its
    /// expanded states offer.
    #[must_use]
    pub fn shown(&self) -> usize {
        self.shared.shown.load(Ordering::Relaxed)
    }

    /// The distinct pairs given.
    #[must_use]
    pub fn applied(&self) -> usize {
        self.shared.given.len()
    }

    /// The distinct pairs checked.
    #[must_use]
    pub fn checked(&self) -> usize {
        self.shared.checked.load(Ordering::Relaxed)
    }

    /// The first disagreement, if any.
    #[must_use]
    pub fn failure(&self) -> Option<String> {
        self.shared
            .failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// `None` when `step` and `Step` agree on `node` taking `event`; else the disagreement.
    fn compare(&self, node: Node, event: Event) -> Result<Option<String>, OracleError> {
        let oracle = &self.shared.oracle;
        let (node_value, event_value) = (node.alpha(oracle)?, event.alpha(oracle)?);
        let spec = oracle.step(&node_value, &event_value)?;
        let generated = step(node, event).alpha(oracle)?;
        let _: usize = self.shared.checked.fetch_add(1, Ordering::Relaxed);
        if ValueKey::new(generated.clone())? == ValueKey::new(spec.clone())? {
            return Ok(None);
        }
        Ok(Some(format!(
            "step and Step disagree\nnode: {node:?}\n  as {node_value}\nevent: {event:?}\n  as \
             {event_value}\ngenerated: {generated}\ntla-rs: {spec}"
        )))
    }

    /// Keeps `disagreement` unless one is kept.
    fn fail(&self, disagreement: String) {
        let mut kept = self
            .shared
            .failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if kept.is_none() {
            *kept = Some(disagreement);
        }
    }
}
