// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/total.rs`, compiled into the library: the module is internal.

use std::path::PathBuf;

use tla_tools_resolve::{DefBody, ExprKind};
use ultrastate_tla::TlaModule;

use crate::utils::total::is_total;

/// Whether each element of the sequence the definition `name` is, is total.
fn totals(name: &str) -> Vec<bool> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/LetShapes.tla");
    let module = TlaModule::read(&path).unwrap();
    let def = module.definition(name).unwrap();
    let DefBody::Expr(body) = &module.spec().def(def).body else {
        panic!("{name} is a function");
    };
    let ExprKind::Tuple(items) = &body.kind else {
        panic!("{name} is no sequence");
    };
    items.iter().map(|item| is_total(&module, item)).collect()
}

#[test]
fn reads_comparisons_sums_connectives_and_set_operations_are_total() {
    assert_eq!(totals("Total"), vec![true; 32]);
}

#[test]
fn a_part_that_may_run_a_fallback_or_loops_is_not_total() {
    assert_eq!(totals("Partial"), vec![false; 27]);
}
