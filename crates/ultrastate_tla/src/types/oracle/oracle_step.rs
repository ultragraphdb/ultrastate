// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use super::Oracle;
use crate::OracleError;
use crate::types::applied_operator::AppliedOperator;

impl Oracle {
    /// `Step(node, event)`: the node's next state and the messages it sends, as
    /// `[node |-> ..., out |-> ...]`.
    ///
    /// # Errors
    /// - [`OracleError::Outside`] when `node` is not in `Node` or `event` not in `Event`;
    /// - [`OracleError::Evaluation`] when membership or `Step` does not evaluate.
    pub fn step(&self, node: &Value, event: &Value) -> Result<Value, OracleError> {
        expect_in(&self.node, "Node", node)?;
        expect_in(&self.event, "Event", event)?;
        self.step.apply(&[node.clone(), event.clone()])
    }

    /// `InitNode(id)`: the initial state of node `id`; of a machine's model `InitNode`, whatever
    /// `id` is.
    ///
    /// # Errors
    /// [`OracleError::Evaluation`] when `InitNode` does not evaluate on `id`.
    pub fn init_node(&self, id: &Value) -> Result<Value, OracleError> {
        if self.model.module().is_machine() {
            return self.init_node.apply(&[]);
        }
        self.init_node.apply(std::slice::from_ref(id))
    }

    /// Each element of the set the definition without parameters `ids` names, in `tla-rs`'s
    /// order, with its `InitNode`.
    ///
    /// # Errors
    /// - the errors of [`Oracle::elements`] on `ids`;
    /// - [`OracleError::Evaluation`] when `InitNode` does not evaluate on an element.
    pub fn init_nodes(&self, ids: &str) -> Result<Vec<(Value, Value)>, OracleError> {
        self.elements(ids)?
            .into_iter()
            .map(|id| {
                let node = self.init_node(&id)?;
                Ok((id, node))
            })
            .collect()
    }

    /// The value of the module-level operator `operator` on `args`; a definition without
    /// parameters takes none.
    ///
    /// # Errors
    /// - [`OracleError::Missing`] when the model does not define `operator`;
    /// - [`OracleError::NotApplicable`] when it is a definition of a standard module, one the
    ///   configuration replaces, a function definition, or takes an operator parameter;
    /// - [`OracleError::Arity`] when it takes another number of parameters;
    /// - [`OracleError::Evaluation`] when it does not evaluate on `args`.
    pub fn apply(&self, operator: &str, args: &[Value]) -> Result<Value, OracleError> {
        AppliedOperator::new(&self.model, operator)?.apply(args)
    }

    /// The elements of the set the definition without parameters `set` names, in `tla-rs`'s
    /// order.
    ///
    /// # Errors
    /// - the errors of [`Oracle::apply`] on `set`;
    /// - [`OracleError::Value`] when its value is not a set `tla-rs` can enumerate.
    pub fn elements(&self, set: &str) -> Result<Vec<Value>, OracleError> {
        let elements = self
            .apply(set, &[])?
            .elements()
            .map_err(|error| OracleError::Value(error.0))?;
        Ok(elements.to_vec())
    }
}

/// `Ok` when `value` is in `set`, the value of the definition `name`.
pub(crate) fn expect_in(set: &Value, name: &str, value: &Value) -> Result<(), OracleError> {
    match set.contains(value) {
        Ok(true) => Ok(()),
        Ok(false) => Err(OracleError::Outside {
            set: name.to_owned(),
            value: value.to_string(),
        }),
        Err(error) => Err(OracleError::Evaluation {
            definition: format!("membership in {name}"),
            arguments: vec![value.to_string()],
            message: error.0,
        }),
    }
}
