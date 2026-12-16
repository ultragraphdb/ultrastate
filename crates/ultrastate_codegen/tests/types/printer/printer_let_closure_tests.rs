// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The LET fixture's definitions with parameters: one the printed body calls twice or more is a
//! closure, unless one closure cannot serve every call; any other is inlined at its call.
//! `printer_let_tests` checks `Step` against `tla-rs`. The process holds its model.
#![cfg(test)]

use std::path::PathBuf;
use std::sync::OnceLock;

use ultrastate_codegen::{GeneratedCrate, Generator};
use ultrastate_tla::TlaModel;

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&fixture("Lets.cfg")).unwrap())
}

fn generated() -> &'static GeneratedCrate {
    static CRATE: OnceLock<GeneratedCrate> = OnceLock::new();
    CRATE.get_or_init(|| Generator::new(model(), false).generate().unwrap())
}

/// The code of the function `name`.
fn function(name: &str) -> String {
    let f = generated().functions().iter().find(|f| f.name() == name);
    f.unwrap_or_else(|| panic!("no function {name}"))
        .code()
        .to_owned()
}

/// The body of `LET a == s.n + e.l`, as printed.
const A: &str = "i32::from(s.n) + i32::from(e_l)";

#[test]
fn a_definition_with_a_parameter_called_twice_is_a_closure() {
    let code = function("step_param");
    assert!(
        code.contains("    let f = move |y: i32| -> i32 { y + i32::from(s.n) }; quiet("),
        "{code}"
    );
    assert!(
        code.contains("r.v = narrow(f(i32::from(e_l)) + f(1));"),
        "{code}"
    );
}

#[test]
fn a_closure_takes_its_arguments_joined_types_and_reads_a_bound_definition() {
    let code = function("step_fn");
    assert!(
        code.contains(&format!(
            "    let a = {A}; let g = move |x: i32, y: i32| -> i32 {{ (x * y) + a }}; quiet("
        )),
        "{code}"
    );
    assert!(
        code.contains("(g(i32::from(e_l), 2) + g(i32::from(s.n), 1)).rem_euclid(20)"),
        "{code}"
    );
    assert!(code.contains("bits(s.q).any(|z| g(z, 1) > 3)"), "{code}");
}

#[test]
fn a_closure_called_in_branches_alone_takes_no_argument_its_body_does_not_read() {
    let code = function("step_lazy");
    assert!(
        code.contains("    let h = move |k: i32| -> i32 { k + 1 }; quiet("),
        "{code}"
    );
    assert!(
        code.contains("if i32::from(e_l) > 1 { h(i32::from(e_l)) } else { h(i32::from(s.n)) }"),
        "{code}"
    );
    assert!(!code.contains("witness"), "{code}");
}

#[test]
fn a_closure_takes_sets_of_different_domains_and_returns_a_set_literal() {
    let sets = function("step_sets");
    assert!(sets.contains("let c = move |t: Set| -> i32 {"), "{sets}");
    assert!(
        sets.contains("c(s.q) + c((0..=2).filter(|&x| x > i32::from(e_l))"),
        "{sets}"
    );
    let lit = function("step_lit");
    assert!(
        lit.contains("let z = move |x: i32| -> Set { bit(x) };"),
        "{lit}"
    );
    assert!(lit.contains("z(i32::from(e_l)) | z(1)"), "{lit}");
}

#[test]
fn a_definition_whose_closure_would_not_serve_every_call_is_inlined() {
    // A result over both calls' arguments that overflows, and an argument that is a call of the
    // closure itself.
    for arm in ["step_over", "step_nest"] {
        let code = function(arm);
        assert!(!code.contains("move |"), "{code}");
    }
    assert!(function("step_over").contains("((0 * 40000) * ({ let x = i32::from(e_l) * 10000;"));
    assert!(
        function("step_nest")
            .contains("if ({ let x = { let x = i32::from(e_l); x + 1 }; x + 1 }) > 3 {")
    );
}
