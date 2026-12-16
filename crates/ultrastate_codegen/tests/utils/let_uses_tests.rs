// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/let_uses.rs`, compiled into the library: the walk is internal.
//! The fixture is read as a module, which holds no model.

use std::path::PathBuf;
use std::sync::OnceLock;

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind};
use ultrastate_tla::TlaModule;

use crate::utils::let_uses::{evaluated_when, let_uses, visit_calls};

fn module() -> &'static TlaModule {
    static MODULE: OnceLock<TlaModule> = OnceLock::new();
    MODULE.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/LetShapes.tla");
        TlaModule::read(&path).unwrap()
    })
}

/// The body of the module-level definition `name`: the `IN` body of its `LET`.
fn body(name: &str) -> &'static Expr {
    let def = module().definition(name).unwrap();
    let DefBody::Expr(body) = &module().spec().def(def).body else {
        panic!("{name} is a function");
    };
    body
}

/// The `LET` definition `name`.
fn let_def(name: &str) -> DefId {
    let defs = &module().spec().defs;
    let index = defs
        .iter()
        .position(|d| d.depth > 0 && d.name.as_str() == name)
        .unwrap_or_else(|| panic!("no LET definition {name}"));
    DefId(u32::try_from(index).unwrap())
}

/// Per call of the `LET` definition `name` in the body of `owner`, whether it is evaluated
/// whenever the body is.
fn flags(owner: &str, name: &str) -> Vec<bool> {
    let target = let_def(name);
    let mut out = Vec::new();
    visit_calls(module().spec(), body(owner), &mut |call, sure| {
        if matches!(&call.kind, ExprKind::Call { def, .. } if *def == target) {
            out.push(sure);
        }
    });
    out
}

#[test]
fn every_part_computed_before_a_branch_is_evaluated() {
    assert_eq!(flags("Sure", "x1"), vec![true; 18]);
}

#[test]
fn no_part_behind_a_branch_or_a_closure_is_evaluated() {
    assert_eq!(flags("Unsure", "x2"), vec![false; 17]);
}

#[test]
fn a_call_of_a_let_definition_counts_the_uses_in_its_body() {
    assert_eq!(
        let_uses(module().spec(), body("Through"), let_def("x3"), &[]),
        (2, true)
    );
    assert_eq!(
        let_uses(module().spec(), body("Shapes"), let_def("u"), &[]),
        (4, true)
    );
    assert_eq!(
        let_uses(module().spec(), body("Shapes"), let_def("w"), &[]),
        (1, true)
    );
}

#[test]
fn a_recursive_body_is_entered_once() {
    assert_eq!(
        let_uses(module().spec(), body("Rec"), let_def("x4"), &[]),
        (1, false)
    );
}

#[test]
fn a_definition_the_body_does_not_call_has_no_use() {
    assert_eq!(
        let_uses(module().spec(), body("Chain"), let_def("x4"), &[]),
        (0, false)
    );
}

#[test]
fn a_call_of_a_bound_definition_prints_no_body() {
    let bound = [let_def("h")];
    assert_eq!(
        let_uses(module().spec(), body("Through"), let_def("x3"), &bound),
        (0, false)
    );
}

/// Whether the body of `owner` evaluates the `LET` definition `name` whenever it is true, and
/// whenever it is false.
fn when(owner: &str, name: &str) -> (bool, bool) {
    let given = |value| evaluated_when(module().spec(), body(owner), value, let_def(name), &[]);
    (given(true), given(false))
}

#[test]
fn the_value_of_a_condition_tells_what_it_evaluated() {
    assert_eq!(when("Both", "x5"), (true, false));
    assert_eq!(when("Either", "x6"), (false, true));
    assert_eq!(when("Negated", "x7"), (false, true));
    assert_eq!(when("Implied", "x8"), (false, true));
    assert_eq!(when("First", "x9"), (true, true));
}
