// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/types/let_groups/mod.rs`, compiled into the library: the type is
//! internal. The fixture is read as a module, which holds no model.

use std::path::PathBuf;
use std::sync::OnceLock;

use ultrastate_tla::TlaModule;

use super::LetGroups;

fn module() -> &'static TlaModule {
    static MODULE: OnceLock<TlaModule> = OnceLock::new();
    MODULE.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/LetShapes.tla");
        TlaModule::read(&path).unwrap()
    })
}

/// The names of the definitions of each `LET` whose `IN` body may start at the offset of
/// `text` plus `shift` in the fixture, outermost first.
fn groups_at(text: &str, shift: usize) -> Vec<Vec<String>> {
    let spec = module().spec();
    let def = module().definition("Shapes").unwrap();
    let id = spec.def(def).module;
    let source = &spec.modules[id.index()].source;
    let offset = source.find(text).unwrap_or_else(|| panic!("no {text}")) + shift;
    let lets = LetGroups::new(spec);
    lets.at(id, u32::try_from(offset).unwrap())
        .iter()
        .map(|g| {
            lets.group(*g)
                .iter()
                .map(|d| spec.def(*d).name.as_str().to_owned())
                .collect()
        })
        .collect()
}

fn names(items: &[&[&str]]) -> Vec<Vec<String>> {
    items
        .iter()
        .map(|g| g.iter().map(|n| (*n).to_owned()).collect())
        .collect()
}

#[test]
fn the_in_body_starts_past_comments_and_at_each_opening_parenthesis() {
    let outer = names(&[&["u", "w"]]);
    assert_eq!(groups_at("((u + w)", 0), outer);
    assert_eq!(groups_at("((u + w)", 1), outer);
    assert_eq!(groups_at("((u + w)", 2), outer);
    assert!(groups_at("((u + w)", 3).is_empty());
    assert!(groups_at("\\* a line comment", 0).is_empty());
}

#[test]
fn a_let_in_the_in_body_has_a_group_of_its_own() {
    assert_eq!(groups_at("z + z", 0), names(&[&["z"]]));
}

#[test]
fn an_in_body_that_is_a_let_starts_where_its_in_body_does() {
    assert_eq!(groups_at("a1 + b1", 0), names(&[&["a1"], &["b1"]]));
    assert!(groups_at("LET b1", 0).is_empty());
}

#[test]
fn an_offset_no_in_body_starts_at_has_no_group() {
    let lets = LetGroups::new(module().spec());
    let id = module()
        .spec()
        .def(module().definition("Chain").unwrap())
        .module;
    assert!(lets.at(id, 0).is_empty());
    assert!(lets.group(usize::MAX).is_empty());
}
