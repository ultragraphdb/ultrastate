// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The sequences fixture: `BSeq(S, n)` as a struct of a length and `n` items, for a field of the
//! node and for the outbox. `Step` is checked against `tla-rs` for every node and event of the
//! bounds, in a debug build. The process holds its model.
#![cfg(test)]

#[expect(
    dead_code,
    reason = "the fillers are checked for what the crate holds, not for what it lacks"
)]
#[path = "../../utils_tests/code_text.rs"]
mod code_text;
#[path = "../../utils_tests/spec_scratch.rs"]
mod spec_scratch;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use code_text::assert_code_contains;
use spec_scratch::{scratch, spec_scratch};
use tla_tools_value::Value;
use ultrastate_codegen::{CrateWriter, GeneratedCrate, Generator, Provenance};
use ultrastate_tla::{ObligationSettings, Obligations, TlaModel};

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&fixture("Seqs.cfg")).unwrap())
}

fn generated() -> &'static GeneratedCrate {
    static CRATE: OnceLock<GeneratedCrate> = OnceLock::new();
    CRATE.get_or_init(|| Generator::new(model(), false).generate().unwrap())
}

/// The code of the type `name`.
fn type_code(name: &str) -> String {
    let t = generated().types().iter().find(|t| t.name() == name);
    t.unwrap_or_else(|| panic!("no type {name}"))
        .def()
        .to_owned()
}

/// The code of the function `name`.
fn function(name: &str) -> String {
    let f = generated().functions().iter().find(|f| f.name() == name);
    f.unwrap_or_else(|| panic!("no function {name}"))
        .code()
        .to_owned()
}

#[test]
fn every_copy_of_the_library_module_is_the_canonical_one() {
    let canonical =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../ultrastate_tla/tla/BoundedSeq.tla");
    let canonical = std::fs::read_to_string(canonical).unwrap();
    for copy in ["lib/BoundedSeq.tla", "nodes/lib/BoundedSeq.tla"] {
        assert_eq!(
            std::fs::read_to_string(fixture(copy)).unwrap(),
            canonical,
            "{copy}"
        );
    }
}

#[test]
fn the_obligations_hold_so_no_fallback_is_reached() {
    let obligations = Obligations::new(model(), ObligationSettings::new()).unwrap();
    assert_eq!(obligations.capacity(), 3);
    assert_eq!(obligations.check().unwrap().arms().len(), 11);
}

#[test]
fn a_sequence_is_a_length_and_an_array_behind_getters() {
    let queue = type_code("IntSeq3");
    for part in [
        "pub struct IntSeq3 {",
        "    len: u8,",
        "    items: [Int; 3],",
        "const FILL: Int = 0;",
        "pub fn len(&self) -> i32",
        "pub fn is_empty(&self) -> bool",
        "pub fn get(&self, i: usize) -> Option<i32>",
        "pub fn iter(&self) -> impl Iterator<Item = i32> + '_",
        "pub(crate) fn item(self, i: i32) -> i32",
        "pub(crate) fn push(self, x: i32) -> Self",
        "*slot = narrow(x);",
        "pub(crate) fn tail(self) -> Self",
    ] {
        assert!(queue.contains(part), "{part}\n{queue}");
    }
    // The queue is never built from a function: from_fn is not printed.
    assert!(!queue.contains("from_fn"), "{queue}");
}

#[test]
fn every_fallback_carries_a_debug_assertion() {
    let queue = type_code("IntSeq3");
    for check in [
        "debug_assert!(found.is_some(), \"an index in 1..=Len(q) (T3)\");",
        "debug_assert!(slot.is_some(), \"a sequence within its capacity (T3)\");",
        "debug_assert!(self.len > 0, \"Tail of a nonempty sequence (T3)\");",
    ] {
        assert!(queue.contains(check), "{check}\n{queue}");
    }
}

#[test]
fn the_outbox_is_the_sequence_node_out_declares() {
    let outbox = type_code("MessageSeq3");
    assert!(
        outbox.contains("const FILL: Message = Message(MessageCase::Ping { to: 0, v: 0 });"),
        "{outbox}"
    );
    assert!(
        outbox.contains("pub(crate) fn from_fn(len: i32, f: impl Fn(i32) -> Message)"),
        "{outbox}"
    );
    assert!(type_code("NodeOut").contains("    out: MessageSeq3,"));
    assert!(
        function("step_broadcast")
            .contains("MessageSeq3::from_fn(3, |p| ping(p - 1, i32::from(e_v)))")
    );
    assert!(function("quiet").contains("out: MessageSeq3::EMPTY"));
}

#[test]
fn a_definition_whose_own_type_no_use_expects_is_inlined() {
    let ping = function("step_ping");
    assert!(!ping.contains("let one"), "{ping}");
}

#[test]
fn sequence_operators_print_as_the_structs_operations() {
    let swap = function("step_swap");
    assert!(
        swap.contains(
            "IntSeq3::EMPTY.push(old.item(2)).push(old.item(1)).concat(old.tail().tail())"
        ),
        "{swap}"
    );
    let same = function("step_same");
    assert!(
        same.contains("(s.q == IntSeq3::EMPTY.push(i32::from(e_v))) || (s.q == IntSeq3::EMPTY)"),
        "{same}"
    );
    assert!(function("step_push").contains("if s.q.len() < 3 {"));
}

/// The values of the function `value`, a tuple or another function, in ascending arguments.
fn items(value: &Value) -> Vec<Value> {
    let value = value.materialize().unwrap();
    if let Value::Func(func) = &value {
        return func.values.to_vec();
    }
    let Value::Tuple(items) = value else {
        panic!("{value} is not a function")
    };
    items.to_vec()
}

/// `tla-rs`'s value of `Expected`: per node and event, the outcome as the driver prints it.
fn expected() -> Vec<String> {
    let def = model().module().definition("Expected").unwrap();
    let table = model().eval_definition(def).unwrap();
    let ints =
        |value: &Value| -> Vec<i32> { items(value).iter().map(|v| v.as_int().unwrap()).collect() };
    let line = |row: &Value| {
        let parts = items(row);
        let out: Vec<(i32, i32)> = items(&parts[2])
            .iter()
            .map(|m| {
                let pair = ints(m);
                (pair[0], pair[1])
            })
            .collect();
        format!(
            "{:?} {} {:?}",
            ints(&parts[0]),
            parts[1].as_int().unwrap(),
            out
        )
    };
    items(&table).iter().map(line).collect()
}

/// Every node, as `m + 4 * n` (`last = m`, the `n`-th queue, the shortest first), made by a Push
/// per item and a Mark; the outcome of every event, local events first. Then two queues equal
/// by their items but built apart: they must be equal, hash alike and compare equal.
const DRIVER: &str = r#"
use std::hash::{DefaultHasher, Hash, Hasher};
use seqs::{init_node, step, Event, Message, MessageCase, Node};
fn v(x: usize) -> i32 { [0, 1, 2, 3][x] }
fn queue(n: usize) -> Vec<usize> {
    match n {
        0 => vec![],
        1..=4 => vec![n - 1],
        5..=20 => vec![(n - 5) % 4, (n - 5) / 4],
        _ => vec![(n - 21) % 4, (n - 21) / 4 % 4, (n - 21) / 16],
    }
}
fn node(i: usize) -> Node {
    let mut s = init_node(0);
    for x in queue(i / 4) {
        s = step(s, Event::push(v(x)).unwrap()).node();
    }
    step(s, Event::mark(v(i % 4)).unwrap()).node()
}
fn event(j: usize) -> Event {
    let x = v(j % 4);
    match j / 4 {
        0 => Event::push(x).unwrap(),
        1 => Event::pop(x).unwrap(),
        2 => Event::peek(x).unwrap(),
        3 => Event::swap(x).unwrap(),
        4 => Event::broadcast(x).unwrap(),
        5 => Event::echo(x).unwrap(),
        6 => Event::drain(x).unwrap(),
        7 => Event::fill(x).unwrap(),
        8 => Event::same(x).unwrap(),
        9 => Event::mark(x).unwrap(),
        k => Event::from(Message::ping(v(k - 10), x).unwrap()),
    }
}
fn hash(s: &Node) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}
fn main() {
    for i in 0..340 {
        let s = node(i);
        assert_eq!(s.q().len(), i32::try_from(queue(i / 4).len()).unwrap());
        assert_eq!(s.q().is_empty(), queue(i / 4).is_empty());
        for j in 0..52 {
            let o = step(s, event(j));
            let n = o.node();
            let q: Vec<i32> = n.q().iter().collect();
            assert_eq!(q.get(1).copied(), n.q().get(1));
            let out: Vec<(i32, i32)> = o.out().iter().map(|m| {
                let MessageCase::Ping { to, v } = m.case();
                (i32::from(to), i32::from(v))
            }).collect();
            println!("{:?} {} {:?}", q, n.last(), out);
        }
    }
    let push = |s: Node, x| step(s, Event::push(v(x)).unwrap()).node();
    let pop = |s: Node| step(s, Event::pop(v(0)).unwrap()).node();
    let mark = |s: Node| step(s, Event::mark(v(0)).unwrap()).node();
    let apart = mark(pop(push(push(push(init_node(0), 3), 1), 2)));
    let direct = mark(push(push(init_node(0), 1), 2));
    assert_eq!(apart, direct);
    assert_eq!(hash(&apart), hash(&direct));
    assert_eq!(apart.cmp(&direct), std::cmp::Ordering::Equal);
    let drained = step(push(init_node(0), 3), Event::drain(v(0)).unwrap()).node();
    assert_eq!(drained, init_node(0));
    assert_eq!(hash(&drained), hash(&init_node(0)));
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
    let dir = scratch("seqs_driver");
    let provenance = Provenance::new("t", "Seqs.tla", "c", true, "", "gen");
    let _report = CrateWriter::new(&dir)
        .write(&generated().crate_files("seqs"), &provenance)
        .unwrap();
    // Debug assertions on: a helper's fallback that runs fails the run.
    let debug = ["-C", "debug-assertions=on", "-C", "opt-level=0"];
    let lib = [
        "--edition",
        "2021",
        "--crate-type",
        "rlib",
        "--crate-name",
        "seqs",
        "-D",
        "warnings",
    ];
    rustc(&dir, &[&lib[..], &debug[..], &["src/lib.rs"]].concat());
    std::fs::write(dir.join("main.rs"), DRIVER).unwrap();
    let main = [
        "--edition",
        "2021",
        "--extern",
        "seqs=libseqs.rlib",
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
    assert_eq!(want.len(), 340 * 52);
    assert_eq!(lines, want);
}

/// Every element type's filler, in both layouts: each crate compiles without a warning.
#[test]
fn sequences_of_every_element_type_compile_in_both_layouts() {
    for (flags, name) in [
        (&[][..], "shapes"),
        (&["--multiple_out_files"][..], "shapes_multi"),
    ] {
        let (spec, dir) = spec_scratch(&format!("seq_{name}"), &fixture("nodes"));
        let cfg = spec.join("SeqShapes.cfg");
        let out = Command::new(env!("CARGO_BIN_EXE_gen"))
            .args(flags)
            .arg(format!("--folder_out_name={name}"))
            .args([&spec, &cfg, &dir])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lib = dir.join(name);
        let crate_name = [
            "--crate-name",
            name,
            "--crate-type",
            "rlib",
            "--edition",
            "2021",
        ];
        let checks = ["-D", "warnings", "-C", "debug-assertions=on", "src/lib.rs"];
        rustc(&lib, &[&crate_name[..], &checks[..]].concat());
        if flags.is_empty() {
            let text = std::fs::read_to_string(lib.join("src/lib.rs")).unwrap();
            for fill in [
                "const FILL: bool = false;",
                "const FILL: Set = 0;",
                "const FILL: Level = Level::Lo;",
                "const FILL: Rec = Rec {\n        f: [false; 2],\n        t: IntSeq1::EMPTY,\n        n: 0,\n    };",
                "const FILL: Message = Message(MessageCase::Put { l: 0 });",
                "const FILL: [Int; 2] = [0; 2];",
                "const FILL: IntSeq2 = IntSeq2::EMPTY;",
                "pub struct IntArray2Seq2 {",
                "pub struct IntSeq2Seq2 {",
            ] {
                assert_code_contains(&text, fill);
            }
            // Only the filler of Rec names IntSeq1, whose EMPTY it prints.
            assert_code_contains(&text, "pub(crate) const EMPTY: Self");
            assert_eq!(text.matches("IntSeq1::").count(), 1, "{text}");
            // The filler of IntSeq2Seq2 names IntSeq2's EMPTY, which nothing else builds.
            assert_eq!(text.matches("IntSeq2::EMPTY").count(), 2, "{text}");
        }
    }
}
