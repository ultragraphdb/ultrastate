// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The LET fixture: a definition without parameters is computed once before its `IN` body, or
//! before the branch that uses it twice or more, when that evaluates it anyway or no fallback can
//! run in it, unless one other bound definition alone reads it; any other is printed at each use.
//! `printer_let_closure_tests` checks the definitions with parameters. `Step` is checked against `tla-rs` for every node and event of
//! the bounds, in a debug build. The process holds its model.
#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use tla_tools_value::Value;
use ultrastate_codegen::{
    CrateWriter, GeneratedCrate, Generator, IntRange, Printer, Provenance, RustType, TypeTable,
};
use ultrastate_tla::TlaModel;

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&fixture("Lets.cfg")).unwrap())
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

/// The body of `LET a == s.n + e.l`, as printed.
const A: &str = "i32::from(s.n) + i32::from(e_l)";

#[test]
fn a_definition_used_once_is_inlined() {
    let code = function("step_once");
    assert!(!code.contains("let a"), "{code}");
    assert_eq!(code.matches(A).count(), 1, "{code}");
}

#[test]
fn a_definition_used_twice_where_both_are_evaluated_is_bound_once() {
    let code = function("step_twice");
    assert!(code.contains(&format!("    let a = {A}; quiet(")), "{code}");
    assert_eq!(code.matches(A).count(), 1, "{code}");
    assert!(code.contains("r.v = narrow((a * a) - a)"), "{code}");
}

#[test]
fn a_sum_used_in_the_branches_of_an_if_alone_is_bound_once() {
    let code = function("step_branch");
    assert!(code.contains(&format!("    let a = {A}; if ")), "{code}");
    assert_eq!(code.matches(A).count(), 1, "{code}");
}

#[test]
fn a_definition_used_in_the_guard_and_a_branch_is_bound_once() {
    let code = function("step_guard");
    assert!(
        code.contains(&format!("    let a = {A}; if a > 3 {{")),
        "{code}"
    );
    assert_eq!(code.matches(A).count(), 1, "{code}");
}

#[test]
fn a_sum_used_under_a_quantifier_alone_is_bound_outside_the_closure() {
    let code = function("step_quant");
    assert!(code.contains(&format!("    let a = {A}; quiet(")), "{code}");
    assert_eq!(code.matches(A).count(), 1, "{code}");
}

#[test]
fn a_let_in_an_in_body_is_bound_after_the_outer_let_it_reads() {
    let code = function("step_nested");
    assert!(
        code.contains(&format!("    let a = {A}; let b = a * 2; quiet(")),
        "{code}"
    );
    assert!(code.contains("narrow(b + (b - a))"), "{code}");
}

#[test]
fn of_two_definitions_one_is_bound_and_the_other_inlined() {
    let code = function("step_pair");
    assert!(code.contains(&format!("    let a = {A}; quiet(")), "{code}");
    assert!(!code.contains("let c"), "{code}");
    assert!(code.contains("narrow(a + ((a + 1) - a))"), "{code}");
}

#[test]
fn a_let_that_reads_a_bound_variable_is_bound_inside_the_closure() {
    let code = function("step_closure");
    assert!(
        code.contains(
            "bits(s.q).any(|x| { let d = x + i32::from(e_l); ((d * d) == 4) || (d == 1) })"
        ),
        "{code}"
    );
}

#[test]
fn a_definition_one_bound_definition_of_an_inner_let_reads_is_printed_in_its_value() {
    let code = function("step_chain");
    assert!(
        code.contains(&format!("    let b = ({A}) * 3; quiet(")),
        "{code}"
    );
    assert!(!code.contains("let a"), "{code}");
}

#[test]
fn a_choose_used_behind_its_guard_is_bound_in_the_branch_after_it() {
    let code = function("step_witness");
    assert!(
        code.contains(">= 1) { let w = witness((0..=3).find("),
        "{code}"
    );
    assert!(code.contains("; w + w } else { -1 }"), "{code}");
    assert_eq!(code.matches("witness((0..=3).find(").count(), 2, "{code}");
}

#[test]
fn a_choose_one_branch_evaluates_is_bound_in_that_branch() {
    let code = function("step_place");
    let (guard, then) = code.split_once(" { let w = witness(").unwrap();
    assert!(!guard.contains("witness("), "{code}");
    assert!(!then.contains("witness("), "{code}");
    assert!(then.contains("narrow(w + w)"), "{code}");
}

#[test]
fn a_choose_the_false_condition_evaluated_is_bound_in_the_else() {
    let code = function("step_else");
    assert!(
        code.contains("} else { let w = witness((0..=3).find("),
        "{code}"
    );
    assert!(code.contains("narrow(w)"), "{code}");
    assert!(code.contains("narrow(w + 1)"), "{code}");
    assert_eq!(code.matches("witness((0..=3).find(").count(), 2, "{code}");
}

#[test]
fn a_choose_the_true_condition_evaluated_is_bound_in_the_then() {
    let code = function("step_met");
    assert!(
        code.contains(">= 1) { let w = witness((0..=3).find("),
        "{code}"
    );
    assert_eq!(code.matches("witness((0..=3).find(").count(), 2, "{code}");
}

#[test]
fn a_choose_around_a_case_is_bound_in_each_arm() {
    let arm = function("pick_tagged");
    assert!(arm.contains("let w = witness("), "{arm}");
    assert!(arm.contains("; w + w"), "{arm}");
    let rest = function("pick");
    assert!(rest.contains("_ => { let w = witness("), "{rest}");
    assert!(rest.contains("; w * w }"), "{rest}");
}

#[test]
fn a_choose_no_branch_evaluates_twice_is_inlined() {
    let code = function("step_split");
    assert!(!code.contains("let w"), "{code}");
    assert_eq!(code.matches("witness((0..=3).find(").count(), 2, "{code}");
}

#[test]
fn each_old_value_of_one_except_has_a_name_of_its_own() {
    let code = function("step_olds");
    assert!(code.contains("let old = i32::from(r.n);"), "{code}");
    assert!(code.contains("let old_2 = i32::from(r.v);"), "{code}");
    // An update at a key reads the old value in a block of its own.
    let keyed = printed("Keyed");
    assert_eq!(keyed.matches("let old = ").count(), 2, "{keyed}");
}

#[test]
fn a_local_takes_no_name_of_a_called_function_or_a_keyword() {
    let code = function("step_hide");
    assert!(
        code.contains(&format!(
            "    let quiet_value = {A}; let type_value = i32::from(s.n) * 2; quiet("
        )),
        "{code}"
    );
}

#[test]
fn a_string_whose_enum_the_use_fixes_is_inlined() {
    let code = function("step_mode");
    assert!(!code.contains("let b"), "{code}");
    assert_eq!(code.matches("Mode::Busy").count(), 2, "{code}");
}

/// The code of the definition `name` printed on its own, with an integer parameter in `0..=3`.
fn printed(name: &str) -> String {
    let mut printer = Printer::new(model(), TypeTable::read(model()).unwrap()).unwrap();
    let int = RustType::Int(IntRange::new(0, 3));
    let (function, _) = printer.print_definition(name, &[int]).unwrap();
    let f = printer.functions().iter().find(|f| f.name() == function);
    f.unwrap().code().to_owned()
}

#[test]
fn the_in_body_is_found_past_comments_and_parentheses() {
    let code = printed("Shapes");
    assert!(
        code.contains("    let u = k + 1; (u + (u * 2)) * (u + u)\n"),
        "{code}"
    );
}

#[test]
fn a_definition_only_a_later_bound_one_reads_is_printed_in_its_value() {
    let code = printed("Chain");
    assert!(
        code.contains("    let b1 = (k + 1) * 2; b1 + b1\n"),
        "{code}"
    );
}

#[test]
fn a_set_literal_is_bound_and_literal_arithmetic_is_inlined() {
    let code = printed("Unbound");
    assert!(
        code.contains("let t = bit(k.rem_euclid(4)); (t | t) == bit((1 + 2) + (1 + 2))"),
        "{code}"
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

/// `tla-rs`'s value of `Expected`: per node and event, the outcome as the driver prints it.
fn expected() -> Vec<String> {
    let def = model().module().definition("Expected").unwrap();
    let table = model().eval_definition(def).unwrap();
    let line = |row: &Value| {
        let parts = func_values(row);
        let q: i64 = parts[0]
            .elements()
            .unwrap()
            .iter()
            .map(|v| 1_i64 << v.as_int().unwrap())
            .sum();
        format!(
            "{q} {} {} {} {}",
            parts[1].as_int().unwrap(),
            parts[2].as_int().unwrap(),
            parts[3].as_bool().unwrap(),
            parts[4].as_bool().unwrap()
        )
    };
    func_values(&table).iter().map(line).collect()
}

/// Per node `m + 16 * n`, made by an Add for each element of `m` and a Count of `n`, the
/// outcome of every other event, in the order `4 * tag + l`.
const DRIVER: &str = r#"
use lets::{init_node, step, Event, Message, Mode};
fn event(j: usize) -> Event {
    let l = [0, 1, 2, 3][j % 4];
    let m = match j / 4 {
        0 => Message::once(l).unwrap(),
        1 => Message::twice(l).unwrap(),
        2 => Message::branch(l).unwrap(),
        3 => Message::guard(l).unwrap(),
        4 => Message::quant(l).unwrap(),
        5 => Message::nested(l).unwrap(),
        6 => Message::pair(l).unwrap(),
        7 => Message::closure(l).unwrap(),
        8 => Message::param(l).unwrap(),
        9 => Message::witness(l).unwrap(),
        10 => Message::hide(l).unwrap(),
        11 => Message::mode(l).unwrap(),
        12 => Message::fn_value(l).unwrap(),
        13 => Message::lazy(l).unwrap(),
        14 => Message::chain(l).unwrap(),
        15 => Message::sets(l).unwrap(),
        16 => Message::lit(l).unwrap(),
        17 => Message::over(l).unwrap(),
        18 => Message::nest(l).unwrap(),
        19 => Message::place(l).unwrap(),
        20 => Message::else_value(l).unwrap(),
        21 => Message::split(l).unwrap(),
        22 => Message::olds(l).unwrap(),
        23 => Message::met(l).unwrap(),
        24 => Message::tagged(l).unwrap(),
        _ => Message::other(l).unwrap(),
    };
    Event::from(m)
}
fn main() {
    for i in 0..64_usize {
        let mut s = init_node(0);
        for p in 0..4 {
            if (i % 16 >> p) & 1 == 1 {
                s = step(s, Event::from(Message::add([0, 1, 2, 3][p]).unwrap())).node();
            }
        }
        s = step(s, Event::from(Message::count([0, 1, 2, 3][i / 16]).unwrap())).node();
        for j in 0..104 {
            let o = step(s, event(j));
            let n = o.node();
            let busy = n.mode() == Mode::Busy;
            println!("{} {} {} {} {}", n.q(), n.n(), n.v(), busy, o.out().is_some());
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

#[test]
fn step_computes_what_tla_rs_computes_for_every_node_and_event() {
    let dir = scratch("lets_driver");
    let provenance = Provenance::new("t", "Lets.tla", "c", true, "", "gen");
    let _report = CrateWriter::new(&dir)
        .write(&generated().crate_files("lets"), &provenance)
        .unwrap();
    // Debug assertions on: a helper's fallback that runs fails the run.
    let debug = ["-C", "debug-assertions=on", "-C", "opt-level=0"];
    let lib = [
        "--edition",
        "2021",
        "--crate-type",
        "rlib",
        "--crate-name",
        "lets",
        "-D",
        "warnings",
    ];
    rustc(&dir, &[&lib[..], &debug[..], &["src/lib.rs"]].concat());
    std::fs::write(dir.join("main.rs"), DRIVER).unwrap();
    let main = [
        "--edition",
        "2021",
        "--extern",
        "lets=liblets.rlib",
        "-L",
        ".",
        "main.rs",
    ];
    rustc(&dir, &[&main[..], &debug[..]].concat());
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
    assert_eq!(want.len(), 64 * 104);
    assert_eq!(lines, want);
}
