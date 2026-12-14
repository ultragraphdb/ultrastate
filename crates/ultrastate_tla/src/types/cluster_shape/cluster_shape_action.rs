// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{
    Bound, Builtin, DefBody, DefId, ExceptKey, Expr, ExprKind, Pattern, Scope, VarId,
};

use super::cluster_shape_next::NextShape;
use super::{body, refuse_at, refuse_def};
use crate::utils::patterns::{
    binary, conjuncts, disjuncts, dot, global_call, has_prime, is_local, unary, variable,
};
use crate::{SubsetError, TlaModule};

/// The guard the action must have.
const GUARD: &str =
    "a change guard other than r.node # nodes[p] \\/ ~ (Range(r.out) \\subseteq net)";

/// What the action names: its `LET` definition `r`, the nodes' variable, and each history
/// variable with its new value.
pub(super) struct Action<'m> {
    pub result: DefId,
    pub nodes: VarId,
    pub history: Vec<(VarId, &'m Expr)>,
}

/// A primed assignment `x' = value` of the action: the variable, its value and the conjunct.
type Assignment<'m> = (VarId, &'m Expr, &'m Expr);

impl<'m> Action<'m> {
    /// The action `Next` applies, as `shape` names it, read from `module`.
    pub(super) fn read(module: &'m TlaModule, shape: &NextShape) -> Result<Self, SubsetError> {
        let action = shape.action;
        let info = module.spec().def(action);
        let (guard, mut assigned) = split(module, action, body(module, action)?)?;
        let (result, nodes, range) = read_guard(module, action, guard, shape.net)?;
        let spec = module.spec();
        for (index, declaration) in spec.variables.iter().enumerate() {
            if !assigned.iter().any(|(var, _, _)| var.index() == index) {
                let what = format!(
                    "the variable {}, which the action {} leaves unassigned",
                    declaration.name, info.name
                );
                return Err(refuse_def(module, action, &what));
            }
        }
        assigned.sort_by_key(|(var, _, _)| var.index());
        let mut history = Vec::new();
        for (var, value, _) in assigned {
            let at = |what: &str| refuse_at(module, action, value, what);
            if var == nodes {
                if !is_nodes_update(value, nodes, result) {
                    return Err(at(
                        "an update of the nodes other than [nodes EXCEPT ![p] = r.node]",
                    ));
                }
            } else if var == shape.net {
                if !is_net_update(value, shape.net, (result, range)) {
                    return Err(at(
                        "an update of the network other than net \\cup Range(r.out): a delivery \
                         reads a message without removing it",
                    ));
                }
            } else if has_prime(value) {
                return Err(at("a history update that primes a variable"));
            } else {
                history.push((var, value));
            }
        }
        Ok(Self {
            result,
            nodes,
            history,
        })
    }
}

/// The guard and the primed assignments among the conjuncts of `top`, the body of `action`.
fn split<'m>(
    module: &TlaModule,
    action: DefId,
    top: &'m Expr,
) -> Result<(&'m Expr, Vec<Assignment<'m>>), SubsetError> {
    let mut guard = None;
    let mut assigned: Vec<Assignment<'m>> = Vec::new();
    for conjunct in conjuncts(top) {
        let primed = binary(conjunct, Builtin::Eq).and_then(|(left, value)| {
            let var = variable(unary(left, Builtin::Prime)?)?;
            Some((var, value))
        });
        if let Some((var, value)) = primed {
            if assigned.iter().any(|(known, _, _)| *known == var) {
                let name = module.spec().variables[var.index()].name.as_str();
                let what = format!("the variable {name}, which the action assigns twice");
                return Err(refuse_at(module, action, conjunct, &what));
            }
            assigned.push((var, value, conjunct));
        } else if guard.is_none() {
            guard = Some(conjunct);
        } else {
            let what = "a conjunct of the action other than its change guard and one primed \
                        assignment x' = ... per variable";
            return Err(refuse_at(module, action, conjunct, what));
        }
    }
    let guard = guard.ok_or_else(|| {
        refuse_def(
            module,
            action,
            "an action without the change guard r.node # nodes[p] \\/ ...",
        )
    })?;
    Ok((guard, assigned))
}

/// The `LET` definition `r`, the nodes' variable and `Range` that `guard` reads, when it is
/// `r.node # nodes[p] \/ ~ (Range(r.out) \subseteq net)` with `r == Step(nodes[p], e)`.
fn read_guard(
    module: &TlaModule,
    action: DefId,
    guard: &Expr,
    net: VarId,
) -> Result<(DefId, VarId, DefId), SubsetError> {
    let wrong = || refuse_at(module, action, guard, GUARD);
    let [changed, sent] = disjuncts(guard)[..] else {
        return Err(wrong());
    };
    let (new_node, old_node) = binary(changed, Builtin::Neq).ok_or_else(wrong)?;
    let result = dot(new_node, "node").and_then(let_call).ok_or_else(wrong)?;
    let nodes = node_of_p(old_node, 0).ok_or_else(wrong)?;
    let (range, network) = unary(sent, Builtin::Not)
        .and_then(|inner| binary(inner, Builtin::SubsetEq))
        .ok_or_else(wrong)?;
    let range = range_of_out(range, result).ok_or_else(wrong)?;
    if variable(network) != Some(net) {
        return Err(wrong());
    }
    if !is_range(module, range) {
        let what = "a Range other than Range(sq) == {sq[i] : i \\in DOMAIN sq}";
        return Err(refuse_def(module, range, what));
    }
    if !is_step_result(module, result, nodes) {
        let what = "a LET definition r other than Step(nodes[p], e)";
        return Err(refuse_def(module, result, what));
    }
    Ok((result, nodes, range))
}

/// The `LET` definition `expr` applies without arguments in the current frame.
fn let_call(expr: &Expr) -> Option<DefId> {
    if let ExprKind::Call {
        def,
        scope: Scope::Up(0),
        args,
    } = &expr.kind
        && args.is_empty()
    {
        Some(*def)
    } else {
        None
    }
}

/// The variable `expr` applies to `p`, the first parameter of the action `hops` frames up, when
/// it is `nodes[p]`.
fn node_of_p(expr: &Expr, hops: usize) -> Option<VarId> {
    let ExprKind::FuncApp { func, args } = &expr.kind else {
        return None;
    };
    match args.as_slice() {
        [p] if is_local(p, hops, 0) => variable(func),
        _ => None,
    }
}

/// Whether the `LET` definition `result` is `Step(nodes[p], e)`, with `p` and `e` the action's
/// parameters.
fn is_step_result(module: &TlaModule, result: DefId, nodes: VarId) -> bool {
    let info = module.spec().def(result);
    let DefBody::Expr(value) = &info.body else {
        return false;
    };
    let Some((step, [node, event])) = global_call(value) else {
        return false;
    };
    info.depth == 1
        && info.params.is_empty()
        && module.definition_name(step) == "Step"
        && node_of_p(node, 1) == Some(nodes)
        && is_local(event, 1, 1)
}

/// The operator `expr` applies to `r.out`, `r` being the `LET` definition `result`.
fn range_of_out(expr: &Expr, result: DefId) -> Option<DefId> {
    let (range, [out]) = global_call(expr)? else {
        return None;
    };
    (dot(out, "out").and_then(let_call) == Some(result)).then_some(range)
}

/// Whether the definition `def` is `Range(sq) == {sq[i] : i \in DOMAIN sq}`.
fn is_range(module: &TlaModule, def: DefId) -> bool {
    let info = module.spec().def(def);
    let DefBody::Expr(value) = &info.body else {
        return false;
    };
    let ExprKind::SetMap { body, bounds } = &value.kind else {
        return false;
    };
    let [
        Bound {
            pattern: Pattern::Names(slots),
            set,
        },
    ] = bounds.as_slice()
    else {
        return false;
    };
    let [i] = slots.as_slice() else {
        return false;
    };
    let ExprKind::FuncApp { func, args } = &body.kind else {
        return false;
    };
    let domain_of_sq = unary(set, Builtin::Domain).is_some_and(|sq| is_local(sq, 0, 0));
    info.params == [0]
        && domain_of_sq
        && is_local(func, 0, 0)
        && matches!(args.as_slice(), [arg] if is_local(arg, 0, *i))
}

/// Whether `value` is `[nodes EXCEPT ![p] = r.node]`.
fn is_nodes_update(value: &Expr, nodes: VarId, result: DefId) -> bool {
    let ExprKind::Except { base, updates } = &value.kind else {
        return false;
    };
    let [update] = updates.as_slice() else {
        return false;
    };
    let key_is_p = matches!(update.path.as_slice(), [ExceptKey::Apply(keys)]
        if matches!(keys.as_slice(), [p] if is_local(p, 0, 0)));
    variable(base) == Some(nodes)
        && key_is_p
        && dot(&update.value, "node").and_then(let_call) == Some(result)
}

/// Whether `value` is `net \cup Range(r.out)`, in either order, `r` being the `LET` definition
/// `result` and `Range` the definition `range`.
fn is_net_update(value: &Expr, net: VarId, (result, range): (DefId, DefId)) -> bool {
    binary(value, Builtin::Cup).is_some_and(|(a, b)| {
        let joins = |old: &Expr, sent: &Expr| {
            variable(old) == Some(net) && range_of_out(sent, result) == Some(range)
        };
        joins(a, b) || joins(b, a)
    })
}
