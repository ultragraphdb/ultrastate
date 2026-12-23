// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use crate::utils_tests::Case;

#[test]
fn test_a_nested_tuple_keeps_its_parentheses() {
    let case = Case::cell("type_nested_tuple")
        .with(
            r"/\ grown \in [Server -> SUBSET (Term \X Server)]",
            r"/\ grown \in [Server -> SUBSET (Term \X (Server \X Term))]",
        )
        .with(
            r"\cup {<<r.node.term, p>>}",
            r"\cup {<<r.node.term, <<p, 0>>>>}",
        )
        .adding("Zero == nodes[0].term = 0")
        .property("Zero");
    let (spec, exec) = case.texts();
    assert!(spec.contains("grown : Z -> Z * (Z * Z) -> Prop;"), "{spec}");
    assert!(exec.contains("grownX : Z -> list (Z * (Z * Z));"), "{exec}");
}

#[test]
fn test_a_tuple_first_in_a_tuple_needs_no_parentheses() {
    let case = Case::cell("type_first_tuple")
        .with(
            r"/\ grown \in [Server -> SUBSET (Term \X Server)]",
            r"/\ grown \in [Server -> SUBSET ((Term \X Server) \X Term)]",
        )
        .with(
            r"\cup {<<r.node.term, p>>}",
            r"\cup {<<<<r.node.term, p>>, 0>>}",
        )
        .adding("Zero == nodes[0].term = 0")
        .property("Zero");
    let spec = case.spec();
    assert!(spec.contains("grown : Z -> Z * Z * Z -> Prop;"), "{spec}");
}
