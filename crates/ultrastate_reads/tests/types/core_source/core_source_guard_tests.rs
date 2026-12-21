// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_reads::{CoreSource, SourceError};

/// What is refused in `text`, alone in the file `src/a.rs`.
fn refused(text: &str) -> Option<String> {
    match CoreSource::parse(&[("src/a.rs", text)]) {
        Err(SourceError::Forbidden { file, what }) => {
            assert_eq!(file, "src/a.rs");
            Some(what)
        }
        _ => None,
    }
}

fn assert_refused(cases: &[(&str, &str)]) {
    for (text, what) in cases {
        assert_eq!(refused(text).as_deref(), Some(*what), "{text}");
    }
}

const NOT_KNOWN: &str = "an item not known";

#[test]
pub fn a_static_is_refused_in_a_module_and_in_a_function() {
    assert_refused(&[
        ("static COUNT: u8 = 0;", NOT_KNOWN),
        ("fn f() { static COUNT: u8 = 0; }", NOT_KNOWN),
    ]);
}

#[test]
pub fn a_foreign_function_is_refused() {
    assert_refused(&[("extern \"C\" { fn f(); }", NOT_KNOWN)]);
}

#[test]
pub fn an_item_a_macro_gives_is_refused() {
    assert_refused(&[
        ("macro_rules! m { () => {} }", NOT_KNOWN),
        ("include!(\"other.rs\");", NOT_KNOWN),
    ]);
}

#[test]
pub fn a_trait_an_extern_crate_and_a_union_are_refused() {
    assert_refused(&[
        ("trait Places { fn get_mut(&mut self); }", NOT_KNOWN),
        ("extern crate std;", NOT_KNOWN),
        ("union Bits { a: u8 }", NOT_KNOWN),
    ]);
}

#[test]
pub fn an_attribute_is_known() {
    assert_refused(&[
        ("#[cfg(test)] fn f() {}", "the attribute cfg"),
        ("#[cfg(test)] use crate::f;", "the attribute cfg"),
        ("#[cfg(test)] const A: u8 = 0;", "the attribute cfg"),
        ("#[cfg_attr(a, b)] fn f() {}", "the attribute cfg_attr"),
        ("#[path = \"other.rs\"] fn f() {}", "the attribute path"),
        ("#[track_caller] fn f() {}", "the attribute track_caller"),
        ("struct A { #[cfg(test)] a: u8 }", "the attribute cfg"),
    ]);
    assert_eq!(refused("#[inline(always)] fn f() {}"), None);
}

#[test]
pub fn an_import_names_an_item_of_the_core() {
    let unnamed = "an import that names no item";
    assert_refused(&[
        ("use crate::{f as g};", unnamed),
        ("use crate::f as g;", unnamed),
        ("use crate::operators::*;", unnamed),
        ("use crate::{a::b, c};", unnamed),
    ]);
    assert_eq!(refused("use crate::operators::{f, g};"), None);
}

#[test]
pub fn an_import_from_the_standard_library_is_refused() {
    assert_refused(&[(
        "use core::mem::swap;",
        "an import from the standard library",
    )]);
}

#[test]
pub fn equality_is_the_derived_one() {
    assert_refused(&[("impl PartialEq for A {}", NOT_KNOWN)]);
    assert_eq!(refused("impl core::fmt::Debug for A {}"), None);
}

#[test]
pub fn a_conversion_is_one_into_event() {
    assert_refused(&[("impl From<u8> for A {}", NOT_KNOWN)]);
    assert_eq!(refused("impl From<A> for Event {}"), None);
}

#[test]
pub fn unsafe_code_is_refused() {
    assert_refused(&[("fn f() { unsafe { g() } }", "unsafe code")]);
}

#[test]
pub fn a_macro_is_an_assertion() {
    assert_refused(&[("const A: bool = cfg!(debug_assertions);", "the macro cfg")]);
    assert_eq!(refused("fn f() { debug_assert!(a); }"), None);
}

#[test]
pub fn a_module_has_its_file_among_those_given() {
    let parse = |files: &[(&str, &str)]| CoreSource::parse(files).err().map(|e| e.to_string());
    let root = "#![no_std] mod a; struct Node { x: u8 }";
    let lost = Some("src/lib.rs holds the module a of no file given".to_owned());
    assert_eq!(parse(&[("src/lib.rs", root)]), lost);
    assert_eq!(parse(&[("src/lib.rs", root), ("src/b/a.rs", "")]), lost);
    assert_eq!(parse(&[("src/lib.rs", root), ("src/a.rs", "")]), None);
    let within = Some("src/a.rs holds the module b of no file given".to_owned());
    assert_eq!(parse(&[("src/a.rs", "mod b {}")]), within);
    let nested = [
        ("src/lib.rs", root),
        ("src/a/mod.rs", "mod b;"),
        ("src/a/b.rs", "mod c;"),
    ];
    let deeper = Some("src/a/b.rs holds the module c of no file given".to_owned());
    assert_eq!(parse(&nested), deeper);
    let [lib, a, b] = nested;
    assert_eq!(parse(&[lib, a, b, ("src/a/b/c.rs", "")]), None);
}

#[test]
pub fn the_root_file_is_without_the_standard_library() {
    let node = "struct Node { a: u8 }";
    let error = CoreSource::parse(&[("src/lib.rs", node)]).err().unwrap();
    assert_eq!(error.to_string(), "src/lib.rs holds the standard library");
    let root = format!("#![no_std]\n{node}");
    assert!(CoreSource::parse(&[("src/lib.rs", &root)]).is_ok());
}
