// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::Example;

fn conjuncts(example: &Example) -> Vec<String> {
    let paths = example.paths().into_iter();
    paths
        .filter_map(|path| Some(path.strip_prefix("inv/")?.strip_suffix(".v")?.to_owned()))
        .collect()
}

#[test]
fn test_split_through_definitions_and_quantifiers() {
    assert_eq!(
        conjuncts(&Example::new("split_names")),
        [
            "TypeOK_nodes",
            "TypeOK_net",
            "TypeOK_begun",
            "TypeOK_held",
            "Inv_2",
            "EndsWithItsTerm_1",
            "EndsWithItsTerm_2",
            "StandsWhenReady_all",
            "Inv_5",
        ]
    );
}

#[test]
fn test_split_keeps_what_stands_around_a_part() {
    let example = Example::new("split_around").with(
        "nodes[p].me = p",
        "nodes[p].term > 0 => (nodes[p].me = p /\\ nodes[p].term <= MaxTerm)",
    );
    assert!(conjuncts(&example).contains(&"Inv_3".to_owned()));
    let first = example.text("inv/Inv_2.v");
    let second = example.text("inv/Inv_3.v");
    for text in [&first, &second] {
        assert!(text.contains("Server p ->"), "{text}");
        assert!(text.contains("0 < term (nodes st p) ->"), "{text}");
    }
    assert!(first.contains("me (nodes st p) = p"), "{first}");
    assert!(second.contains("term (nodes st p) <= MaxTerm"), "{second}");
}

#[test]
fn test_a_conjunct_stated_twice_is_one() {
    let example = Example::new("split_twice").with(
        "/\\ StandsWhenReady",
        "/\\ StandsWhenReady /\\ StandsWhenReady",
    );
    let all = conjuncts(&example);
    let same = all
        .iter()
        .filter(|name| name.starts_with("StandsWhenReady"));
    assert_eq!(same.count(), 1);
}

#[test]
fn test_a_definition_under_two_quantifiers_gives_two_files() {
    let example = Example::new("split_two_uses")
        .with("Inv ==", "Own == \\A q \\in Server : nodes[q].me = q\nInv ==")
        .with("/\\ StandsWhenReady", "/\\ StandsWhenReady /\\ (MaxTerm > 1 => Own) /\\ (MaxTerm > 2 => Own) /\\ (MaxTerm > 3 => Own)");
    let all = conjuncts(&example);
    let mut once = all.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), all.len(), "{all:?}");
    assert_eq!(
        all.iter().filter(|name| name.starts_with("Own")).count(),
        3,
        "{all:?}"
    );
}

#[test]
fn test_an_invariant_without_types_is_refused() {
    let refusal = Example::new("split_untyped")
        .with("/\\ TypeOK\n", "\n")
        .refusal();
    assert!(
        refusal.contains("of which TypeOK is no conjunct"),
        "{refusal}"
    );
}
