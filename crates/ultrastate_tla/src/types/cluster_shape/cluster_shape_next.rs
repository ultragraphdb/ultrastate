// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefId, Expr, ExprKind, VarId};

use super::{body, refuse_at};
use crate::utils::patterns::{
    binary, conjuncts, disjuncts, exists_one, global_call, is_local, local_slot, variable,
};
use crate::{SubsetError, TlaModule};

/// The shape `Next` must have.
const NEXT: &str = "Next, other than \\E p \\in Nodes : \\/ \\E e \\in LocalEvent : A(p, e) \
                    \\/ \\E m \\in net : m.to = p /\\ A(p, m)";

/// What `Next` names: the sets of node identities and local events, the action, the network
/// and the field of a message that names its addressee.
pub(super) struct NextShape {
    pub node_ids: DefId,
    pub local_events: DefId,
    pub action: DefId,
    pub net: VarId,
    pub address: String,
}

impl NextShape {
    /// The shape of `Next`, the definition `next` of `module`.
    pub(super) fn read(module: &TlaModule, next: DefId) -> Result<Self, SubsetError> {
        let wrong = |expr: &Expr| refuse_at(module, next, expr, NEXT);
        let top = body(module, next)?;
        let (p, ids, inner) = exists_one(top).ok_or_else(|| wrong(top))?;
        let node_ids = named_set(module, next, ids, "the node identities")?;
        let [local, delivery] = disjuncts(inner)[..] else {
            return Err(wrong(inner));
        };
        let (e, events, take) = exists_one(local).ok_or_else(|| wrong(local))?;
        let local_events = named_set(module, next, events, "the local events")?;
        let action = action_call(take, p, e).ok_or_else(|| wrong(take))?;
        let (m, network, delivered) = exists_one(delivery).ok_or_else(|| wrong(delivery))?;
        let net = variable(network).ok_or_else(|| {
            refuse_at(
                module,
                next,
                network,
                "a delivery from other than a variable",
            )
        })?;
        let [filter, take_message] = conjuncts(delivered)[..] else {
            return Err(wrong(delivered));
        };
        let address = address(filter, p, m).ok_or_else(|| {
            refuse_at(
                module,
                next,
                filter,
                "a delivery filter other than m.to = p, the message's addressee field equal to p",
            )
        })?;
        if action_call(take_message, p, m) != Some(action) {
            return Err(refuse_at(
                module,
                next,
                take_message,
                "a delivery other than the local events' action applied to p and the message",
            ));
        }
        Ok(Self {
            node_ids,
            local_events,
            action,
            net,
            address,
        })
    }
}

/// The definition without parameters that `set`, written in `Next`, applies: the set of `what`.
fn named_set(
    module: &TlaModule,
    next: DefId,
    set: &Expr,
    what: &str,
) -> Result<DefId, SubsetError> {
    match global_call(set) {
        Some((def, [])) => Ok(def),
        Some(_) | None => Err(refuse_at(
            module,
            next,
            set,
            &format!("a set of {what} that no definition without parameters names"),
        )),
    }
}

/// The action `expr` applies to the locals `p` and `x` of `Next`'s frame, in that order.
fn action_call(expr: &Expr, p: usize, x: usize) -> Option<DefId> {
    match global_call(expr)? {
        (def, [first, second]) if is_local(first, 0, p) && is_local(second, 0, x) => Some(def),
        _ => None,
    }
}

/// The field `f` of `filter` when it is `m.f = p`, with `m` and `p` the locals `m` and `p`.
fn address(filter: &Expr, p: usize, m: usize) -> Option<String> {
    let (left, right) = binary(filter, Builtin::Eq)?;
    let ExprKind::Dot { record, field } = &left.kind else {
        return None;
    };
    (local_slot(record) == Some(m) && is_local(right, 0, p)).then(|| field.as_str().to_owned())
}
