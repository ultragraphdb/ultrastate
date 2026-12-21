// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{extended, instantiated, module_code, strip};

fn stripped(text: &str) -> String {
    strip(&text.chars().collect::<Vec<_>>())
}

fn set(names: &[&str]) -> std::collections::BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn comments_nest_and_strings_are_emptied() {
    let found = stripped("a (* b (* c *) d *) e \\* f\ng \"\\* h\" i");
    assert_eq!(
        found.split_whitespace().collect::<Vec<_>>(),
        ["a", "e", "g", "\"\"", "i"]
    );
    assert_eq!(stripped("a (* b\nc *) d").matches('\n').count(), 1);
    assert_eq!(stripped("x \"a\\\"b\" y"), "x \"\" y");
    assert_eq!(stripped("x \"open\ny"), "x \"\"\ny");
    assert_eq!(stripped("x \"a\\\nb\""), "x \"\"\\\nb\"\"");
    assert_eq!(stripped("x \"a\\"), "x \"\"\\");
    assert_eq!(stripped("a *) b"), "a *) b");
    assert_eq!(stripped("(* open"), " ");
    assert_eq!(stripped("a \\* to the end"), "a ");
}

#[test]
fn the_code_lies_between_the_header_and_the_end() {
    let text = "Notes\n---- MODULE M ----\nEXTENDS A\n(* EXTENDS Hidden *)\n====\nEXTENDS After\n";
    assert!(module_code(text).contains("Notes"));
    let code = module_code("  ---- MODULE M ----EXTENDS A\n=== no\n==== end\nEXTENDS After\n");
    assert_eq!(code, "EXTENDS A\n=== no\n");
    assert_eq!(module_code("---- MODULE M ----\nA == 1\n"), "\nA == 1\n");
    assert_eq!(module_code("---MODULE M----\nx"), "---MODULE M----\nx");
    assert_eq!(module_code("---- MODULE ----\nx"), "---- MODULE ----\nx");
    assert_eq!(module_code("----MODULE\tM\t---- x"), " x");
    assert_eq!(module_code("---- MODULEM ----x"), "---- MODULEM ----x");
    assert_eq!(module_code("---- MODULE M ---x"), "---- MODULE M ---x");
    assert_eq!(module_code("---- MODUL"), "---- MODUL");
    assert_eq!(module_code("---- MODULE -----x"), "---- MODULE -----x");
}

#[test]
fn imports() {
    let code = "EXTENDS Naturals, Base,\n  TLAPS\nV == INSTANCE Voting WITH x <- y\nINSTANCE Other";
    assert_eq!(extended(code), set(&["Naturals", "Base", "TLAPS"]));
    assert_eq!(instantiated(code), set(&["Voting", "Other"]));
}

#[test]
fn a_keyword_starts_a_word_and_a_name_follows_it() {
    assert!(extended("XEXTENDS A\nEXTENDSB\nEXTENDS\n").is_empty());
    assert_eq!(
        extended("_EXTENDS A\nEXTENDS B ,\n C , ,D"),
        set(&["B", "C"])
    );
    assert_eq!(extended("(EXTENDS É, Ü2"), set(&["É", "Ü2"]));
    assert_eq!(extended("EXTENDS A EXTENDS B"), set(&["A", "B"]));
    assert_eq!(instantiated("INSTANCE A, B"), set(&["A"]));
}
