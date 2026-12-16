// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The names fixture: locals named after helpers, called functions, the printer's own locals and
//! Rust keywords are renamed; a `CASE`'s field bindings are never shadowed; a tag named `Set`
//! beside the bitset type compiles without a warning in both layouts; functions and sets over
//! equal domains written apart share one type. `Step` is checked against `tla-rs` for every node
//! and event of the bounds, in a debug build. The process holds its model.
#![cfg(test)]

#[path = "../../utils_tests/code_text.rs"]
mod code_text;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use code_text::{assert_code_contains, assert_code_lacks};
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
    MODEL.get_or_init(|| TlaModel::load(&fixture("Names.cfg")).unwrap())
}

fn generated(multiple: bool) -> &'static GeneratedCrate {
    static ONE: OnceLock<GeneratedCrate> = OnceLock::new();
    static MANY: OnceLock<GeneratedCrate> = OnceLock::new();
    let cell = if multiple { &MANY } else { &ONE };
    cell.get_or_init(|| Generator::new(model(), multiple).generate().unwrap())
}

/// The code of the function `name`.
fn function(name: &str) -> String {
    let f = generated(false)
        .functions()
        .iter()
        .find(|f| f.name() == name);
    f.unwrap_or_else(|| panic!("no function {name}"))
        .code()
        .to_owned()
}

#[test]
fn a_bound_variable_takes_no_name_of_a_helper_it_calls() {
    let code = function("step_helpers");
    for part in [
        "(0..=1).any(|at_value| i32::from(at(&s.f, at_value)) == i32::from(e_l))",
        "(0..=2).any(|bit_value| (bit(bit_value) & !s.g == 0)",
        "(0..=2).any(|bits_value| bits(s.g).any(",
        "(0..=3).any(|witness_value| witness(",
        "(0..=3).any(|narrow_value| (({ let mut r_value_2 = s; r_value_2.n = narrow(narrow_value);",
        "(0..=3).any(|card_value| (card(s.g) == card_value)",
    ] {
        assert!(code.contains(part), "{part}\n{code}");
    }
}

#[test]
fn a_parameter_takes_no_name_of_a_called_function_or_a_keyword() {
    assert!(function("wrap").contains("fn wrap(s: Node, quiet_value: i32) -> NodeOut"));
    assert!(function("inc").contains("fn inc(match_value: i32) -> i32"));
    assert!(function("step_keyword").contains("(0..=1).any(|loop_value| loop_value == "));
    assert!(function("step_calls").contains("(0..=1).any(|twice_value| twice(twice_value)"));
}

#[test]
fn the_locals_of_an_except_take_no_name_of_a_called_function() {
    let code = function("step_temps");
    for part in [
        "let mut r_value = s;",
        "let old_value = i32::from(r_value.n);",
        "r_value.n = narrow(r(old_value));",
        "*slot_value = narrow(slot(old(old_value_2)));",
    ] {
        assert!(code.contains(part), "{part}\n{code}");
    }
}

#[test]
fn a_local_inside_a_case_arm_takes_no_name_of_its_field_bindings() {
    let code = function("val");
    assert!(
        code.contains(
            "Event(EventCase::Field { l: e_l }) => (0..=3).any(|e_l_2| e_l_2 > i32::from(e_l))"
        ),
        "{code}"
    );
}

#[test]
fn a_body_that_is_one_block_is_printed_without_it() {
    let inc = function("inc");
    assert!(
        inc.contains("-> i32 {\n    let up = match_value + 1; if up == 4 {"),
        "{inc}"
    );
    let code = function("wrap");
    assert!(code.contains("-> NodeOut {\n    quiet({"), "{code}");
    let temps = function("step_temps");
    assert!(
        temps.contains("-> NodeOut {\n    quiet({ let mut r_value"),
        "{temps}"
    );
}

#[test]
fn functions_over_equal_domains_written_apart_share_one_array_type() {
    // `[x \in 0..1 |-> e.l]` and `[x \in Two |-> x]` are the branches of one IF.
    let code = function("step_domains");
    assert!(code.contains("DOM_4.map(|_| e_l)"), "{code}");
    assert!(code.contains("TWO.map(narrow)"), "{code}");
    let constants = generated(false).constants();
    let doc = |name: &str| {
        let found = constants.iter().find(|(n, _)| n == name);
        found
            .unwrap_or_else(|| panic!("no constant {name}"))
            .1
            .clone()
    };
    assert!(doc("TWO").contains("/// The values of `Two` (Names.tla:9)."));
    assert!(doc("DOM_4").contains("/// The values of the set at Names.tla:60."));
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

/// `tla-rs`'s value of `Expected`: per node and event, the outcome as the driver prints it.
fn expected() -> Vec<String> {
    let def = model().module().definition("Expected").unwrap();
    let table = model().eval_definition(def).unwrap();
    let line = |row: &Value| {
        let parts = func_values(row);
        let int = |k: usize| parts[k].as_int().unwrap();
        let g: i64 = parts[3]
            .elements()
            .unwrap()
            .iter()
            .map(|v| 1_i64 << v.as_int().unwrap())
            .sum();
        format!("{} {} {} {g} {}", int(0), int(1), int(2), int(4))
    };
    func_values(&table).iter().map(line).collect()
}

/// Per node `n + 4 * a + 16 * b + 64 * m`, made by a Load, the outcome of every other event, in
/// the order `4 * tag + l`.
const DRIVER: &str = r#"
use names::{init_node, step, Event, Message};
fn v(x: usize) -> i32 { [0, 1, 2, 3, 4, 5, 6, 7][x] }
fn event(j: usize) -> Event {
    let l = v(j % 4);
    let m = match j / 4 {
        0 => Message::set(l).unwrap(),
        1 => Message::helpers(l).unwrap(),
        2 => Message::calls(l).unwrap(),
        3 => Message::keyword(l).unwrap(),
        4 => Message::temps(l).unwrap(),
        5 => Message::field(l).unwrap(),
        _ => Message::domains(l).unwrap(),
    };
    Event::from(m)
}
fn main() {
    for i in 0..512_usize {
        let load = Message::load(v(i % 4), v(i / 4 % 4), v(i / 16 % 4), v(i / 64)).unwrap();
        let s = step(init_node(0), Event::from(load)).node();
        for j in 0..28 {
            let o = step(s, event(j));
            let n = o.node();
            let f = n.f();
            let sent = i32::from(o.out().is_some());
            println!("{} {} {} {} {}", n.n(), f[0], f[1], n.g(), sent);
        }
    }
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

/// Writes the crate of `multiple`'s layout to `dir` and compiles it with debug assertions on
/// and warnings denied.
fn compile(dir: &Path, multiple: bool) {
    let provenance = Provenance::new("t", "Names.tla", "c", true, "", "gen");
    let _report = CrateWriter::new(dir)
        .write(&generated(multiple).crate_files("names"), &provenance)
        .unwrap();
    let lib = [
        "--edition",
        "2021",
        "--crate-type",
        "rlib",
        "--crate-name",
        "names",
        "-D",
        "warnings",
        "-C",
        "debug-assertions=on",
        "-C",
        "opt-level=0",
        "src/lib.rs",
    ];
    rustc(dir, &lib);
}

#[test]
fn both_layouts_compile_without_a_warning() {
    let dir = scratch("names_multi");
    compile(&dir, true);
    let step = std::fs::read_to_string(dir.join("src/step/mod.rs")).unwrap();
    assert_code_contains(&step, "Event(EventCase::Set {");
    assert_code_lacks(&step, "use crate::{Set");
}

#[test]
fn step_computes_what_tla_rs_computes_for_every_node_and_event() {
    let dir = scratch("names_driver");
    compile(&dir, false);
    std::fs::write(dir.join("main.rs"), DRIVER).unwrap();
    let main = [
        "--edition",
        "2021",
        "--extern",
        "names=libnames.rlib",
        "-L",
        ".",
        "-C",
        "debug-assertions=on",
        "main.rs",
    ];
    rustc(&dir, &main);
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
    let want = expected();
    assert_eq!(want.len(), 512 * 28);
    assert_eq!(lines, want);
}
