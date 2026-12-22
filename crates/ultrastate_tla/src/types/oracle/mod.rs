// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod oracle_compare;
mod oracle_next;
mod oracle_step;
mod oracle_values;

use tla_tools_eval::Value;
use tla_tools_resolve::DefId;

use crate::types::applied_operator::AppliedOperator;
use crate::{OracleError, TlaModel};

pub(crate) use oracle_step::expect_in;

/// `tla-rs`'s evaluation of a cluster specification, which the generated core is held to:
/// `Step` and `InitNode` applied to values, the initial states under `Init`, and the successors
/// of a state under `Next`. The model is one whose root module defines all four, with `Node`
/// and `Event`, as a cluster specification extending its node specification does.
///
/// An operator is applied by evaluating its body with its parameters bound to the arguments,
/// in the one model the process holds, so `Step` and `Next` need no wrapper module.
///
/// The oracle is `Send` and `Sync`: `tla-rs`'s parallel search shares one evaluator among its
/// threads, as the oracle does, and each evaluation has frames of its own. The oracle keeps no
/// cache. `tla-rs` keeps the values of constant definitions, the last 64 values of definitions
/// read in a state, and a `LET`'s values for the frame it is evaluated in.
///
/// Values compared with the oracle's must be built after the model loads: `tla-rs` sorts sets
/// and records by an order of strings the load sets.
pub struct Oracle {
    model: TlaModel,
    pub(crate) step: AppliedOperator,
    init_node: AppliedOperator,
    init: DefId,
    next: DefId,
    pub(crate) node: Value,
    pub(crate) event: Value,
    variables: Vec<String>,
    /// Whether `InitNode` takes no parameter.
    is_machine: bool,
}

impl Oracle {
    /// The oracle of `model`.
    ///
    /// # Errors
    /// - [`OracleError::Missing`] when the root module does not define `Step`, `InitNode`,
    ///   `Init`, `Next`, `Node` or `Event`;
    /// - [`OracleError::NotApplicable`] when `Step` or `InitNode` cannot be applied to values;
    /// - [`OracleError::Arity`] when `Step` does not take two parameters, `InitNode` one, or
    ///   `Init`, `Next`, `Node` or `Event` takes any; the `InitNode` of a machine's model
    ///   ([`TlaModel::load_machine`]) takes none;
    /// - [`OracleError::Evaluation`] when `Node` or `Event` does not evaluate.
    pub fn new(model: &TlaModel) -> Result<Self, OracleError> {
        Self::with_nodes(model, model.module().is_machine())
    }

    /// The oracle of `model`, a single machine whose root module states its behaviour as
    /// [`crate::MachineShape`] reads it: `InitNode` takes no parameter.
    ///
    /// # Errors
    /// The errors of [`Oracle::new`].
    pub fn of_machine(model: &TlaModel) -> Result<Self, OracleError> {
        Self::with_nodes(model, true)
    }

    fn with_nodes(model: &TlaModel, is_machine: bool) -> Result<Self, OracleError> {
        let step = AppliedOperator::new(model, "Step")?.with_arity(2)?;
        let init_node =
            AppliedOperator::new(model, "InitNode")?.with_arity(usize::from(!is_machine))?;
        let variables = model
            .module()
            .spec()
            .variables
            .iter()
            .map(|variable| variable.name.as_str().to_owned())
            .collect();
        Ok(Self {
            step,
            init_node,
            init: expect_arity(model, "Init", 0)?,
            next: expect_arity(model, "Next", 0)?,
            node: constant_set(model, "Node")?,
            event: constant_set(model, "Event")?,
            variables,
            is_machine,
            model: model.clone(),
        })
    }

    /// The model.
    #[must_use]
    pub fn model(&self) -> &TlaModel {
        &self.model
    }

    /// The names of the model's variables, in the order a state holds their values.
    #[must_use]
    pub fn variables(&self) -> &[String] {
        &self.variables
    }
}

/// The definition `name` of `model`, which takes `arity` parameters.
fn expect_arity(model: &TlaModel, name: &str, arity: usize) -> Result<DefId, OracleError> {
    let def = model
        .module()
        .definition(name)
        .ok_or_else(|| OracleError::Missing(name.to_owned()))?;
    let found = model.module().spec().def(def).params.len();
    if found != arity {
        return Err(OracleError::Arity {
            definition: name.to_owned(),
            expected: arity,
            found,
        });
    }
    Ok(def)
}

/// The value of the definition without parameters `name` of `model`.
fn constant_set(model: &TlaModel, name: &str) -> Result<Value, OracleError> {
    let def = expect_arity(model, name, 0)?;
    model
        .eval_definition(def)
        .map_err(|message| OracleError::Evaluation {
            definition: name.to_owned(),
            arguments: Vec::new(),
            message,
        })
}
