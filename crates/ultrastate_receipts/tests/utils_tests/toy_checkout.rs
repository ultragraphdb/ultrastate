// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A checkout with a receipt or record of each kind, whose records the Python scripts wrote under
//! `tests/fixtures/python`.
//!
//! The example `toy` has a committed crate `toy`, a crate `toy_other` that is not committed, a
//! further model `toy_far` and a proof; the example `plain` has a committed crate and no proof.
//! Two scheduled rows run `toy`'s models.

use std::path::Path;

use ultrastate_receipts::{Checkout, Command, CrateReceipt, Record};

use super::{python_fixture, Scratch};

/// The receipts of the list and the proof record, by their paths from the root.
pub const TOY: &str = "examples/toy/out/toy.receipt.md";
/// The receipt of the crate that is not committed.
pub const OTHER: &str = "examples/toy/out/toy_other.receipt.md";
/// The file of the further exploration.
pub const FAR: &str = "examples/toy/out/toy_far.exploration.md";
/// The receipt of the example without a proof.
pub const PLAIN: &str = "examples/plain/out/plain.receipt.md";
/// The proof record.
pub const RECORD: &str = "examples/toy/proof/proof.receipt.md";
/// The receipt of the scheduled models.
pub const SCHEDULED: &str = "conformance/scheduled.receipt.md";
/// Every receipt and record.
pub const EVERY: [&str; 6] = [TOY, OTHER, FAR, PLAIN, RECORD, SCHEDULED];
/// The specification's folder.
pub const SPEC: &str = "examples/toy/spec";
/// The assumption of the proof.
pub const ASSUMPTION: &str = "Toy: Constants == N % 2 = 1";

const PATHS: &str = "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = .\nout = out\n";
const CORE: &str = "// GENERATED CODE.\n// Content: sha256 1\n\npub fn step() {}\n";
const MODEL: &str = "CONSTANT N = 3\nINVARIANT TypeOK\n";
const TARGETS: [&str; 9] = [
    "receipt-toy",
    "verify-receipt-toy",
    "receipt-other",
    "verify-receipt-other",
    "check-far",
    "receipt-plain",
    "verify-receipt-plain",
    "conformance",
    "conformance-all",
];

/// The checkout in a scratch folder.
pub struct ToyCheckout {
    scratch: Scratch,
}

impl ToyCheckout {
    /// The checkout with every receipt and record current.
    pub fn new() -> Self {
        let checkout = Self::inputs();
        checkout.write_all();
        checkout
    }

    /// The checkout's inputs alone, without a receipt or record.
    pub fn inputs() -> Self {
        let scratch = Scratch::new();
        for (path, text) in files() {
            let _file = scratch.put(&path, &text);
        }
        Self { scratch }
    }

    /// Puts each record the Python wrote in its place.
    pub fn write_all(&self) {
        for name in EVERY {
            self.restore(name);
        }
    }

    /// Puts the record `name` the Python wrote in its place.
    pub fn restore(&self, name: &str) {
        let _file = self.put(name, &python_fixture(&format!("records/{name}.fixture")));
    }

    /// The root.
    pub fn root(&self) -> &Path {
        self.scratch.root()
    }

    /// The checkout, opened.
    pub fn open(&self) -> Checkout {
        Checkout::open(self.root()).unwrap()
    }

    /// Writes `text` to `path`.
    pub fn put(&self, path: &str, text: &str) -> std::path::PathBuf {
        self.scratch.put(path, text)
    }

    /// The text of `path`.
    pub fn read(&self, path: &str) -> String {
        self.scratch.read(path)
    }

    /// Removes `path`.
    pub fn remove(&self, path: &str) {
        self.scratch.remove(path);
    }

    /// Appends `text` to `path`.
    pub fn append(&self, path: &str, text: &str) {
        let _file = self.put(path, &format!("{}{text}", self.read(path)));
    }

    /// Replaces the one `old` of `path` with `new`.
    pub fn replace(&self, path: &str, old: &str, new: &str) {
        let text = self.read(path);
        assert!(text.contains(old), "{path} holds no `{old}`");
        let _file = self.put(path, &text.replacen(old, new, 1));
    }

    /// Changes the first line of a record and leaves its last line as it is.
    pub fn edit(&self, name: &str) {
        let _file = self.put(name, &format!("# Another title\n{}", self.read(name)));
    }

    /// Changes a record and gives it the SHA-256 of the changed text.
    pub fn seal(&self, name: &str, old: &str, new: &str) {
        let text = self.read(name);
        let body = &text[..text.rfind("Content: ").unwrap()];
        assert!(body.contains(old), "{name} holds no `{old}`");
        let _file = self.put(name, &Record::seal(&body.replacen(old, new, 1)).unwrap());
    }

    /// Writes the receipt of a crate as its checks would, with the value of each thing it names
    /// in the checkout.
    pub fn write_crate(&self, name: &str) {
        let configuration = match name {
            TOY => "MCToy.cfg",
            OTHER => "MCOther.cfg",
            FAR => "MCFar.cfg",
            _ => "MCPlain.cfg",
        };
        let receipt = CrateReceipt::new(self.root().join(name));
        let lines: Vec<String> = receipt
            .checkout(configuration, self.root())
            .unwrap()
            .into_iter()
            .map(|((kind, thing), value)| {
                format!(
                    "- {kind} `{thing}`: `{}`",
                    value.unwrap_or_else(|| "c".repeat(64))
                )
            })
            .collect();
        let text = format!(
            "# Receipt\n\n- Bounds: N = 3, Buggy = FALSE\n\n{}\n\n## Run\n\n- Threads: 1\n",
            lines.join("\n")
        );
        let _file = self.put(name, &Record::seal(&text).unwrap());
    }

    /// The text of a record the Python wrote, with its named lines replaced by one line
    /// `{sources}`.
    pub fn template(name: &str) -> String {
        let text = python_fixture(&format!("records/{name}.fixture"));
        let body = &text[..text.rfind("Content: ").unwrap()];
        let mut out = Vec::new();
        for line in body.split('\n') {
            let named = Record::new(line).named().len() == 1;
            if !named {
                out.push(line);
            } else if out.last() != Some(&"{sources}") {
                out.push("{sources}");
            }
        }
        out.join("\n")
    }

    /// Writes the proof record with `write proof`, from the prose the Python wrote.
    pub fn write_record(&self) {
        let args: Vec<String> = [
            "write",
            "proof",
            "examples/toy",
            "--module",
            "Toy",
            "--module",
            "Lib",
        ]
        .iter()
        .map(|arg| (*arg).to_owned())
        .collect();
        let command = Command::parse(&args, self.root()).unwrap();
        let input = Self::template(RECORD);
        let (mut out, mut errors) = (Vec::new(), Vec::new());
        let status = command
            .run(&mut input.as_bytes(), &mut out, &mut errors)
            .unwrap();
        assert_eq!((status, out.len()), (0, 0));
    }

    /// Leaves only the entries of the rows `ids` in the receipt of the scheduled models, sealed
    /// again.
    pub fn keep_entries(&self, ids: &[&str]) {
        let text = self.read(SCHEDULED);
        let body = &text[..text.rfind("Content: ").unwrap()];
        let mut parts = body.split("\n## ");
        let mut kept = parts.next().unwrap().to_owned();
        let mut ends_open = false;
        for part in parts {
            ends_open = !ids.contains(&part.split('\n').next().unwrap());
            if !ends_open {
                kept.push_str("\n## ");
                kept.push_str(part);
            }
        }
        if ends_open && !kept.ends_with("\n\n") {
            kept.push('\n');
        }
        let _file = self.put(SCHEDULED, &Record::seal(&kept).unwrap());
    }

    /// The status the report gives each receipt and record, by its path.
    pub fn states(&self) -> Vec<(String, String)> {
        let report = self.open().report().unwrap();
        report
            .text()
            .lines()
            .filter(|line| !line.starts_with(' ') && !line.is_empty())
            .filter_map(|line| {
                let (status, name) = line.rsplit_once("  ")?;
                let name = name.trim();
                EVERY
                    .contains(&name)
                    .then(|| (name.to_owned(), status.trim().to_owned()))
            })
            .collect()
    }

    /// Asserts that exactly `names` are not current, each with `status`.
    pub fn assert_not_current(&self, names: &[&str], status: &str) {
        let mut found: Vec<(String, String)> = self
            .states()
            .into_iter()
            .filter(|(_, state)| state != "current")
            .collect();
        found.sort();
        let mut wanted: Vec<(String, String)> = names
            .iter()
            .map(|name| ((*name).to_owned(), status.to_owned()))
            .collect();
        wanted.sort();
        assert_eq!(found, wanted);
    }
}

/// The scheduled row of the model `name`.
fn row(name: &str) -> String {
    format!("{name}\texamples/toy\t{name}.tla\t{name}.cfg\t-\tpass\t-\t9\t9\t3\t-\tscheduled\tours\tTLC 2.19")
}

/// Every input of the checkout, by its path.
fn files() -> Vec<(String, String)> {
    let mut found = fixed_files();
    // The names the Python's slices give: the last five or seven characters of a path.
    for (folder, name) in [
        ("toy/out/toy", "t/toy"),
        ("toy/out/toy_check", "check"),
        ("plain/out/plain", "plain"),
        ("plain/out/plain_check", "check"),
    ] {
        found.push((
            format!("examples/{folder}/Cargo.toml"),
            format!("[package]\nname = \"{name}\"\n"),
        ));
        found.push((format!("examples/{folder}/src/lib.rs"), CORE.into()));
    }
    for (model, module, title) in [
        ("toy/spec/config/MCToy", "Toy", "g/MCToy"),
        ("toy/spec/config/MCOther", "Toy", "MCOther"),
        ("toy/spec/config/MCFar", "Toy", "g/MCFar"),
        ("plain/spec/config/MCPlain", "Plain", "MCPlain"),
    ] {
        found.push((format!("examples/{model}.cfg"), MODEL.into()));
        found.push((
            format!("examples/{model}.tla"),
            format!("---- MODULE {title} ----\nEXTENDS {module}\n====\n"),
        ));
    }
    found
}

/// The inputs of the checkout other than its crates and models, by their paths.
fn fixed_files() -> Vec<(String, String)> {
    let header = "id\tdir\tspec\tconfig\tlibrary\tverdict\tproperty\tdistinct\tgenerated\tdepth\ttrace\ttier\torigin\treference";
    let list = [
        "file\twrite\tverify\tpush".to_owned(),
        format!("{TOY}\treceipt-toy\tverify-receipt-toy\tfails"),
        format!("{OTHER}\treceipt-other\tverify-receipt-other\treports"),
        format!("{FAR}\tcheck-far\t-\treports"),
        format!("{PLAIN}\treceipt-plain\tverify-receipt-plain\tfails"),
        format!("{SCHEDULED}\tconformance\tconformance-all\treports"),
    ];
    let fixed: Vec<(&str, String)> = vec![
        (
            "Cargo.toml",
            "tla-tools-core = { git = \"https://example.org/tla\", rev = \"aaaa\" }\n".into(),
        ),
        ("scripts/proof-gate.py", "TLAPM_REV = \"bbbb\"\n".into()),
        (
            "crates/ultrastate_codegen/src/lib.rs",
            "// the generator\n".into(),
        ),
        ("crates/ultrastate_sweep/src/lib.rs", "// a check\n".into()),
        (
            "conformance/refused/checks.txt",
            "crate\tcheck\terror\n".into(),
        ),
        ("conformance/refused/proofs.txt", "case\terror\n".into()),
        ("conformance/refused/gate.txt", "test\terror\n".into()),
        ("conformance/receipts.tsv", format!("{}\n", list.join("\n"))),
        (
            "makefile",
            TARGETS.iter().map(|t| format!("{t}:\n\t@true\n")).collect(),
        ),
        (
            "conformance/expected.tsv",
            format!(
                "# a comment\n{header}\n{}\n{}\n",
                row("MCToy"),
                row("MCOther")
            ),
        ),
        ("examples/toy/config.path", PATHS.into()),
        (
            "examples/toy/spec/Toy.tla",
            "---- MODULE Toy ----\nEXTENDS Naturals, Lib\n\\* a comment\n====\n".into(),
        ),
        (
            "examples/toy/spec/lib/Lib.tla",
            "---- MODULE Lib ----\n====\n".into(),
        ),
        (
            "examples/toy/proof/ToyProof.tla",
            "---- MODULE ToyProof ----\nEXTENDS Toy, TLAPS\n====\n".into(),
        ),
        (
            "examples/toy/proof/ToyAssumptions.cfg",
            "CONSTANT N = 3\n".into(),
        ),
        (
            "examples/toy/proof/assumptions.txt",
            format!("# The assumptions.\n\n{ASSUMPTION}\n"),
        ),
        ("examples/plain/config.path", PATHS.into()),
        (
            "examples/plain/spec/Plain.tla",
            "---- MODULE Plain ----\n====\n".into(),
        ),
    ];
    fixed
        .into_iter()
        .map(|(path, text)| (path.to_owned(), text))
        .collect()
}
