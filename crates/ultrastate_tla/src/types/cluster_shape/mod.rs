// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod cluster_shape_action;
mod cluster_shape_init;
mod cluster_shape_next;

use tla_tools_resolve::{DefBody, DefId, Expr, VarId};

use crate::{Refusal, SubsetError, TlaModule};
use cluster_shape_action::Action;
use cluster_shape_next::NextShape;

/// A cluster specification of the shape `TLA-core` requires, read from its resolved tree. With
/// `A`, `Nodes`, `LocalEvent`, `to` and the variables named as the specification names them:
///
/// ```text
/// Init == /\ nodes = ... /\ net = ... /\ h = ...      each variable assigned once
/// A(p, e) == LET r == Step(nodes[p], e)
///            IN  /\ r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)
///                /\ nodes' = [nodes EXCEPT ![p] = r.node]
///                /\ net' = net \cup Range(r.out)
///                /\ h' = ...                          each history variable assigned once
/// Next == \E p \in Nodes : \/ \E e \in LocalEvent : A(p, e)
///                          \/ \E m \in net : m.to = p /\ A(p, m)
/// ```
///
/// `Range(sq) == {sq[i] : i \in DOMAIN sq}`. A delivery reads a message of `net` without
/// removing it; the guard leaves out a step that changes no node and sends no message `net`
/// lacks. The conjuncts of `Init` and of `A` may come in any order. A history variable's new
/// value is primed nowhere.
#[derive(Clone, Debug, PartialEq)]
pub struct ClusterShape<'m> {
    module: String,
    init: DefId,
    next: DefId,
    action: DefId,
    result: DefId,
    node_ids: DefId,
    local_events: DefId,
    nodes: VarId,
    net: VarId,
    address: String,
    initial: Vec<(VarId, &'m Expr)>,
    history: Vec<(VarId, &'m Expr)>,
}

impl<'m> ClusterShape<'m> {
    /// The shape of the cluster specification `module`.
    ///
    /// # Errors
    /// A [`SubsetError`] naming the construct and where it stands when `Init`, `Next` or the
    /// action differs from the shape: an action of another form, a guard or an update of `nodes`
    /// or `net` other than the shape's (a delivery that removes from `net` among them), a
    /// variable left unassigned or assigned twice, a history update that primes a variable, or
    /// an `Init` that admits more than one state.
    pub fn read(module: &'m TlaModule) -> Result<Self, SubsetError> {
        let next = definition(module, "Next")?;
        let shape = NextShape::read(module, next)?;
        let action = Action::read(module, &shape)?;
        let init = definition(module, "Init")?;
        let initial = cluster_shape_init::assignments(module, init)?;
        let net = shape.net;
        Ok(Self {
            module: module.definition_location(next).module().to_owned(),
            init,
            next,
            action: shape.action,
            result: action.result,
            node_ids: shape.node_ids,
            local_events: shape.local_events,
            nodes: action.nodes,
            net,
            address: shape.address,
            initial,
            history: action.history,
        })
    }

    /// The module that defines `Next`.
    #[must_use]
    pub fn module(&self) -> &str {
        &self.module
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

    /// The action `A(p, e)` that `Next` applies.
    #[must_use]
    pub fn action(&self) -> DefId {
        self.action
    }

    /// The `LET` definition `r == Step(nodes[p], e)` of the action.
    #[must_use]
    pub fn result(&self) -> DefId {
        self.result
    }

    /// The set of node identities `p` ranges over.
    #[must_use]
    pub fn node_ids(&self) -> DefId {
        self.node_ids
    }

    /// The set of local events `e` ranges over.
    #[must_use]
    pub fn local_events(&self) -> DefId {
        self.local_events
    }

    /// The variable of the nodes.
    #[must_use]
    pub fn nodes(&self) -> VarId {
        self.nodes
    }

    /// The variable of the network.
    #[must_use]
    pub fn net(&self) -> VarId {
        self.net
    }

    /// The field of a message that names its addressee.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// Each variable with the value `Init` gives it, in declaration order.
    #[must_use]
    pub fn initial(&self) -> &[(VarId, &'m Expr)] {
        &self.initial
    }

    /// Each history variable, every variable but the nodes and the network, with its new value
    /// under the action, in declaration order. The value is written in the body of the action.
    #[must_use]
    pub fn history(&self) -> &[(VarId, &'m Expr)] {
        &self.history
    }
}

/// The definition `name` of `module`, which takes no parameters.
fn definition(module: &TlaModule, name: &str) -> Result<DefId, SubsetError> {
    let def = module
        .definition(name)
        .ok_or_else(|| SubsetError::new(Refusal::MissingDefinition(name.to_owned()), None))?;
    if !module.spec().def(def).params.is_empty() {
        return Err(refuse_def(
            module,
            def,
            &format!("{name}, which takes parameters"),
        ));
    }
    Ok(def)
}

/// The body of the definition `def`.
fn body(module: &TlaModule, def: DefId) -> Result<&Expr, SubsetError> {
    match &module.spec().def(def).body {
        DefBody::Expr(body) => Ok(body),
        DefBody::Function { .. } => {
            let what = format!("{}, a function definition", module.definition_name(def));
            Err(refuse_def(module, def, &what))
        }
    }
}

/// The refusal of `what` at `expr`, written in the body of `ctx`.
fn refuse_at(module: &TlaModule, ctx: DefId, expr: &Expr, what: &str) -> SubsetError {
    let location = module.expr_location(ctx, expr);
    SubsetError::new(Refusal::ClusterShape(what.to_owned()), Some(location))
}

/// The refusal of `what` at the definition `def`.
fn refuse_def(module: &TlaModule, def: DefId, what: &str) -> SubsetError {
    let location = module.definition_location(def);
    SubsetError::new(Refusal::ClusterShape(what.to_owned()), Some(location))
}
