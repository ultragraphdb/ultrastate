// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/hoist.rs`, compiled into the library: the rewrite is internal.

use crate::utils::hoist::hoist;

fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn binds_a_repeated_call_once() {
    assert_eq!(
        hoist("f(s) + f(s)", &names(&["s"]), &names(&["f"])),
        "let f_value = f(s); f_value + f_value"
    );
    assert_eq!(
        hoist("g(a, b) == g(a, b)", &names(&["a", "b"]), &names(&["g"])),
        "let g_value = g(a, b); g_value == g_value"
    );
}

#[test]
fn binds_a_call_on_the_first_parameter_alone() {
    assert_eq!(
        hoist("f(s) * f(s) + k", &names(&["s", "e"]), &names(&["f"])),
        "let f_value = f(s); f_value * f_value + k"
    );
}

#[test]
fn leaves_a_longer_name_that_ends_in_the_call() {
    assert_eq!(
        hoist(
            "top(s) + top(s) + n_top(s)",
            &names(&["s"]),
            &names(&["top", "n_top"])
        ),
        "let top_value = top(s); top_value + top_value + n_top(s)"
    );
}

#[test]
fn counts_neither_a_method_nor_a_single_call() {
    for code in ["x.f(s) + f(s)", "f(s) + 1"] {
        assert_eq!(hoist(code, &names(&["s"]), &names(&["f"])), code);
    }
}

#[test]
fn keeps_a_local_the_code_already_names() {
    let code = "f(s) + f(s) + f_value";
    assert_eq!(hoist(code, &names(&["s"]), &names(&["f"])), code);
}

#[test]
fn binds_without_parameters() {
    assert_eq!(
        hoist("f() + f()", &[], &names(&["f"])),
        "let f_value = f(); f_value + f_value"
    );
}
