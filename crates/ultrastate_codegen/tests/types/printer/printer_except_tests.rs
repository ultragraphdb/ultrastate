// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The EXCEPT fixture: `[q EXCEPT ![i] = x]` on a sequence, on a sequence inside a sequence or
//! a record, and on a function inside a sequence; sequences of sequences and of functions;
//! operators whose sequence literals the sequence their call expects types, and functions built
//! in `LET` definitions. `Step` is checked against `tla-rs` for every node and event of the
//! bounds, in a debug build. The process holds its model.
#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use ultrastate_codegen::{CrateWriter, GeneratedCrate, Generator, Provenance};
use ultrastate_tla::{ObligationSettings, Obligations, TlaModel};

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&fixture("SeqExcept.cfg")).unwrap())
}

fn generated() -> &'static GeneratedCrate {
    static CRATE: OnceLock<GeneratedCrate> = OnceLock::new();
    CRATE.get_or_init(|| Generator::new(model(), false).generate().unwrap())
}

/// The code of the function `name`.
fn function(name: &str) -> String {
    let f = generated().functions().iter().find(|f| f.name() == name);
    f.unwrap_or_else(|| panic!("no function {name}"))
        .code()
        .to_owned()
}

/// The code of the type `name`.
fn type_code(name: &str) -> String {
    let t = generated().types().iter().find(|t| t.name() == name);
    t.unwrap_or_else(|| panic!("no type {name}"))
        .def()
        .to_owned()
}

#[test]
fn the_obligations_hold() {
    let obligations = Obligations::new(model(), ObligationSettings::new()).unwrap();
    assert_eq!(obligations.check().unwrap().arms().len(), 11);
}

#[test]
fn an_item_is_updated_through_item_mut() {
    let code = function("step_set_q");
    assert!(
        code.contains("if let Some(slot) = r.q.item_mut(i32::from(e_i)) {"),
        "{code}"
    );
    let deep = function("step_deep");
    assert!(
        deep.contains("if let Some(slot) = r.w.item_mut(i32::from(e_i)) {"),
        "{deep}"
    );
    assert!(
        deep.contains("if let Some(slot_2) = slot.item_mut(1) {"),
        "{deep}"
    );
    let rec = function("step_rec");
    assert!(rec.contains("r.r.q.item_mut(i32::from(e_i))"), "{rec}");
}

#[test]
fn an_entry_of_a_function_inside_a_sequence_is_updated_through_at_mut() {
    let code = function("step_fun");
    assert!(
        code.contains("if let Some(slot_2) = at_mut(&mut *slot, "),
        "{code}"
    );
}

#[test]
fn at_mut_asserts_its_key_before_its_fallback() {
    let (_, code) = generated()
        .helpers()
        .iter()
        .find(|(n, _)| n == "at_mut")
        .unwrap();
    let assert = code
        .find("debug_assert!(found.is_some(), \"a key in the function's domain (T3)\");")
        .unwrap();
    assert!(
        assert < code.find("found.and_then(|k| a.get_mut(k))").unwrap(),
        "{code}"
    );
}

#[test]
fn item_mut_asserts_its_index_before_its_fallback() {
    let code = type_code("IntSeq2");
    let at = code.find("pub(crate) fn item_mut(").unwrap();
    let body = &code[at..];
    let body = &body[..body.find("\n    }").unwrap()];
    assert!(
        body.contains("debug_assert!(found.is_some(), \"an index in 1..=Len(q) (T3)\");"),
        "{body}"
    );
}

#[test]
fn sequences_of_sequences_and_of_functions_fill_with_their_element() {
    assert!(type_code("IntSeq1Seq2").contains("const FILL: IntSeq1 = IntSeq1::EMPTY;"));
    assert!(type_code("IntArray2Seq1").contains("const FILL: [Int; 2] = [0; 2];"));
}

/// Whether the crate has a function `name`.
fn has_function(name: &str) -> bool {
    generated().functions().iter().any(|f| f.name() == name)
}

#[test]
fn an_operator_is_printed_for_the_sequence_its_call_expects() {
    let pair = function("pair_int_seq2");
    assert!(
        pair.contains(
            "/// From `Pair` (SeqExcept.tla:22), as `IntSeq2`.\nfn pair_int_seq2(a: i32, b: i32) \
             -> IntSeq2 {\n    IntSeq2::EMPTY.push(a).push(b)\n}"
        ),
        "{pair}"
    );
    // Q's branches take the struct Q is printed for, and so does the Pair it calls.
    let q = function("q_int_seq2");
    assert!(q.contains("IntSeq2::EMPTY.push(n - 1)"), "{q}");
    assert!(q.contains("pair_int_seq2((n - 3).rem_euclid(2), "), "{q}");
    // A literal's items take its element type: W calls One for IntSeq1.
    let w = function("w_int_seq1_seq2");
    assert!(
        w.contains("IntSeq1Seq2::EMPTY.push(one_int_seq1(n - 1))"),
        "{w}"
    );
    let load = function("step_load");
    assert!(
        load.contains("r.q = q_int_seq2(i32::from(e_n).rem_euclid(7));"),
        "{load}"
    );
    assert!(
        load.contains("q: one_int_seq1(i32::from(e_n).div_euclid(455)) }"),
        "{load}"
    );
}

#[test]
fn each_sequence_an_operator_is_expected_as_has_a_function_of_its_own() {
    assert!(function("one_int_seq1").contains("fn one_int_seq1(n: i32) -> IntSeq1 {"));
    assert!(function("one_int_seq2").contains("fn one_int_seq2(n: i32) -> IntSeq2 {"));
    let read = function("step_read");
    assert!(
        read.contains(
            "one_int_seq2(s.w.item(1).item(1) + 1).concat(single_int_seq2(s.w.len() - 1))"
        ),
        "{read}"
    );
    let push = function("step_push");
    assert!(
        push.contains("old.push(one_int_seq1(i32::from(e_v) + 1))"),
        "{push}"
    );
    // Rec compares Single with <<>>, where no sequence struct is expected: Single is printed for
    // that too, before Read expects IntSeq2.
    assert!(function("single").contains("fn single(x: i32) -> Option<Int> {"));
    assert!(function("single_int_seq2").contains("fn single_int_seq2(x: i32) -> IntSeq2 {"));
    assert!(function("step_rec").contains("(single(i32::from(e_i)) != None)"));
    // No call prints these operators without an expected sequence.
    for plain in ["one", "pair", "q", "w"] {
        assert!(!has_function(plain), "{plain}");
    }
}

#[test]
fn an_operator_whose_result_is_the_expected_sequence_keeps_one_function() {
    assert!(function("rest").contains("fn rest(q: IntSeq1) -> IntSeq1 {\n    q.tail()\n}"));
    assert!(!has_function("rest_int_seq1"));
    assert!(function("step_inner").contains("rest(old)"));
    assert!(function("step_read").contains("rest(s.r.q)"));
}

#[test]
fn an_operator_compared_with_a_sequence_takes_its_struct() {
    let both = function("step_both");
    assert!(
        both.contains("(s.q != pair_int_seq2(s.q.item(2), s.q.item(1)))"),
        "{both}"
    );
}

#[test]
fn a_function_built_in_a_let_definition_is_printed_where_it_is_used() {
    // G, used twice and once whenever the IN body is evaluated, is bound once.
    let push = function("step_push");
    assert!(
        push.contains(".map(|x| narrow((x + i32::from(e_v)).rem_euclid(2)));"),
        "{push}"
    );
    assert!(
        push.contains("fn step_push(s: Node, e_i: Int, e_v: Int) -> NodeOut {\n    let g = DOM_"),
        "{push}"
    );
    assert!(
        push.contains("i32::from(at(&g, i32::from(e_i).rem_euclid(2))) == 1"),
        "{push}"
    );
    assert!(push.contains("IntArray2Seq1::EMPTY.push(g)"), "{push}");
    // F, with a parameter, is inlined with its argument bound.
    let load = function("step_load");
    assert!(
        load.contains("IntArray2Seq1::EMPTY.push({ let k = m - 1; DOM_"),
        "{load}"
    );
    // Ix, a sequence, takes the struct of the field it is assigned to.
    let read = function("step_read");
    assert!(
        read.contains("IntSeq2::from_fn(s.w.len(), |k| s.w.item(k).len())"),
        "{read}"
    );
}

#[test]
fn a_sequence_built_in_a_let_definition_takes_the_struct_it_is_compared_with() {
    let read = function("step_read");
    assert!(
        read.contains("(s.q != IntSeq2::from_fn(2, |k| (k + i32::from(e_i)).rem_euclid(2)))"),
        "{read}"
    );
    // Printing Pr as a function over 1..2 fails, and the domain constant it registered is
    // dropped: the domains are the node's and those of F and G.
    let domains: Vec<&str> = generated()
        .constants()
        .iter()
        .map(|(name, _)| name.as_str())
        .filter(|name| name.starts_with("DOM"))
        .collect();
    assert_eq!(domains, ["DOM", "DOM_2", "DOM_3"]);
}

/// `tla-rs`'s value of `Expected`: per node and event, the outcome as `tla-rs` prints it.
fn expected() -> Vec<String> {
    let def = model().module().definition("Expected").unwrap();
    let table = model().eval_definition(def).unwrap();
    let table = table.materialize().unwrap();
    let tla_tools_value::Value::Func(func) = &table else {
        panic!("{table} is not a function")
    };
    func.values.iter().map(ToString::to_string).collect()
}

/// Every node Load makes, and the outcome of every edit event, printed as `tla-rs` prints a
/// tuple.
const DRIVER: &str = r#"
use se::{init_node, step, Event};
fn t(items: Vec<String>) -> String {
    format!("<<{}>>", items.join(", "))
}
fn ints(items: impl Iterator<Item = i32>) -> String {
    t(items.map(|x| x.to_string()).collect())
}
fn event(j: usize) -> Event {
    let i = i32::try_from(j % 3).unwrap();
    let v = i32::try_from(j / 3 % 2).unwrap();
    match j / 6 {
        0 => Event::set_q(i, v).unwrap(),
        1 => Event::add_q(i, v).unwrap(),
        2 => Event::both(i, v).unwrap(),
        3 => Event::deep(i, v).unwrap(),
        4 => Event::inner(i, v).unwrap(),
        5 => Event::fun(i, v).unwrap(),
        6 => Event::rec(i, v).unwrap(),
        7 => Event::push(i, v).unwrap(),
        _ => Event::read(i, v).unwrap(),
    }
}
fn main() {
    for k in 0..1365 {
        let s = step(init_node(0), Event::load(k).unwrap()).node();
        for j in 0..54 {
            let n = step(s, event(j)).node();
            let w = t(n.w().iter().map(|x| ints(x.iter())).collect());
            let a = t(n.a().iter().map(|f| ints(f.iter().map(|&x| i32::from(x)))).collect());
            println!("{}", t(vec![ints(n.q().iter()), w, a, ints(n.r().q().iter())]));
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

#[test]
fn step_computes_what_tla_rs_computes_for_every_node_and_event() {
    let dir = scratch("except_driver");
    let provenance = Provenance::new("t", "SeqExcept.tla", "c", true, "", "gen");
    let _report = CrateWriter::new(&dir)
        .write(&generated().crate_files("se"), &provenance)
        .unwrap();
    // Debug assertions on: a helper's fallback that runs fails the run.
    let debug = ["-C", "debug-assertions=on", "-C", "opt-level=0"];
    let lib = [
        "--edition",
        "2021",
        "--crate-type",
        "rlib",
        "--crate-name",
        "se",
        "-D",
        "warnings",
    ];
    rustc(&dir, &[&lib[..], &debug[..], &["src/lib.rs"]].concat());
    std::fs::write(dir.join("main.rs"), DRIVER).unwrap();
    let main = [
        "--edition",
        "2021",
        "--extern",
        "se=libse.rlib",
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
    assert_eq!(want.len(), 1365 * 54);
    assert_eq!(lines, want);
}
