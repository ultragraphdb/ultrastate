// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The constructs fixture: what the generator prints for each construct of `TLA-core`, and
//! that the printed `step` computes what `tla-rs` computes. The process holds its model.
#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use tla_tools_value::Value;
use ultrastate_codegen::{CrateWriter, GeneratedCrate, Generator, Provenance};
use ultrastate_tla::TlaModel;

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&fixture("Constructs.cfg")).unwrap())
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

/// The code of the function `name`.
fn function(name: &str) -> String {
    let f = generated().functions().iter().find(|f| f.name() == name);
    f.unwrap_or_else(|| panic!("no function {name}"))
        .code()
        .to_owned()
}

fn assert_has(code: &str, part: &str) {
    assert!(code.contains(part), "missing\n{part}\nin\n{code}");
}

#[test]
fn a_record_is_a_struct_with_getters() {
    let node = generated()
        .types()
        .iter()
        .find(|t| t.name() == "Node")
        .unwrap();
    assert_has(node.def(), "pub struct Node {");
    assert_has(node.def(), "    level: Int,\n");
    assert_has(node.def(), "    seen: Set,\n");
    assert_has(node.def(), "    marks: [bool; 2],\n");
    assert_has(
        node.def(),
        "    pub fn level(&self) -> i32 {\n        i32::from(self.level)\n    }",
    );
}

#[test]
fn a_set_of_strings_is_an_enum_of_unit_variants() {
    let mode = generated()
        .types()
        .iter()
        .find(|t| t.name() == "Mode")
        .unwrap();
    assert_has(mode.def(), "pub enum Mode {\n");
    assert_has(mode.def(), "    Off,\n");
    assert_has(mode.def(), "    On,\n");
}

#[test]
fn a_sentinel_is_a_constant() {
    let (_, code) = generated()
        .constants()
        .iter()
        .find(|(n, _)| n == "NO_LEVEL")
        .unwrap();
    assert_eq!(
        code,
        "/// From `NoLevel` (Constructs.tla:9).\npub const NO_LEVEL: i32 = -1;\n"
    );
}

#[test]
fn let_inlines_and_remainder_is_euclidean() {
    assert_has(
        &function("step_raise"),
        "narrow((i32::from(s.level) + i32::from(e_l)).rem_euclid(4))",
    );
}

#[test]
fn forall_over_a_domain_is_all() {
    assert_has(
        &function("step_raise"),
        "SLOT.iter().copied().all(|y| !at(&s.marks, y))",
    );
}

#[test]
fn except_with_at_and_a_function_path_writes_through_at_mut() {
    let merge = function("step_merge");
    assert_has(&merge, "let old = r.seen; r.seen = old | e_q;");
    assert_has(&merge, "at_mut(&mut r.marks, ");
}

#[test]
fn set_operators_are_bit_operations() {
    assert_has(
        &function("step_merge"),
        "(e_q != 0) && ((e_q & s.seen) == 0)",
    );
    assert_has(
        &function("step_reset"),
        "r.seen = s.seen & !bit(i32::from(s.id));",
    );
}

#[test]
fn exists_over_a_set_is_any_and_a_false_constant_folds() {
    assert_has(
        &function("step_ping"),
        "(i32::from(e_l) > halve(3)) && bits(s.seen).any(|y| y == i32::from(e_to))",
    );
}

#[test]
fn an_if_on_a_constant_is_the_branch_taken() {
    let reset = function("step_reset");
    assert_has(&reset, "r.flag = !s.flag;");
    assert_has(&reset, "r.level = narrow(NO_LEVEL);");
    assert!(!reset.contains("if "), "{reset}");
}

#[test]
fn integer_division_is_floor_division() {
    assert_has(&function("halve"), "l.div_euclid(2)");
}

#[test]
fn choose_finds_a_witness() {
    assert_has(
        &function("least"),
        "witness(SLOT.iter().copied().find(|&y| bit_in(y, q) && SLOT.iter().copied().all(|z| !bit_in(z, q) || (y <= z))))",
    );
}

#[test]
fn if_is_an_expression_and_cardinality_counts_bits() {
    assert_has(&function("step_ack"), "quiet(if card(s.seen) == K {");
}

#[test]
fn case_on_the_tag_is_a_match_with_an_arm_function_each() {
    let step = function("step");
    assert_has(
        &step,
        "Event(EventCase::Raise { l: e_l }) => step_raise(s, e_l),",
    );
    assert_has(&step, "Event(EventCase::Reset) => step_reset(s),");
    assert_has(&step, "Event(EventCase::Ack { .. }) => step_ack(s),");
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

/// `tla-rs`'s outcome `value` as the driver prints it: level, mode, seen, flag, sends.
fn outcome_line(value: &Value) -> String {
    let parts = func_values(value);
    let seen: u64 = parts[2]
        .elements()
        .unwrap()
        .iter()
        .map(|v| 1_u64 << v.as_int().unwrap())
        .sum();
    let mode = format!("{}", parts[1]).trim_matches('"').to_owned();
    format!(
        "{} {} {} {} {}",
        parts[0].as_int().unwrap(),
        mode,
        seen,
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
use constructs::{init_node, step, Event, Message, NodeOut};
fn line(o: NodeOut) {
    let n = o.node();
    println!("{} {} {} {} {}", n.level(), format!("{:?}", n.mode()).to_lowercase(), n.seen(), n.flag(), o.out().is_some());
}
fn probes() -> [Event; 5] {
    [Event::raise(3).unwrap(), Event::merge(2).unwrap(), Event::reset(), Event::from(Message::ping(0, 3).unwrap()), Event::from(Message::ack(0).unwrap())]
}
fn main() {
    for e in probes() { line(step(init_node(0), e)); }
    for e in probes() { line(step(step(init_node(1), Event::merge(3).unwrap()).node(), e)); }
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
    let dir = scratch("constructs_driver");
    let provenance = Provenance::new("t", "Constructs.tla", "c", "K = 2", "gen");
    let _report = CrateWriter::new(&dir)
        .write(&generated().crate_files("constructs"), &provenance)
        .unwrap();
    rustc(
        &dir,
        &[
            "--edition",
            "2021",
            "--crate-type",
            "rlib",
            "--crate-name",
            "constructs",
            "-D",
            "warnings",
            "src/lib.rs",
        ],
    );
    std::fs::write(dir.join("main.rs"), DRIVER).unwrap();
    rustc(
        &dir,
        &[
            "--edition",
            "2021",
            "--extern",
            "constructs=libconstructs.rlib",
            "-L",
            ".",
            "main.rs",
        ],
    );
    let run = Command::new(dir.join("main")).output().unwrap();
    let lines: Vec<String> = String::from_utf8_lossy(&run.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    let mut want = expected("Fresh");
    want.extend(expected("Merged"));
    assert_eq!(lines, want);
}
