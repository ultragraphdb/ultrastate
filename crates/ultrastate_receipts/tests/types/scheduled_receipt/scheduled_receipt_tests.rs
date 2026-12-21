// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_receipts::{modules, sha256, sha256_of, Record, ScheduledReceipt, Status};

use crate::utils_tests::Scratch;

const TABLE: &str = ScheduledReceipt::TABLE;
const HEADER: &str = "id\tdir\tspec\tconfig\tlibrary\tverdict\tproperty\tdistinct\tgenerated\tdepth\ttrace\ttier\torigin\treference";
const BOTH: [&str; 2] = ["First", "Second"];

/// The checkout of `gate_checkout.py`: `TCommit` and `PaxosCommit` are `ci` rows, `First` and
/// `Second` scheduled; both extend `Shared`, which `First` finds in its library folder and
/// `Second`, whose folder holds a `config.path`, in its `lib`.
struct Gate {
    scratch: Scratch,
}

fn module(name: &str, extends: &str) -> String {
    format!("---- MODULE {name} ----\n{extends}\n====\n")
}

fn row(name: &str, folder: &str, tier: &str, count: u32, library: &str) -> String {
    format!("{name}\t{folder}\t{name}.tla\t{name}.cfg\t{library}\tpass\t-\t{count}\t{}\t-\t-\t{tier}\there\tTLC", 2 * count)
}

impl Gate {
    fn new() -> Self {
        let scratch = Scratch::new();
        let rows = [
            row("TCommit", "conformance/m", "ci", 34, "-"),
            row("PaxosCommit", "conformance/m", "ci", 50, "-"),
            row("First", "conformance/m", "scheduled", 11, "conformance/lib"),
            row("Second", "examples/second", "scheduled", 12, "-"),
        ];
        let files = [
            (
                "Cargo.toml",
                "tla-tools-eval = { git = \"https://x\", rev = \"aaa111\" }\n".to_owned(),
            ),
            (ScheduledReceipt::GATE, "test\terror\n".to_owned()),
            (
                TABLE,
                format!("# A comment.\n{HEADER}\n{}\n", rows.join("\n")),
            ),
            ("conformance/m/TCommit.tla", module("TCommit", "")),
            ("conformance/m/First.tla", module("First", "EXTENDS Shared")),
            ("conformance/m/First.cfg", "SPECIFICATION Spec\n".to_owned()),
            ("conformance/lib/Shared.tla", module("Shared", "")),
            (
                "examples/second/config.path",
                "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = paper\nout = out\n"
                    .to_owned(),
            ),
            (
                "examples/second/spec/config/Second.tla",
                module("Second", "EXTENDS Naturals, Shared"),
            ),
            (
                "examples/second/spec/config/Second.cfg",
                "SPECIFICATION Spec\n".to_owned(),
            ),
            ("examples/second/spec/lib/Shared.tla", module("Shared", "")),
        ];
        for (path, text) in files {
            let _file = scratch.put(path, &text);
        }
        Self { scratch }
    }

    fn root(&self) -> PathBuf {
        self.scratch.root().to_path_buf()
    }

    /// The named lines of the entry of the row `id`, as the gate writes them.
    fn entry(&self, id: &str) -> Vec<String> {
        let root = self.root();
        let table = self.scratch.read(TABLE);
        let line = table
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap();
        let (folder, libraries) = if id != "Second" {
            (
                root.join("conformance/m"),
                vec![root.join("conformance/lib")],
            )
        } else {
            let spec = root.join("examples/second/spec");
            (spec.join("config"), vec![spec.clone(), spec.join("lib")])
        };
        let mut lines = vec![format!("- Row `{id}`: `{}`", sha256(line))];
        let config = folder.join(format!("{id}.cfg"));
        lines.push(format!(
            "- Configuration `{id}.cfg`: `{}`",
            sha256_of(&config).unwrap().unwrap()
        ));
        let mut folders = vec![folder.clone()];
        folders.extend(libraries);
        for (_, file) in modules(&folder.join(format!("{id}.tla")), &folders).unwrap() {
            let name = file.file_name().unwrap().to_string_lossy().into_owned();
            lines.push(format!(
                "- Module `{name}`: `{}`",
                sha256_of(&file).unwrap().unwrap()
            ));
        }
        lines
    }

    /// Writes the receipt with an entry for each row of `ids`.
    fn record(&self, ids: &[&str]) {
        let gate = sha256_of(&self.root().join(ScheduledReceipt::GATE))
            .unwrap()
            .unwrap();
        let mut text = format!(
            "# Receipt\n\n- Version `tla-rs`: `aaa111`\n- Refused errors `{}`: `{gate}`\n",
            ScheduledReceipt::GATE
        );
        for id in ids {
            text.push_str(&format!(
                "\n## {id}\n\nThe model passed.\n\n{}\n",
                self.entry(id).join("\n")
            ));
        }
        text.push('\n');
        let _file = self
            .scratch
            .put(ScheduledReceipt::FILE, &Record::seal(&text).unwrap());
    }

    fn replace(&self, path: &str, old: &str, new: &str) {
        let text = self.scratch.read(path);
        assert_eq!(text.matches(old).count(), 1, "{path}: {old}");
        let _file = self.scratch.put(path, &text.replace(old, new));
    }

    fn compare(&self) -> (Status, Vec<String>, Vec<String>) {
        let found = ScheduledReceipt::new(self.root()).compare().unwrap();
        (
            found.status(),
            found.problems().to_vec(),
            found.stale_rows().to_vec(),
        )
    }

    fn stale(&self, parts: &[&str]) -> Vec<String> {
        let (status, found, ids) = self.compare();
        assert_eq!(
            (status, found.len()),
            (Status::Stale, parts.len()),
            "{found:?}"
        );
        for (part, sentence) in parts.iter().zip(&found) {
            assert!(sentence.contains(part), "{sentence}");
        }
        ids
    }
}

fn recorded() -> Gate {
    let gate = Gate::new();
    gate.record(&BOTH);
    gate
}

#[test]
fn current_missing_and_edited() {
    let gate = recorded();
    assert_eq!(gate.compare(), (Status::Current, Vec::new(), Vec::new()));
    gate.replace(
        ScheduledReceipt::FILE,
        "The model passed.\n\n- Row `First`",
        "The model failed.\n\n- Row `First`",
    );
    let (status, problems, ids) = gate.compare();
    assert_eq!(
        (status, ids),
        (Status::Edited, BOTH.map(String::from).to_vec())
    );
    assert!(problems[0].contains("its text does not have the SHA-256"));
    gate.scratch.remove(ScheduledReceipt::FILE);
    let missing = (
        Status::Missing,
        vec!["conformance/scheduled.receipt.md does not exist".to_owned()],
        BOTH.map(String::from).to_vec(),
    );
    assert_eq!(gate.compare(), missing);
}

#[test]
fn a_changed_row_and_a_row_of_the_other_tier() {
    {
        let gate = recorded();
        gate.replace(TABLE, "\t11\t", "\t10\t");
        assert_eq!(gate.stale(&["First: Row `First` differs"]), ["First"]);
    }
    {
        let gate = recorded();
        gate.replace(TABLE, "\t34\t", "\t33\t");
        assert_eq!(gate.compare().0, Status::Current);
    }
}

#[test]
fn the_files_of_a_model() {
    {
        let gate = recorded();
        let _file = gate
            .scratch
            .put("examples/second/spec/config/Second.cfg", "");
        assert_eq!(
            gate.stale(&["Second: Configuration `Second.cfg` differs"]),
            ["Second"]
        );
    }
    {
        let gate = recorded();
        gate.replace("conformance/lib/Shared.tla", "====", "\\* A comment.\n====");
        assert_eq!(
            gate.stale(&["First: Module `Shared.tla` differs"]),
            ["First"]
        );
    }
    {
        let gate = recorded();
        let _file = gate
            .scratch
            .put("conformance/m/Shared.tla", &module("Shared", "A == 1"));
        assert_eq!(
            gate.stale(&["First: Module `Shared.tla` differs"]),
            ["First"]
        );
    }
    {
        let gate = recorded();
        gate.replace("conformance/m/First.tla", "Shared", "Shared, TCommit");
        assert_eq!(
            gate.stale(&[
                "First: Module `First.tla` differs",
                "First: Module `TCommit.tla` is not named"
            ]),
            ["First"]
        );
    }
}

#[test]
fn a_file_that_is_gone() {
    for (path, problem) in [
        ("conformance/lib/Shared.tla", "First: no module Shared"),
        (
            "conformance/m/First.cfg",
            "First: no file conformance/m/First.cfg",
        ),
        (
            "examples/second/spec/config/Second.tla",
            "Second: no file examples/second/spec/config/Second.tla",
        ),
    ] {
        let gate = recorded();
        gate.scratch.remove(path);
        let first = if path.contains("second") {
            "Second"
        } else {
            "First"
        };
        assert_eq!(gate.stale(&[problem]), [first]);
    }
    let gate = recorded();
    let _file = gate.scratch.put("examples/second/config.path", "spec\n");
    assert_eq!(gate.stale(&["is not `<name> = <path>`"]), ["Second"]);
}

#[test]
fn another_tla_rs_or_list_of_refused_errors() {
    {
        let gate = recorded();
        gate.replace("Cargo.toml", "aaa111", "bbb222");
        assert_eq!(gate.stale(&["Version `tla-rs` differs"]), BOTH);
    }
    {
        let gate = recorded();
        let _file = gate.scratch.put(ScheduledReceipt::GATE, "");
        assert_eq!(
            gate.stale(&["Refused errors `conformance/refused/gate.txt` differs"]),
            BOTH
        );
    }
    {
        let gate = recorded();
        let _file = gate.scratch.put("Cargo.toml", "");
        assert_eq!(
            gate.stale(&["Version `tla-rs` is not in the checkout"]),
            BOTH
        );
    }
}

#[test]
fn entries_without_a_row_and_rows_without_an_entry() {
    {
        let gate = Gate::new();
        gate.record(&["Second"]);
        assert_eq!(gate.stale(&["First: no entry"]), ["First"]);
    }
    {
        let gate = recorded();
        gate.replace(
            TABLE,
            "scheduled\there\tTLC\nSecond",
            "ci\there\tTLC\nSecond",
        );
        assert!(gate
            .stale(&["First: an entry, but no scheduled row"])
            .is_empty());
    }
}

#[test]
fn what_an_entry_names_in_another_order() {
    let gate = recorded();
    let text = gate.scratch.read(ScheduledReceipt::FILE);
    let body = &text[..text.rfind("Content: ").unwrap()];
    let first = gate.entry("Second");
    let swapped = body.replacen(
        &format!("{}\n{}", first[2], first[3]),
        &format!("{}\n{}", first[3], first[2]),
        1,
    );
    let _file = gate
        .scratch
        .put(ScheduledReceipt::FILE, &Record::seal(&swapped).unwrap());
    assert_eq!(
        gate.stale(&["Second: what it names is in another order"]),
        ["Second"]
    );
}

#[test]
fn a_later_entry_of_an_id_takes_the_place_of_an_earlier_one() {
    let gate = Gate::new();
    gate.record(&["First", "Second", "First"]);
    assert_eq!(gate.compare().0, Status::Current);
    let text = gate.scratch.read(ScheduledReceipt::FILE);
    let body = &text[..text.rfind("Content: ").unwrap()];
    let at = body.rfind("## First").unwrap();
    let broken = format!("{}## First\n\nNothing named.\n", &body[..at]);
    let _file = gate
        .scratch
        .put(ScheduledReceipt::FILE, &Record::seal(&broken).unwrap());
    let ids = gate.stale(&[
        "First: Row `First` is not named",
        "First: Configuration",
        "First: Module",
        "First: Module",
    ]);
    assert_eq!(ids, ["First"]);
}

#[test]
fn a_table_that_is_missing() {
    let gate = recorded();
    gate.scratch.remove(TABLE);
    assert!(ScheduledReceipt::new(gate.root()).compare().is_err());
}

#[test]
fn the_later_of_two_rows_of_an_id_counts() {
    let gate = recorded();
    let table = gate.scratch.read(TABLE);
    let first = table
        .lines()
        .find(|line| line.starts_with("First\t"))
        .unwrap()
        .to_owned();
    let _file = gate.scratch.put(
        TABLE,
        &format!("{table}{}\n", first.replace("\t11\t", "\t10\t")),
    );
    assert_eq!(gate.stale(&["First: Row `First` differs"]), ["First"]);
    let _same = gate.scratch.put(
        TABLE,
        &format!("{table}{}\n", first.replace("\t11\t", "\t10\t")).replacen("\t11\t", "\t10\t", 1),
    );
    gate.record(&BOTH);
    assert_eq!(gate.compare().0, Status::Current);
}

#[test]
fn an_entry_starts_below_its_heading() {
    let gate = Gate::new();
    // The heading `## LongModel123` and its line break are as long as the line `- Row `a`: `b``
    // and its own.
    let long = "LongModel123";
    let _model = gate
        .scratch
        .put(&format!("conformance/m/{long}.tla"), &module(long, ""));
    let _config = gate
        .scratch
        .put(&format!("conformance/m/{long}.cfg"), "SPECIFICATION Spec\n");
    let table = gate.scratch.read(TABLE);
    let added = row(long, "conformance/m", "scheduled", 13, "-");
    let _table = gate.scratch.put(TABLE, &format!("{table}{added}\n"));
    gate.record(&["First", long, "Second"]);
    assert_eq!(gate.compare().0, Status::Current);
    let text = gate.scratch.read(ScheduledReceipt::FILE);
    let body = &text[..text.rfind("Content: ").unwrap()];
    let heading = format!("## {long}\n");
    let above = body.replacen(
        &format!("\n\n{heading}"),
        &format!("\n- Row `a`: `b`\n{heading}"),
        1,
    );
    let _file = gate
        .scratch
        .put(ScheduledReceipt::FILE, &Record::seal(&above).unwrap());
    assert_eq!(gate.compare().2, ["First"]);
}
