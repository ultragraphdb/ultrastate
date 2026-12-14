// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What `TlaModel::eval_in` refuses to read: a slot of its definition's frame that the
//! expression does not bind itself.

use tla_tools_resolve::{DefBody, Expr, ExprKind};
use ultrastate_tla::TlaModel;

use crate::utils_tests::synod_model;
use crate::utils_tests::synod_values::{same, synod_oracle};

/// The body of the definition `name` of the Synod model.
fn body<'m>(model: &'m TlaModel, name: &str) -> &'m Expr {
    let def = model.module().definition(name).unwrap();
    let DefBody::Expr(body) = &model.module().spec().def(def).body else {
        panic!("{name}")
    };
    body
}

fn eval_in(name: &str, expr: &Expr) -> Result<String, String> {
    let model = synod_model();
    let def = model.module().definition(name).unwrap();
    model.eval_in(def, expr).map(|value| value.to_string())
}

#[test]
fn a_parameter_is_unbound() {
    // tla-rs reads an unbound slot as FALSE: this would be [me |-> FALSE, ...].
    let init_node = body(synod_model(), "InitNode");
    assert_eq!(
        eval_in("InitNode", init_node).unwrap_err(),
        "the expression reads `p`, a parameter of InitNode, which has no value outside a call"
    );
}

#[test]
fn a_parameter_read_by_a_bound_set_is_unbound() {
    // Range(sq) == {sq[i] : i \in DOMAIN sq}
    assert_eq!(
        eval_in("Range", body(synod_model(), "Range")).unwrap_err(),
        "the expression reads `sq`, a parameter of Range, which has no value outside a call"
    );
}

#[test]
fn a_variable_bound_around_the_expression_is_unbound() {
    // Consistent == \A p, q \in Priest : (nodes[p].outcome # NoDecree /\ ...) => ...
    let ExprKind::Quant { body: implies, .. } = &body(synod_model(), "Consistent").kind else {
        panic!("a quantifier")
    };
    assert_eq!(
        eval_in("Consistent", implies).unwrap_err(),
        "the expression reads `p`, a variable bound around it in Consistent, which has no value \
         outside its binder"
    );
}

#[test]
fn a_variable_the_expression_binds_is_bound() {
    // Init == /\ nodes = [p \in Priest |-> InitNode(p)] /\ ...
    let ExprKind::And(conjuncts) = &body(synod_model(), "Init").kind else {
        panic!("a conjunction")
    };
    let ExprKind::Builtin { args, .. } = &conjuncts[0].kind else {
        panic!("an equation")
    };
    let nodes = synod_model()
        .eval_in(synod_model().module().definition("Init").unwrap(), &args[1])
        .unwrap();
    let init = synod_oracle().init_states().unwrap();
    assert!(same(&nodes, &init[0][0]), "{nodes}");
}

#[test]
fn the_base_of_an_except_is_read_before_its_updates() {
    // Blank(s) == [s EXCEPT !.status = "idle", !.prevVotes = [x \in Priest |-> NoVote], ...]
    let blank = body(synod_model(), "Blank");
    assert_eq!(
        eval_in("Blank", blank).unwrap_err(),
        "the expression reads `s`, a parameter of Blank, which has no value outside a call"
    );
    let ExprKind::Except { updates, .. } = &blank.kind else {
        panic!("an EXCEPT")
    };
    let votes = eval_in("Blank", &updates[1].value).unwrap();
    assert!(votes.starts_with("(0 :> [got |-> FALSE"), "{votes}");
}

#[test]
fn a_let_definition_applied_at_the_top_level_is_refused() {
    // MaxVoteDec(s) == LET mb == MaxVoteBal(s) ... IN IF mb = NoBallot ...
    assert_eq!(
        eval_in("MaxVoteDec", body(synod_model(), "MaxVoteDec")).unwrap_err(),
        "the expression applies a LET definition, LAMBDA or instance operator of MaxVoteDec, \
         which reads its frame"
    );
}
