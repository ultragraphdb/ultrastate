// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The calls fixture: an operator called with integers outside those it was first printed for
//! shares its function where the code is equal; one called with another sequence struct has a
//! function of its own; an `IF` or `CASE` whose first branch alone fixes no type takes a later
//! branch's; a local named after an operator's function is renamed, even when the function is
//! printed after the local; an event sent as a message becomes one. `Step` is checked against
//! `tla-rs` for every node and event of the bounds, in a debug build. The process holds its
//! model.
#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use ultrastate_codegen::{
    CrateWriter, GeneratedCrate, Generator, IntRange, Printer, Provenance, RustType, TypeTable,
};
use ultrastate_tla::{ObligationSettings, Obligations, TlaModel};

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&fixture("Calls.cfg")).unwrap())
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

/// Whether the crate has a function `name`.
fn has_function(name: &str) -> bool {
    generated().functions().iter().any(|f| f.name() == name)
}

#[test]
fn the_obligations_hold() {
    let obligations = Obligations::new(model(), ObligationSettings::new()).unwrap();
    assert_eq!(obligations.check().unwrap().arms().len(), 10);
}

fn int(lo: i64, hi: i64) -> RustType {
    RustType::Int(IntRange::new(lo, hi))
}

#[test]
fn an_argument_outside_the_first_range_takes_an_instance_of_its_own_range() {
    let mut printer = Printer::new(model(), TypeTable::read(model()).unwrap()).unwrap();
    // Sq(x) == x * x - x, for 0..3 widened to the model's integers, 0..20.
    let first = printer.print_definition("Sq", &[int(0, 3)]).unwrap();
    assert_eq!(first, ("sq".to_owned(), int(-20, 400)));
    let wide = printer.print_definition("Sq", &[int(100, 3100)]).unwrap();
    assert_eq!(wide, ("sq".to_owned(), int(-3100, 9_610_000)));
    // An argument inside the first instance's range takes the first instance.
    let inside = printer.print_definition("Sq", &[int(5, 9)]).unwrap();
    assert_eq!(inside, first);
    // Both instances print the same code: one function.
    let names: Vec<&str> = printer.functions().iter().map(|f| f.name()).collect();
    assert_eq!(names, ["sq"]);
}

#[test]
fn instances_of_equal_code_share_one_function() {
    let wide = function("step_wide");
    assert!(
        wide.contains("(sq(i32::from(e_l)) + sq((i32::from(e_l) * 1000) + 100)).rem_euclid(8)"),
        "{wide}"
    );
    let count = function("step_count");
    assert!(
        count.contains("count(i32::from(e_l)) + count(i32::from(e_l) + 30)) + count("),
        "{count}"
    );
    for absent in ["sq_2", "count_2", "count_3"] {
        assert!(!has_function(absent), "{absent}");
    }
    // Count(e.l + 40) sets bits up to 43: the bitset type holds them.
    assert_eq!(generated().set_type(), "u64");
}

#[test]
fn an_argument_of_another_sequence_struct_takes_a_function_of_its_own() {
    assert!(function("len1").contains("fn len1(q: IntSeq2) -> i32 {\n    q.len() + 1\n}"));
    assert!(function("len1_2").contains(
        "/// From `Len1` (Calls.tla:24).\nfn len1_2(q: IntSeq1) -> i32 {\n    q.len() + 1\n}"
    ));
    let lens = function("step_lens");
    assert!(lens.contains("narrow(len1(s.q) + len1_2(s.r))"), "{lens}");
}

#[test]
fn an_if_whose_then_alone_fixes_no_type_takes_the_type_of_its_else() {
    let pick = function("pick");
    assert!(
        pick.contains("fn pick(q: IntSeq2, l: i32) -> IntSeq2 {"),
        "{pick}"
    );
    assert!(pick.contains("IntSeq2::EMPTY.push(l).push(l)"), "{pick}");
    // The ELSE is itself an IF whose THEN, <<>>, takes the type of its own ELSE.
    assert!(
        pick.contains("else { if l == 2 { IntSeq2::EMPTY } else { q } }"),
        "{pick}"
    );
    let inline = function("step_else");
    assert!(
        inline.contains("IntSeq2::EMPTY.push(i32::from(e_l)).push(i32::from(e_l))"),
        "{inline}"
    );
}

#[test]
fn a_case_whose_first_arm_alone_fixes_no_type_takes_the_type_of_a_later_arm() {
    let arm = function("mk_arm");
    assert!(
        arm.contains(
            "fn mk_arm(m_l: Int) -> IntSeq2 {\n    IntSeq2::EMPTY.push(i32::from(m_l)).push(i32::from(m_l))\n}"
        ),
        "{arm}"
    );
    assert!(function("mk").contains("_ => q,"));
    let inner = function("mk2");
    assert!(
        inner.contains(
            "Event(EventCase::Arm { l: m_l }) => IntSeq2::EMPTY.push(i32::from(m_l)).push(1),"
        ),
        "{inner}"
    );
}

#[test]
fn a_local_takes_no_name_of_an_instance_function_it_would_hide() {
    let name = function("step_name");
    // Pair's function for IntSeq2 is printed after the bound variable is named.
    assert!(
        name.contains(
            "(0..=3).any(|pair_int_seq2_value| s.q == pair_int_seq2(pair_int_seq2_value, \
             i32::from(e_l)))"
        ),
        "{name}"
    );
    assert!(
        name.contains("(0..=1).any(|len1_2_value| (len1_2(s.r) + len1_2_value) == i32::from(e_l))"),
        "{name}"
    );
    // In an operator's body as in an arm's.
    assert!(function("has").contains(
        "fn has(q: IntSeq2, l: i32) -> bool {\n    (0..=3).any(|pair_int_seq2_value| q == \
         pair_int_seq2(pair_int_seq2_value, l))\n}"
    ));
}

#[test]
fn a_definition_with_a_parameter_whose_calls_expect_different_types_is_inlined() {
    let code = function("step_want");
    assert!(!code.contains("move |"), "{code}");
    assert!(
        code.contains("r_value.q = { let x = i32::from(e_l); IntSeq2::EMPTY.push(x) };"),
        "{code}"
    );
    assert!(
        code.contains("r_value.r = IntSeq1::EMPTY.push(1);"),
        "{code}"
    );
}

#[test]
fn an_event_an_arm_matched_is_sent_as_the_message_of_its_variant() {
    let code = function("step_nop");
    assert!(code.contains("fn step_nop(s: Node) -> NodeOut {"), "{code}");
    assert!(
        code.contains("out: MessageSeq1::EMPTY.push(Message(MessageCase::Nop))"),
        "{code}"
    );
}

#[test]
fn an_event_an_operator_sends_is_narrowed_to_a_message() {
    assert!(function("send").contains(
        "fn send(s: Node, m: Event) -> NodeOut {\n    NodeOut { node: s, out: \
         MessageSeq1::EMPTY.push(Message::of_event(m)) }\n}"
    ));
    // A message passed to Send takes an instance of its own, which sends it as it is.
    assert!(function("send_2").contains("fn send_2(s: Node, m: Message) -> NodeOut {"));
    assert!(function("send_2").contains("out: MessageSeq1::EMPTY.push(m) }"));
    let step_echo = function("step_echo");
    assert!(step_echo.contains("if i32::from(e_l) > 1 { send(s, e) } else { send_2("));
    let message = generated().types().iter().find(|t| t.name() == "Message");
    let impls = message.unwrap().impls();
    let narrow = impls.iter().find(|(suffix, _)| suffix == "narrow").unwrap();
    assert_eq!(
        narrow.1,
        "impl Message {\n    /// `x` as the `Message` of its tag. A context that expects a `Message` \
         receives one by T3, so\n    /// the fallback is never taken.\n    pub(crate) fn \
         of_event(x: Event) -> Self {\n        let found = match x {\n            \
         Event(EventCase::Nop) => Some(Message(MessageCase::Nop)),\n            \
         Event(EventCase::Echo { l }) => Some(Message(MessageCase::Echo { l })),\n            \
         _ => None,\n        };\n        debug_assert!(found.is_some(), \"a value of Message \
         (T3)\");\n        found.unwrap_or(Message(MessageCase::Nop))\n    }\n}\n"
    );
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

/// Every node Load makes, and the outcome of every other event, the message sent included,
/// printed as `tla-rs` prints a tuple.
const DRIVER: &str = r#"
use calls::{init_node, step, Event, MessageCase};
fn t(items: Vec<String>) -> String {
    format!("<<{}>>", items.join(", "))
}
fn ints(items: impl Iterator<Item = i32>) -> String {
    t(items.map(|x| x.to_string()).collect())
}
fn int(x: usize) -> i32 {
    i32::try_from(x).unwrap()
}
fn event(j: usize) -> Event {
    let l = int(j % 4);
    match j / 4 {
        0 => Event::wide(l).unwrap(),
        1 => Event::count(l).unwrap(),
        2 => Event::lens(l).unwrap(),
        3 => Event::else_value(l).unwrap(),
        4 => Event::arm(l).unwrap(),
        5 => Event::name(l).unwrap(),
        6 => Event::want(l).unwrap(),
        7 => Event::echo(l).unwrap(),
        _ => Event::nop(),
    }
}
fn main() {
    for i in 0..840 {
        let load = Event::load(int(i % 21), int(i / 21 % 5), int(i / 105)).unwrap();
        let s = step(init_node(0), load).node();
        for j in 0..33 {
            let o = step(s, event(j));
            let n = o.node();
            let parts = vec![
                ints(n.q().iter()),
                ints(n.r().iter()),
                n.v().to_string(),
                o.out().len().to_string(),
                match o.out().iter().next().map(|m| m.case()) {
                    None => -1,
                    Some(MessageCase::Nop) => 9,
                    Some(MessageCase::Echo { l }) => i32::from(l),
                }
                .to_string(),
            ];
            println!("{}", t(parts));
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
    let dir = scratch("calls_driver");
    let provenance = Provenance::new("t", "Calls.tla", "c", true, "", "gen");
    let _report = CrateWriter::new(&dir)
        .write(&generated().crate_files("calls"), &provenance)
        .unwrap();
    // Debug assertions on: a helper's fallback that runs fails the run.
    let debug = ["-C", "debug-assertions=on", "-C", "opt-level=0"];
    let lib = [
        "--edition",
        "2021",
        "--crate-type",
        "rlib",
        "--crate-name",
        "calls",
        "-D",
        "warnings",
    ];
    rustc(&dir, &[&lib[..], &debug[..], &["src/lib.rs"]].concat());
    std::fs::write(dir.join("main.rs"), DRIVER).unwrap();
    let main = [
        "--edition",
        "2021",
        "--extern",
        "calls=libcalls.rlib",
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
    assert_eq!(want.len(), 840 * 33);
    assert_eq!(lines, want);
}
