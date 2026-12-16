// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod model_check_observed;

use tla_tools_checker::plan::{Plan, plan};
use tla_tools_checker::{Options, Outcome, Status, Successors, check};
use tla_tools_eval::Evaluator;
use tla_tools_resolve::{DefBody, DefId, ExprKind, Spec};
use tla_tools_value::Symbol;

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
    init: Vec<String>,
    next: Option<String>,
    oracle_relations: bool,
    steps_computed: Option<usize>,
}

impl ModelCheck {
    /// Checks `model` on `workers` threads; at least one. `tla-rs` searches with one when the
    /// model has temporal parts to check.
    #[must_use]
    pub fn run(model: &TlaModel, workers: usize) -> Self {
        Self::searched(model, workers, Evaluator::clone)
    }

    /// The check of `model` on `workers` threads whose search takes its states from what
    /// `successors` makes of `tla-rs`'s evaluator.
    fn searched<S>(
        model: &TlaModel,
        workers: usize,
        successors: impl FnOnce(&Evaluator) -> S,
    ) -> Self
    where
        S: Successors + Sync,
    {
        let config = model.config();
        let options = Options {
            workers: workers.max(1),
            variable_order: model.variable_order().map(<[String]>::to_vec),
            ..Options::default()
        };
        let outcome = check(model.module().spec().clone(), config, &options, successors);
        let mut checked = Self::of(&outcome);
        (checked.init, checked.next, checked.oracle_relations) = explored(model);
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
            init: Vec::new(),
            next: None,
            oracle_relations: false,
            steps_computed: None,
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

    /// The module `M` the property `name` states a refinement of: the property is `I!D` with
    /// `I == INSTANCE M`, and `D` has an initial predicate and an action `[][A]_v`, every part
    /// of them a definition of `M`, and no other temporal part.
    #[must_use]
    pub fn refined_module(&self, name: &str) -> Option<&str> {
        (self.refinements.iter())
            .find(|(property, _)| property == name)
            .map(|(_, module)| module.as_str())
    }

    /// The parts whose conjunction is the initial predicate the search starts from, each once:
    /// the configuration's `INIT` by name, or each conjunct of its `SPECIFICATION`'s initial
    /// part, by the name of the definition it is, or else by where it is written, as TLC
    /// describes a range.
    #[must_use]
    pub fn init(&self) -> &[String] {
        &self.init
    }

    /// The next-state relation the search explores: the configuration's `NEXT` by name, or
    /// `N` of the part `[][N]_v` of its `SPECIFICATION`, by the name of the definition it is,
    /// or else by where it is written, as TLC describes a range.
    #[must_use]
    pub fn next(&self) -> Option<&str> {
        self.next.as_deref()
    }

    /// Whether the search explores the root module's `Init` and `Next` themselves, as the
    /// [`Oracle`](crate::Oracle) evaluates them: the initial predicate is `Init` alone, the
    /// next-state relation is `Next`, and no `VIEW` or `SYMMETRY` merges states.
    #[must_use]
    pub fn explores_init_and_next(&self) -> bool {
        self.oracle_relations
    }

    /// Whether the search checks for deadlock: the configuration's `CHECK_DEADLOCK`.
    #[must_use]
    pub fn checks_deadlock(&self) -> bool {
        self.deadlock
    }
}

/// The definitions of the search's initial predicate and next-state relation, by name, and
/// whether they are the root module's `Init` alone and `Next`, with no `VIEW` or `SYMMETRY`.
fn explored(model: &TlaModel) -> (Vec<String>, Option<String>, bool) {
    let config = model.config();
    let mut spec = model.module().spec().clone();
    let Ok(parts) = plan(&mut spec, config, &model.definition_overrides()) else {
        return (Vec::new(), None, false);
    };
    let same =
        config.view.is_none() && config.symmetry.is_none() && init_and_next(model, &spec, &parts);
    let name = |def: DefId| spec.def(def).name.as_str().to_owned();
    let mut init: Vec<String> = Vec::new();
    for part in parts.init.iter().map(|def| name(*def)) {
        if !init.contains(&part) {
            init.push(part);
        }
    }
    (init, parts.next.map(name), same)
}

/// Whether `parts`, planned in `spec`, start from the root module's `Init` alone and step by
/// its `Next`. A `SPECIFICATION` splits `Init` into its conjuncts, so its initial parts are
/// compared with those of the specification `Init` alone.
fn init_and_next(model: &TlaModel, spec: &Spec, parts: &Plan) -> bool {
    let overrides = model.definition_overrides();
    let root = |name: &str| {
        let def = model.module().definition(name)?;
        Some(*overrides.get(&def).unwrap_or(&def))
    };
    let (Some(init), Some(next)) = (root("Init"), root("Next")) else {
        return false;
    };
    if parts.next != Some(next) {
        return false;
    }
    let config = model.config();
    if config.specification.is_none() {
        return parts.init == [init];
    }
    let mut alone = config.clone();
    alone.specification = Some(Symbol::intern("Init"));
    alone.invariants.clear();
    alone.properties.clear();
    let mut init_spec = model.module().spec().clone();
    let Ok(expected) = plan(&mut init_spec, &alone, &overrides) else {
        return false;
    };
    let body = |of: &Spec, def: DefId| match &of.def(def).body {
        DefBody::Expr(body) => Some(body.clone()),
        DefBody::Function { .. } => None,
    };
    expected.init.len() == parts.init.len()
        && (expected.init.iter().zip(&parts.init)).all(|(want, got)| {
            let want = body(&init_spec, *want);
            want.is_some() && want == body(spec, *got)
        })
}

/// The parts `tla-rs` splits the property `name` of `model`'s configuration into, planned on
/// their own, and the module `M` it states a refinement of: the property is `I!D`, and its
/// parts, an initial predicate and an action at least, are all definitions of `M`. No parts
/// when `tla-rs` refuses the property, as the check then reports.
fn parts_of(model: &TlaModel, name: &str) -> (Plan, Option<String>) {
    let mut config = model.config().clone();
    config.invariants.clear();
    config
        .properties
        .retain(|property| property.as_str() == name);
    let mut spec = model.module().spec().clone();
    let parts = plan(&mut spec, &config, &model.definition_overrides()).unwrap_or_default();
    let instance_body = model.module().definition(name).is_some_and(|property| {
        matches!(&spec.def(property).body, DefBody::Expr(body)
            if matches!(&body.kind, ExprKind::Call { def, args, .. }
                if args.is_empty() && spec.def(*def).is_instantiated))
    });
    let mut modules = (parts.invariants.iter())
        .chain(&parts.initial_predicates)
        .chain(&parts.action_properties)
        .map(|check| spec.def(check.def))
        .map(|def| def.is_instantiated.then_some(def.module));
    let first = modules.next().flatten();
    let instance = first
        .filter(|_| modules.all(|module| module == first))
        .filter(|_| instance_body && parts.properties.is_empty())
        .filter(|_| !parts.initial_predicates.is_empty() && !parts.action_properties.is_empty())
        .and_then(|module| spec.modules.get(module.index()))
        .map(|module| module.name.as_str().to_owned());
    (parts, instance)
}
