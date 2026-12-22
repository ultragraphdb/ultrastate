// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, VarId};

use crate::utils::patterns::{binary, dot, exists_one, global_call, is_local, unary, variable};
use crate::{Refusal, SubsetError, TlaModule};

/// The shape `Init` must have.
const INIT: &str = "Init, other than node = InitNode, for the one variable node";
/// The shape `Next` must have.
const NEXT: &str = "Next, other than \\E e \\in Event : node' = Step(node, e).node";

/// The specification of a single state machine with its behaviour, read from its resolved tree.
/// With the one variable and `Event` named as the specification names them:
///
/// ```text
/// Init == node = InitNode
/// Next == \E e \in Event : node' = Step(node, e).node
/// ```
///
/// [`crate::TlaModel::load_machine`] gives a machine without a behaviour these definitions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MachineShape<'m> {
    init: DefId,
    next: DefId,
    events: DefId,
    node: VarId,
    initial: &'m Expr,
}

impl<'m> MachineShape<'m> {
    /// Whether `module` specifies one machine: its `InitNode` takes no parameter, where that of a
    /// cluster takes the node's identity.
    #[must_use]
    pub fn is_in(module: &TlaModule) -> bool {
        let init_node = module.definition("InitNode");
        init_node.is_some_and(|def| module.spec().def(def).params.is_empty())
    }

    /// The shape of the machine that `module` specifies.
    ///
    /// # Errors
    /// A [`SubsetError`] when `Init`, `Next`, `InitNode` or `Step` is missing, when `Init` or
    /// `Next` differs from the shape, and when the module declares another number of variables
    /// than one.
    pub fn read(module: &'m TlaModule) -> Result<Self, SubsetError> {
        let (init, next) = (definition(module, "Init")?, definition(module, "Next")?);
        let init_node = definition(module, "InitNode")?;
        let step = definition(module, "Step")?;
        let refuse = |def: DefId, what: &str| {
            let refusal = Refusal::MachineShape(what.to_owned());
            SubsetError::new(refusal, Some(module.definition_location(def)))
        };
        if module.spec().variables.len() != 1 {
            return Err(refuse(init, "another number of variables than one"));
        }
        let (node, initial) = body(module, init)
            .and_then(|body| binary(body, Builtin::Eq))
            .and_then(|(left, value)| Some((variable(left)?, value)))
            .filter(|(_, value)| matches!(global_call(value), Some((def, [])) if def == init_node))
            .ok_or_else(|| refuse(init, INIT))?;
        let events = body(module, next)
            .and_then(|body| events(body, node, step))
            .ok_or_else(|| refuse(next, NEXT))?;
        Ok(Self {
            init,
            next,
            events,
            node,
            initial,
        })
    }

    /// `Init`.
    #[must_use]
    pub fn init(&self) -> DefId {
        self.init
    }

    /// `Next`.
    #[must_use]
    pub fn next(&self) -> DefId {
        self.next
    }

    /// The set of events that `Next` takes one of.
    #[must_use]
    pub fn events(&self) -> DefId {
        self.events
    }

    /// The variable that holds the machine's state.
    #[must_use]
    pub fn node(&self) -> VarId {
        self.node
    }

    /// The value `Init` gives the variable: `InitNode`, written in the body of `Init`.
    #[must_use]
    pub fn initial(&self) -> &'m Expr {
        self.initial
    }
}

/// The set `Event` of `next`, if it is `\E e \in Event : node' = Step(node, e).node`.
fn events(next: &Expr, node: VarId, step: DefId) -> Option<DefId> {
    let (e, events, action) = exists_one(next)?;
    let (primed, value) = binary(action, Builtin::Eq)?;
    let (def, [state, event]) = global_call(dot(value, "node")?)? else {
        return None;
    };
    let is_step = def == step
        && variable(unary(primed, Builtin::Prime)?) == Some(node)
        && variable(state) == Some(node)
        && is_local(event, 0, e);
    match global_call(events)? {
        (events, []) if is_step => Some(events),
        _ => None,
    }
}

fn definition(module: &TlaModule, name: &str) -> Result<DefId, SubsetError> {
    let missing = || SubsetError::new(Refusal::MissingDefinition(name.to_owned()), None);
    module.definition(name).ok_or_else(missing)
}

/// The body of the definition `def`, if it takes no parameters.
fn body(module: &TlaModule, def: DefId) -> Option<&Expr> {
    let info = module.spec().def(def);
    match &info.body {
        DefBody::Expr(body) if info.params.is_empty() => Some(body),
        DefBody::Expr(_) | DefBody::Function { .. } => None,
    }
}
