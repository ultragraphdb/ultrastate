// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The Synod crate against the committed `paxos_single`, and its two layouts against each other.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::OnceLock;

use ultrastate_codegen::{GeneratedCrate, Generator};

use crate::utils_tests::{bodies, body, committed_crate, rustc_lib, scratch, synod_model};

fn generated(multiple: bool) -> &'static GeneratedCrate {
    static MULTI: OnceLock<GeneratedCrate> = OnceLock::new();
    static SINGLE: OnceLock<GeneratedCrate> = OnceLock::new();
    let cell = if multiple { &MULTI } else { &SINGLE };
    cell.get_or_init(|| Generator::new(synod_model(), multiple).generate().unwrap())
}

/// The crate written with `gen`'s headers and formatted, by path and body.
fn written(multiple: bool, name: &str) -> Vec<(PathBuf, String)> {
    let dir = scratch(name);
    let provenance = ultrastate_codegen::Provenance::new("t", "S.tla", "c", true, "N = 3", "gen");
    let files = generated(multiple).crate_files("paxos_single");
    let _report = ultrastate_codegen::CrateWriter::new(&dir)
        .write(&files, &provenance)
        .unwrap();
    bodies(&dir)
}

#[test]
fn equals_the_committed_crate_below_every_header() {
    let new = written(true, "crate_committed");
    let committed = bodies(&committed_crate());
    let paths =
        |files: &[(PathBuf, String)]| files.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();
    assert_eq!(paths(&new), paths(&committed));
    for ((path, a), (_, b)) in new.iter().zip(&committed) {
        assert_eq!(a, b, "{}", path.display());
    }
}

#[test]
fn generates_the_same_crate_twice() {
    let again = Generator::new(synod_model(), true).generate().unwrap();
    assert_eq!(&again, generated(true));
}

#[test]
fn stores_integers_and_sets_in_the_smallest_types() {
    let g = generated(true);
    assert_eq!(g.int_type(), "i8");
    assert_eq!(g.set_type(), "u8");
    assert_eq!(g.source_module(), "SynodPriest");
    assert_eq!(g.subject().noun(), "priest");
    assert!(g.is_multiple());
    assert!(!generated(false).is_multiple());
}

#[test]
fn holds_the_items_in_dependency_order() {
    let g = generated(true);
    let types: Vec<&str> = g.types().iter().map(|t| t.name()).collect();
    assert_eq!(
        types,
        [
            "Status",
            "VoteSlot",
            "Node",
            "LocalEvent",
            "Message",
            "Event",
            "NodeOut"
        ]
    );
    let names: Vec<&str> = g.constants().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        [
            "N",
            "MAX_BALLOT",
            "MAX_DECREE",
            "NO_BALLOT",
            "NO_DECREE",
            "BALLOT",
            "PRIEST",
            "LOCAL_EVENT"
        ]
    );
    let aliases: Vec<&str> = g.aliases().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(aliases, ["Int", "Set"]);
    let helpers: Vec<&str> = g.helpers().iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        helpers,
        ["narrow", "bit", "bit_in", "card", "digit", "witness", "at"]
    );
    let last = g.functions().last().unwrap();
    assert_eq!(last.name(), "init_node");
    assert!(last.is_public());
}

#[test]
fn the_single_file_exports_what_the_modules_export() {
    let single = written(false, "crate_single");
    let multi = written(true, "crate_multi");
    let lib = |files: &[(PathBuf, String)]| {
        files
            .iter()
            .find(|(p, _)| p.ends_with("src/lib.rs"))
            .unwrap()
            .1
            .clone()
    };
    let single_lib = lib(&single);
    let single_names: BTreeSet<String> = single_lib
        .lines()
        .filter_map(|l| l.strip_prefix("pub "))
        .filter_map(|rest| {
            rest.split([' ', '(', '<', ':', '='])
                .nth(1)
                .map(str::to_owned)
        })
        .collect();
    let multi_names: BTreeSet<String> = lib(&multi)
        .lines()
        .filter_map(|l| l.strip_prefix("pub use "))
        .flat_map(|rest| {
            let names = rest
                .split_once('{')
                .map_or(rest, |(_, n)| n)
                .trim_end_matches("};")
                .trim_end_matches(';');
            let names = names.rsplit("::").next().unwrap_or(names).to_owned();
            names.split(", ").map(str::to_owned).collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(single_names, multi_names);
    assert_eq!(single.len(), 2);
}

#[test]
fn both_layouts_compile_as_a_no_std_library() {
    for multiple in [false, true] {
        let dir = scratch(&format!("crate_compile_{multiple}"));
        let provenance =
            ultrastate_codegen::Provenance::new("t", "S.tla", "c", true, "N = 3", "gen");
        let files = generated(multiple).crate_files("paxos_single");
        let _report = ultrastate_codegen::CrateWriter::new(&dir)
            .write(&files, &provenance)
            .unwrap();
        let output = rustc_lib(&dir.join("src/lib.rs"), &dir, &["-D", "warnings"]);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn the_core_file_carries_its_own_doc() {
    let core = generated(false).core_file();
    assert!(core.starts_with(
        "//! The Synod priest: types, `step` and `init_node` from SynodPriest.tla.\n\n"
    ));
    assert!(core.contains("pub fn step(s: Node, e: Event) -> NodeOut {"));
    assert_eq!(body(&core), core);
}

#[test]
fn the_manifest_names_the_crate() {
    let files = generated(true).crate_files("other_name");
    let manifest = files
        .iter()
        .find(|f| f.path().ends_with("Cargo.toml"))
        .unwrap();
    assert!(
        manifest
            .body()
            .starts_with("[package]\nname = \"other_name\"\n")
    );
    assert!(
        manifest
            .body()
            .contains("generated from SynodPriest.tla: no_std, no heap, no unsafe")
    );
}
