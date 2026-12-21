// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{Kind, NamedLine, Record};

/// The kind, name and value of each line the record `text` names.
fn named(text: &str) -> Vec<(Kind, String, String)> {
    Record::new(text)
        .named()
        .iter()
        .map(|line| (line.kind(), line.name().to_owned(), line.value().to_owned()))
        .collect()
}

#[test]
fn each_kind_is_named_in_its_form_alone() {
    let things: Vec<(Kind, String, String)> = Kind::ALL
        .iter()
        .enumerate()
        .map(|(at, kind)| (*kind, format!("n{at}"), format!("v{at}")))
        .collect();
    let mut lines: Vec<String> = things
        .iter()
        .map(|(kind, name, value)| NamedLine::new(*kind, name, value).to_string())
        .collect();
    assert_eq!(lines[0], "- Configuration `n0`: `v0`");
    let others = [
        "- Parser: `tla-rs` at `f1`",
        " - Core `c`: `v`",
        "- Core `c`: `v`.",
        "- Crate `c`: `v`",
    ];
    lines.extend(others.iter().map(|line| (*line).to_owned()));
    assert_eq!(named(&lines.join("\n")), things);
}

#[test]
fn a_name_and_a_value_hold_a_character_and_no_backtick() {
    for text in [
        "- Core ``: `v`",
        "- Core `c`: ``",
        "- Core `c` `d`: `v`",
        "- Core `c`:`v`",
        "- Core  `c`: `v`",
        "- Core `c`: `v`\r",
    ] {
        assert!(named(text).is_empty(), "{text}");
    }
    assert_eq!(named("x\n- Core `c`: `v`\ny").len(), 1);
}

#[test]
fn a_name_may_span_lines_as_the_pythons_pattern_lets_it() {
    let found = named("- Module `a\nb`: `v`\n- Core `c`: `w`");
    assert_eq!(
        found,
        [
            (Kind::Module, "a\nb".to_owned(), "v".to_owned()),
            (Kind::Core, "c".to_owned(), "w".to_owned())
        ]
    );
    let inside = named("- Module `a\n- Core `c`: `w`");
    assert_eq!(inside, [(Kind::Core, "c".to_owned(), "w".to_owned())]);
}
