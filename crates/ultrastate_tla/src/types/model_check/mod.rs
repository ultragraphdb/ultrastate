// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_checker::plan::{Plan, plan};
use tla_tools_checker::{Options, Outcome, Status, check};
use tla_tools_eval::Evaluator;

use crate::TlaModel;

/// `tla-rs`'s model check of a [`TlaModel`], as TLC checks it: every state reachable under the
/// configuration's specification, searched breadth first, with each invariant checked on every
/// state, each property's state predicates on the initial states, its actions on every step,
/// and its temporal parts by liveness checking once the search ends. It evaluates the model as
/// the oracle does, without Java overrides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelCheck {
    status: &'static str,
    violation: Option<String>,
    message: Option<String>,
    distinct: Option<u64>,
    generated: Option<u64>,
    depth: Option<u64>,
    invariants: Vec<String>,
    properties: Vec<String>,
    state_properties: Vec<String>,
    initial_predicates: Vec<String>,
    action_properties: Vec<String>,
    temporal_properties: Vec<String>,
    refinements: Vec<(String, String)>,
    deadlock: bool,
}

impl ModelCheck {
    /// Checks `model` on `workers` threads; at least one. `tla-rs` searches with one when the
    /// model has temporal parts to check.
    #[must_use]
    pub fn run(model: &TlaModel, workers: usize) -> Self {
        let config = model.config();
        let options = Options {
            workers: workers.max(1),
            variable_order: model.variable_order().map(<[String]>::to_vec),
            ..Options::default()
        };
        let outcome = check(
            model.module().spec().clone(),
            config,
            &options,
            Evaluator::clone,
        );
        let mut checked = Self::of(&outcome);
        checked.invariants = (config.invariants.iter())
            .map(|name| name.as_str().to_owned())
            .collect();
        checked.deadlock = config.check_deadlock;
        for name in &config.properties {
            let (parts, instance) = parts_of(model, name.as_str());
            let name = name.as_str().to_owned();
            checked.properties.push(name.clone());
            if let Some(module) = instance {
                checked.refinements.push((name.clone(), module));
            }
            for (has, names) in [
                (!parts.invariants.is_empty(), &mut checked.state_properties),
                (
                    !parts.initial_predicates.is_empty(),
                    &mut checked.initial_predicates,
                ),
                (
                    !parts.action_properties.is_empty(),
                    &mut checked.action_properties,
                ),
                (
                    !parts.properties.is_empty(),
                    &mut checked.temporal_properties,
                ),
            ] {
                if has {
                    names.push(name.clone());
                }
            }
        }
        checked
    }

    /// The figures of `outcome`, with nothing named as checked.
    fn of(outcome: &Outcome) -> Self {
        Self {
            status: outcome.status.name(),
            violation: outcome.violation.clone(),
            message: outcome.message.clone(),
            distinct: outcome.distinct,
            generated: outcome.generated,
            depth: outcome.depth,
            invariants: Vec::new(),
            properties: Vec::new(),
            state_properties: Vec::new(),
            initial_predicates: Vec::new(),
            action_properties: Vec::new(),
            temporal_properties: Vec::new(),
            refinements: Vec::new(),
            deadlock: false,
        }
    }

    /// Whether `tla-rs` found every check to hold: its status is `success`.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.status == Status::Success.name()
    }

    /// `tla-rs`'s verdict: `success`, `invariant-violation`, `liveness-violation`, `deadlock`,
    /// `property-violation`, `error`, or another of its statuses.
    #[must_use]
    pub fn status(&self) -> &str {
        self.status
    }

    /// The invariant or property `tla-rs` found violated, by name.
    #[must_use]
    pub fn violation(&self) -> Option<&str> {
        self.violation.as_deref()
    }

    /// `tla-rs`'s error, or what the model uses that it does not support.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    /// The distinct states found, after a complete search.
    #[must_use]
    pub fn distinct(&self) -> Option<u64> {
        self.distinct
    }

    /// The states generated, initial states and repeats included, after a complete search.
    #[must_use]
    pub fn generated(&self) -> Option<u64> {
        self.generated
    }

    /// The states on the longest shortest path from an initial state, the initial state
    /// counting one, after a complete search.
    #[must_use]
    pub fn depth(&self) -> Option<u64> {
        self.depth
    }

    /// The configuration's invariants, each checked on every state.
    #[must_use]
    pub fn invariants(&self) -> &[String] {
        &self.invariants
    }

    /// The configuration's properties.
    #[must_use]
    pub fn properties(&self) -> &[String] {
        &self.properties
    }

    /// The configuration's properties with a part `[]P`, whose `P` is checked on every state.
    #[must_use]
    pub fn state_properties(&self) -> &[String] {
        &self.state_properties
    }

    /// The configuration's properties with state predicates, checked on the initial states.
    #[must_use]
    pub fn initial_predicates(&self) -> &[String] {
        &self.initial_predicates
    }

    /// The configuration's properties with a part `[][A]_v`, whose `[A]_v` is checked on every
    /// step.
    #[must_use]
    pub fn action_properties(&self) -> &[String] {
        &self.action_properties
    }

    /// The configuration's properties with other temporal parts, which liveness checking
    /// checks.
    #[must_use]
    pub fn temporal_properties(&self) -> &[String] {
        &self.temporal_properties
    }

    /// The module of the instance every part of the property `name` is a definition of, as
    /// for `I!Spec` with `I == INSTANCE M`: the module `M` the property states a refinement of.
    #[must_use]
    pub fn refined_module(&self, name: &str) -> Option<&str> {
        (self.refinements.iter())
            .find(|(property, _)| property == name)
            .map(|(_, module)| module.as_str())
    }

    /// Whether the search checks for deadlock: the configuration's `CHECK_DEADLOCK`.
    #[must_use]
    pub fn checks_deadlock(&self) -> bool {
        self.deadlock
    }
}

/// The parts `tla-rs` splits the property `name` of `model`'s configuration into, planned on
/// their own, and the module of the instance whose definitions they all are; no parts when it
/// refuses the property, as the check then reports.
fn parts_of(model: &TlaModel, name: &str) -> (Plan, Option<String>) {
    let mut config = model.config().clone();
    config.invariants.clear();
    config
        .properties
        .retain(|property| property.as_str() == name);
    let mut spec = model.module().spec().clone();
    let parts = plan(&mut spec, &config, &model.definition_overrides()).unwrap_or_default();
    let mut modules = (parts.invariants.iter())
        .chain(&parts.initial_predicates)
        .chain(&parts.action_properties)
        .map(|check| spec.def(check.def))
        .map(|def| def.is_instantiated.then_some(def.module));
    let first = modules.next().flatten();
    let instance = first
        .filter(|_| modules.all(|module| module == first))
        .filter(|_| parts.properties.is_empty())
        .and_then(|module| spec.modules.get(module.index()))
        .map(|module| module.name.as_str().to_owned());
    (parts, instance)
}
