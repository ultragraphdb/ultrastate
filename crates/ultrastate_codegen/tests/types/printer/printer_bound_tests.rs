// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The bounds fixture: sets whose greatest value is 8, one past a `u8`; set filters; membership;
//! quantifiers over sets; a domain constant a definition names; CHOOSE. `Step` is checked against
//! `tla-rs`. The process holds its model.
#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use tla_tools_value::Value;
use ultrastate_codegen::{
    CrateWriter, GeneratedCrate, Generator, IntRange, Printer, Provenance, RustType, SetDomain,
    TypeTable,
};
use ultrastate_tla::TlaModel;

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&fixture("Bounds.cfg")).unwrap())
}

fn generated() -> &'static GeneratedCrate {
    static CRATE: OnceLock<GeneratedCrate> = OnceLock::new();
    CRATE.get_or_init(|| Generator::new(model(), false).generate().unwrap())
}

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_codegen")
        .join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn constant(name: &str) -> String {
    let found = generated().constants().iter().find(|(n, _)| n == name);
    found
        .unwrap_or_else(|| panic!("no constant {name}"))
        .1
        .clone()
}

fn function(name: &str) -> String {
    let f = generated().functions().iter().find(|f| f.name() == name);
    f.unwrap_or_else(|| panic!("no function {name}"))
        .code()
        .to_owned()
}

#[test]
fn a_set_holds_a_bit_for_every_value_up_to_the_greatest() {
    assert_eq!(generated().set_type(), "u16");
    let (_, set) = &generated().aliases()[1];
    assert_eq!(
        set,
        "/// A set of integers in `0..16` as a bitset: bit `x` holds the value `x`.\npub type Set = u16;\n"
    );
}

#[test]
fn an_unnamed_set_takes_no_name_a_definition_prints_as() {
    assert_eq!(
        constant("DOM"),
        "/// The values of `Dom` (Bounds.tla:9).\npub const DOM: [i32; 3] = [5, 6, 7];\n"
    );
    assert_eq!(
        constant("DOM_2"),
        "/// The values of the set at Bounds.tla:11.\npub const DOM_2: [i32; 4] = [0, 1, 2, 3];\n"
    );
    assert!(function("in_dom").contains("DOM.iter().copied().any(|y| y == l)"));
}

#[test]
fn a_filter_over_a_bitset_keeps_the_bitset_domain() {
    assert!(
        function("step_probe")
            .contains("bits(s.seen).filter(|&y| y > 1).fold(0, |acc, x| acc | bit(x))"),
        "{}",
        function("step_probe")
    );
}

fn printer() -> Printer<'static> {
    Printer::new(model(), TypeTable::read(model()).unwrap()).unwrap()
}

#[test]
fn cardinality_ranges_over_the_size_of_the_domain() {
    let node = RustType::record("Node");
    let (_, ty) = printer().print_definition("CardSeen", &[node]).unwrap();
    assert_eq!(ty, RustType::Int(IntRange::new(0, 4)));
}

#[test]
fn choose_drops_the_least_conjunct_only_over_a_domain_of_0_to_n() {
    let set = RustType::Bits(SetDomain::of(0..=2).unwrap());
    let mut p = printer();
    let _slot = p
        .print_definition("LeastSlot", std::slice::from_ref(&set))
        .unwrap();
    let _gapped = p.print_definition("LeastGapped", &[set]).unwrap();
    let code = |name: &str| {
        p.functions()
            .iter()
            .find(|f| f.name() == name)
            .unwrap()
            .code()
            .to_owned()
    };
    assert!(
        code("least_slot").contains("witness(SLOT.iter().copied().find(|&y| bit_in(y, q)))"),
        "{}",
        code("least_slot")
    );
    assert!(
        code("least_gapped").contains(
            "witness(GAPPED.iter().copied().find(|&y| bit_in(y, q) && (0..=(y - 1)).all(|z| !bit_in(z, q))))"
        ),
        "{}",
        code("least_gapped")
    );
}

/// The values of the function `value`, a tuple or another function, in ascending arguments.
fn func_values(value: &Value) -> Vec<Value> {
    let value = value.materialize().unwrap();
    if let Value::Tuple(items) = &value {
        items.to_vec()
    } else if let Value::Func(func) = &value {
        func.values.to_vec()
    } else {
        panic!("{value} is not a function")
    }
}

/// The set of integers `value` as a bitset: bit `x` for the value `x`.
fn bits(value: &Value) -> u64 {
    let elements = value.elements().unwrap();
    elements.iter().map(|v| 1_u64 << v.as_int().unwrap()).sum()
}

/// `tla-rs`'s outcome `value` as the driver prints it: votes, seen, n, b, sends.
fn outcome_line(value: &Value) -> String {
    let parts = func_values(value);
    format!(
        "{} {} {} {} {}",
        bits(&parts[0]),
        bits(&parts[1]),
        parts[2].as_int().unwrap(),
        parts[3].as_bool().unwrap(),
        parts[4].as_bool().unwrap()
    )
}

fn expected(name: &str) -> Vec<String> {
    let def = model().module().definition(name).unwrap();
    let table = model().eval_definition(def).unwrap();
    func_values(&table).iter().map(outcome_line).collect()
}

const DRIVER: &str = r#"
use bounds::{init_node, step, Event, Message, Node, NodeOut};
fn line(o: NodeOut) {
    let n = o.node();
    println!("{} {} {} {} {}", n.votes(), n.seen(), n.n(), n.b(), o.out().is_some());
}
fn probes() -> [Event; 7] {
    [Message::vote(8).unwrap(), Message::vote(3).unwrap(), Message::vote(1).unwrap(),
     Message::probe(0).unwrap(), Message::probe(3).unwrap(), Message::probe(6).unwrap(),
     Message::probe(7).unwrap()].map(Event::from)
}
fn prepared() -> Node {
    let mut s = step(init_node(0), Event::from(Message::vote(8).unwrap())).node();
    for _ in 0..3 { s = step(s, Event::from(Message::probe(2).unwrap())).node(); }
    s
}
fn main() {
    for e in probes() { line(step(init_node(0), e)); }
    for e in probes() { line(step(prepared(), e)); }
}
"#;

fn rustc(dir: &Path, args: &[&str]) {
    let output = Command::new("rustc")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn step_computes_what_tla_rs_computes() {
    let dir = scratch("bounds_driver");
    let provenance = Provenance::new("t", "Bounds.tla", "c", true, "", "gen");
    let _report = CrateWriter::new(&dir)
        .write(&generated().crate_files("bounds"), &provenance)
        .unwrap();
    let lib = [
        "--edition",
        "2021",
        "--crate-type",
        "rlib",
        "--crate-name",
        "bounds",
        "-D",
        "warnings",
    ];
    rustc(&dir, &[&lib[..], &["src/lib.rs"]].concat());
    std::fs::write(dir.join("main.rs"), DRIVER).unwrap();
    rustc(
        &dir,
        &[
            "--edition",
            "2021",
            "--extern",
            "bounds=libbounds.rlib",
            "-L",
            ".",
            "main.rs",
        ],
    );
    let run = Command::new(dir.join("main")).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let lines: Vec<String> = String::from_utf8_lossy(&run.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    let mut want = expected("Fresh");
    want.extend(expected("Later"));
    assert_eq!(lines, want);
}
