// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Crates generated with `--sizes`: the table at the sizes of a program, driven at its bounds, the
//! table at the model's own sizes, held to `tla-rs` by its check crate, and what the option
//! refuses. A process of its own: it builds the workspace outside the repository's, once.
#![cfg(test)]

#[path = "../../utils_tests/capped.rs"]
mod capped;
#[expect(dead_code, reason = "this target builds the resized crates alone")]
#[path = "../../utils_tests/check_workspace.rs"]
mod check_workspace;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use capped::capped;
use check_workspace::{
    build, check, cluster_fixtures, line, number, repo, scratch, spec_scratch, succeeded, target,
    write_workspace,
};

/// The folder of the machine fixtures.
fn machines() -> PathBuf {
    repo().join("crates/ultrastate_codegen/tests/fixtures/machines")
}

/// The run of `gen --unsigned` with `flags` that writes the crate `name` of the configuration
/// `config` in the folder `spec` into `out`, and its peak memory in MB.
fn run(spec: &Path, out: &Path, config: &str, name: &str, flags: &[&str]) -> (Output, u64) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_gen"));
    let command = command
        .arg("--unsigned")
        .args(flags)
        .arg(format!("--folder_out_name={name}"))
        .arg(spec)
        .arg(spec.join(config))
        .arg(out);
    capped(command)
}

/// The flag that names the file `name` of the folder `spec` as the sizes.
fn sizes(spec: &Path, name: &str) -> String {
    format!("--sizes={}", spec.join(name).display())
}

/// Drives the table at the bounds of its sizes: the last slot, and the last time but one.
const DRIVE: &str = "
use table::{init_node, step, Event, MAX_SLOTS, MAX_TIME, Message, Node};

fn sent(s: Node, e: Option<Event>) -> (Node, Option<Message>) {
    let out = step(s, e.expect(\"an event of the domain\"));
    (out.node(), out.out())
}

fn drive() {
    let last = MAX_SLOTS - 1;
    let (s, _) = sent(init_node(), Event::open(MAX_SLOTS));
    assert_eq!(s.size(), 65_536);
    let (s, none) = sent(s, Event::next_due(MAX_TIME));
    assert_eq!(none, None);
    let (s, _) = sent(s, Event::set(last, MAX_TIME - 1));
    let (s, due) = sent(s, Event::next_due(MAX_TIME));
    assert_eq!(due, Message::due(last));
    let (s, _) = sent(s, Event::clear(last));
    let (_, none) = sent(s, Event::next_due(MAX_TIME));
    assert_eq!(none, None);
    assert!(Event::set(MAX_SLOTS, 0).is_none());
    assert_eq!(size_of_val(&s.at()), 65_536 * 8);
    println!(\"{MAX_SLOTS} {MAX_TIME}\");
}

fn main() {
    let thread = std::thread::Builder::new().stack_size(64 << 20).spawn(drive);
    thread.expect(\"a thread\").join().expect(\"a drive that ends\");
}
";

/// The workspace of `table`, at the sizes of `TableProduction.cfg`, `table_model`, at the
/// model's own, with its check crate, and `drive`, the program [`DRIVE`].
fn workspace() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let (spec, dir) = spec_scratch("check_sizes", &machines());
        let production = sizes(&spec, "TableProduction.cfg");
        let (output, peak) = run(&spec, &dir, "Table.cfg", "table", &[&production]);
        succeeded(&output, "gen");
        assert!(peak < 200, "{peak} MB");
        let own = sizes(&spec, "Table.cfg");
        let flags = [own.as_str(), "--check_crate"];
        succeeded(
            &run(&spec, &dir, "Table.cfg", "table_model", &flags).0,
            "gen",
        );
        std::fs::create_dir_all(dir.join("drive/src")).unwrap();
        std::fs::write(dir.join("drive/src/main.rs"), DRIVE).unwrap();
        let manifest = "[package]\nname = \"drive\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
                        [dependencies]\ntable = { path = \"../table\" }\n";
        std::fs::write(dir.join("drive/Cargo.toml"), manifest).unwrap();
        write_workspace(&dir, &["table", "table_model", "drive"]);
        build(&dir);
        dir
    })
}

/// The code of the crate `name`.
fn code(name: &str) -> String {
    std::fs::read_to_string(workspace().join(name).join("src/lib.rs")).unwrap()
}

#[test]
fn the_production_core_holds_its_sizes_and_lists_none() {
    let text = code("table");
    for part in [
        "// Model:      MaxSlots = 3, MaxTime = 3\n",
        "// Sizes:      MaxSlots = 65536, MaxTime = 9223372036854775807\n",
        "pub const MAX_SLOTS: i64 = 65536;",
        "pub const SLOT: core::ops::RangeInclusive<i64> = 0..=65535;",
        "pub type Int = u64;",
        "at: [Int; 65536],",
        "at: core::array::from_fn(|_| narrow(MAX_TIME)),",
        "It leaves out the index of `Message`",
        "It leaves out the list of the values of `LocalEvent`, which a size changes: it reads the \
         constant MaxSlots at Table.tla:",
    ] {
        let words = |code: &str| code.split_whitespace().collect::<Vec<_>>().join(" ");
        let plain = words(&text.replace("//! ", ""));
        assert!(plain.contains(&words(part)), "{part}\n{text}");
    }
    assert!(!text.contains("pub const COUNT"), "{text}");
}

#[test]
fn the_production_core_steps_at_its_bounds() {
    let _dir = workspace();
    let output = Command::new(target().join("debug/drive")).output().unwrap();
    succeeded(&output, "drive");
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(printed, "65536 9223372036854775807\n");
}

/// The core at the model's own sizes prints as the one at the program's, and holds the model.
#[test]
fn the_core_at_the_models_own_sizes_agrees_with_tla_rs() {
    let text = code("table_model");
    let slots = "pub const SLOT: core::ops::RangeInclusive<i64> = 0..=2;";
    assert!(text.contains(slots), "{text}");
    for mode in ["alpha", "steps", "edges", "obligation_steps"] {
        let output = check("table_model", &[mode, "--threads=2"]);
        let printed = String::from_utf8(output.stdout).unwrap();
        assert_eq!(line(&printed, "verdict"), "pass", "{printed}");
        if mode == "edges" {
            assert_eq!(number(&printed, "states"), 422);
        }
    }
}

/// What `gen` says of the table with each of `edits` made to its module, at the sizes of the
/// program; it must refuse it.
fn refusal(name: &str, edits: &[(&str, &str)]) -> String {
    let (spec, out) = spec_scratch(&format!("sizes_refused_{name}"), &machines());
    let file = spec.join("Table.tla");
    let mut text = std::fs::read_to_string(&file).unwrap();
    for (from, to) in edits {
        assert!(text.contains(from), "{from}");
        text = text.replacen(from, to, 1);
    }
    std::fs::write(&file, text).unwrap();
    let production = sizes(&spec, "TableProduction.cfg");
    let (output, _) = run(&spec, &out, "Table.cfg", "refused", &[&production]);
    assert!(!output.status.success(), "{name}");
    assert!(!out.join("refused").exists(), "{name}");
    let (own, _) = run(&spec, &out, "Table.cfg", "model", &[]);
    succeeded(&own, &format!("{name} without --sizes"));
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_definition_tla_rs_would_evaluate_at_the_models_sizes_is_refused() {
    let size = "Size == 0..MaxSlots";
    let time = "Time == 0..MaxTime";
    for (name, edits, constant, line) in [
        (
            "filtered",
            vec![(size, "Size == {n \\in 0..MaxSlots : n >= 0}")],
            "MaxSlots",
            11,
        ),
        (
            "conditional",
            vec![(time, "Time == IF MaxTime < 9 THEN 0..MaxTime ELSE 0..9")],
            "MaxTime",
            12,
        ),
        (
            "through",
            vec![
                (size, "Size == 0..Slots"),
                ("Slot == 0", "Slots == MaxSlots Slot == 0"),
            ],
            "MaxSlots",
            10,
        ),
        (
            "cardinality",
            vec![
                (size, "Size == 0..Cardinality(Slot)"),
                ("EXTENDS Integers", "EXTENDS Integers, FiniteSets"),
            ],
            "MaxSlots",
            10,
        ),
    ] {
        let error = refusal(name, &edits);
        let read = format!("it reads the constant {constant} at Table.tla:{line}:");
        assert!(error.contains(&read), "{name}: {error}");
        assert!(error.contains("which --sizes resizes"), "{name}: {error}");
    }
}

#[test]
fn a_set_or_a_sum_past_the_types_of_the_core_is_refused() {
    let set = "Quiet(s) == [node |-> s, out |-> <<>>]";
    let used = "Used(s) == {i \\in Slot : i < s.size}\n";
    let filter = format!(
        "{used}Quiet(s) == [node |-> [s EXCEPT !.fresh = @ /\\ 0 \\notin Used(s)], out |-> <<>>]"
    );
    let error = refusal("bitset", &[(set, filter.as_str())]);
    assert!(error.contains("65535"), "{error}");
    let sum = refusal("sum", &[("s.at[i] <= now", "s.at[i] <= now + 1")]);
    assert!(sum.contains("may take values outside i64"), "{sum}");
}

/// A cluster keeps its messages in a set, whose bits number them at one size.
#[test]
fn a_set_of_messages_a_size_changes_is_refused() {
    let (spec, out) = spec_scratch("sizes_cluster", &cluster_fixtures());
    let node = spec.join("MixedNode.tla");
    let text = std::fs::read_to_string(&node).unwrap();
    let last = text.replace("Id == 0..1", "CONSTANT Last\nId == 0..Last");
    assert_ne!(last, text);
    std::fs::write(&node, last).unwrap();
    let config = spec.join("MixedCluster.cfg");
    let model = std::fs::read_to_string(&config).unwrap();
    std::fs::write(&config, model + "CONSTANT Last = 1\n").unwrap();
    let own = sizes(&spec, "MixedCluster.cfg");
    let (output, _) = run(&spec, &out, "MixedCluster.cfg", "refused", &[&own]);
    let error = String::from_utf8(output.stderr).unwrap();
    let why = "Message, whose values an index would number at one size: it reads the constant Last \
               at MixedNode.tla:10:";
    assert!(error.contains(why), "{error}");
    let (plain, _) = run(&spec, &out, "MixedCluster.cfg", "plain", &[]);
    succeeded(&plain, "gen without --sizes");
}

/// The message of the run with `flags` on the table, which must be refused.
fn usage(flags: &[&str]) -> String {
    let out = scratch("sizes_usage");
    let (output, _) = run(&machines(), &out, "Table.cfg", "refused", flags);
    assert!(!output.status.success(), "{flags:?}");
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn the_sizes_are_those_of_the_models_constants() {
    let production = sizes(&machines(), "TableProduction.cfg");
    let error = usage(&[&production, "--check_crate"]);
    assert!(error.contains("which are not the model's"), "{error}");
    assert!(error.contains("Table.cfg"), "{error}");
    let other = usage(&[&sizes(&machines(), "Queue.cfg")]);
    assert!(
        other.contains("the model has no integer constant Cap"),
        "{other}"
    );
    assert!(usage(&["--sizes=Absent.cfg"]).contains("Absent.cfg"));
}
