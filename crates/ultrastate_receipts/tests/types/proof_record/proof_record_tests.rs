// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{sha256, Command, Kind, ProofRecord, Record, Status};

use crate::utils_tests::Scratch;

const PATHS: &str = "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = paper\nout = out\n";
const PROSE: &str = "# Proof record of `e`\n\n## Sources\n\n{sources}\n\nThe end.\n";

/// The checkout of `proof_records_tests.py`: one example with a proof, its record not written.
struct Example {
    scratch: Scratch,
}

impl Example {
    fn new() -> Self {
        let scratch = Scratch::new();
        for (path, body) in [
            (
                "Cargo.toml",
                "tla-tools-x = { git = \"g\", rev = \"abc1\" }\n",
            ),
            ("scripts/proof-gate.py", "TLAPM_REV = \"def2\"\n"),
            (
                "conformance/refused/proofs.txt",
                "# a note\nbad\tan error\n",
            ),
            ("examples/e/config.path", PATHS),
            ("examples/e/spec/S.tla", "S"),
            ("examples/e/spec/lib/L.tla", "L"),
            ("examples/e/proof/P.tla", "P"),
            ("examples/e/proof/PAssumptions.tla", "A"),
            ("examples/e/proof/PAssumptions.cfg", "C"),
            ("examples/e/proof/assumptions.txt", "P: 1 = 1"),
            ("examples/e/proof/README.md", "R"),
        ] {
            let _file = scratch.put(path, body);
        }
        Self { scratch }
    }

    fn proofs(&self) -> ProofRecord {
        ProofRecord::new(self.scratch.root().join("examples/e"))
    }

    fn record(&self, modules: &[&str]) {
        let mut args = vec![
            "write".to_owned(),
            "proof".to_owned(),
            "examples/e".to_owned(),
        ];
        for module in modules {
            args.extend(["--module".to_owned(), (*module).to_owned()]);
        }
        let command = Command::parse(&args, self.scratch.root()).unwrap();
        let (mut out, mut errors) = (Vec::new(), Vec::new());
        let status = command
            .run(&mut PROSE.as_bytes(), &mut out, &mut errors)
            .unwrap();
        assert_eq!((status, out.len()), (0, 0));
    }

    fn compare(&self) -> (Status, Vec<String>) {
        let comparison = self.proofs().compare(self.scratch.root()).unwrap();
        (comparison.status(), comparison.problems().to_vec())
    }

    fn assert_stale(&self, parts: &[&str]) {
        let (status, problems) = self.compare();
        assert_eq!(
            (status, problems.len()),
            (Status::Stale, parts.len()),
            "{problems:?}"
        );
        for (part, problem) in parts.iter().zip(&problems) {
            assert!(problem.contains(part), "{problem}");
        }
    }
}

#[test]
fn an_example_without_a_proof_or_without_a_record() {
    let example = Example::new();
    assert_eq!(example.compare(), (Status::Unchecked, Vec::new()));
    let none = ProofRecord::new(example.scratch.root().join("examples"))
        .compare(example.scratch.root())
        .unwrap();
    assert_eq!(none.status(), Status::NoProof);
}

#[test]
fn a_record_names_what_the_proofs_depend_on() {
    let example = Example::new();
    example.record(&["S", "L"]);
    assert_eq!(example.compare(), (Status::Current, Vec::new()));
    let text = example.scratch.read("examples/e/proof/proof.receipt.md");
    let named: Vec<(Kind, String, String)> = Record::new(text)
        .named()
        .iter()
        .map(|l| (l.kind(), l.name().to_owned(), l.value().to_owned()))
        .collect();
    let line = |kind, name: &str, value: String| (kind, name.to_owned(), value);
    assert_eq!(
        named,
        [
            line(Kind::Proof, "P.tla", sha256("P")),
            line(Kind::Proof, "PAssumptions.cfg", sha256("C")),
            line(Kind::Proof, "PAssumptions.tla", sha256("A")),
            line(Kind::Proof, "assumptions.txt", sha256("P: 1 = 1")),
            line(Kind::Module, "L.tla", sha256("L")),
            line(Kind::Module, "S.tla", sha256("S")),
            line(Kind::Version, "tlapm", "def2".to_owned()),
            line(Kind::Version, "tla-rs", "abc1".to_owned()),
            line(
                Kind::RefusedErrors,
                "conformance/refused/proofs.txt",
                sha256("# a note\nbad\tan error\n")
            ),
        ]
    );
}

#[test]
fn each_change_makes_the_record_stale() {
    let example = Example::new();
    example.record(&["S", "L"]);
    let changes = [
        ("examples/e/proof/P.tla", "P \\* c", "Proof `P.tla` differs"),
        (
            "examples/e/proof/PAssumptions.cfg",
            "D",
            "Proof `PAssumptions.cfg` differs",
        ),
        (
            "examples/e/proof/assumptions.txt",
            "",
            "Proof `assumptions.txt` differs",
        ),
        ("examples/e/spec/S.tla", "S \\* c", "Module `S.tla` differs"),
        ("examples/e/spec/lib/L.tla", "M", "Module `L.tla` differs"),
        (
            "Cargo.toml",
            "tla-tools-x = { rev = \"abc3\" }\n",
            "Version `tla-rs` differs",
        ),
        (
            "scripts/proof-gate.py",
            "TLAPM_REV = \"def4\"\n",
            "Version `tlapm` differs",
        ),
        (
            "conformance/refused/proofs.txt",
            "",
            "Refused errors `conformance/refused/",
        ),
    ];
    for (path, body, part) in changes {
        let old = example.scratch.read(path);
        let _file = example.scratch.put(path, body);
        example.assert_stale(&[part]);
        let _back = example.scratch.put(path, &old);
        assert_eq!(example.compare().0, Status::Current);
    }
}

#[test]
fn files_added_or_removed() {
    let example = Example::new();
    example.record(&["S", "L"]);
    for name in ["New.tla", "New.cfg", "more/New.tla"] {
        let _file = example
            .scratch
            .put(&format!("examples/e/proof/{name}"), "N");
        example.assert_stale(&[&format!("Proof `{name}` is not named in the record")]);
        example.scratch.remove(&format!("examples/e/proof/{name}"));
    }
    for (path, what) in [
        ("proof/P.tla", "Proof `P.tla`"),
        ("spec/S.tla", "Module `S.tla`"),
    ] {
        let old = example.scratch.read(&format!("examples/e/{path}"));
        example.scratch.remove(&format!("examples/e/{path}"));
        example.assert_stale(&[&format!("{what} is not in the checkout")]);
        let _back = example.scratch.put(&format!("examples/e/{path}"), &old);
    }
}

#[test]
fn an_added_list_of_assumptions() {
    let example = Example::new();
    example.scratch.remove("examples/e/proof/assumptions.txt");
    example.record(&["S", "L"]);
    let _file = example.scratch.put("examples/e/proof/assumptions.txt", "");
    example.assert_stale(&["Proof `assumptions.txt` is not named"]);
}

#[test]
fn files_no_proof_rests_on_leave_the_record_current() {
    let example = Example::new();
    example.record(&["S", "L"]);
    for path in [
        "proof/README.md",
        "proof/notes.txt",
        "proof/sub/assumptions.txt",
        "spec/Other.tla",
        "spec/config/M.cfg",
        "out/e/src/lib.rs",
    ] {
        let _file = example
            .scratch
            .put(&format!("examples/e/{path}"), "changed");
    }
    assert_eq!(example.compare(), (Status::Current, Vec::new()));
}

#[test]
fn a_module_is_found_as_tlapm_finds_it() {
    let example = Example::new();
    example.record(&["S", "L"]);
    let _below = example.scratch.put(
        "examples/e/spec/below/L.tla",
        "another L, below a folder tlapm searches",
    );
    assert_eq!(example.compare().0, Status::Current);
    let _first = example.scratch.put(
        "examples/e/spec/L.tla",
        "another L, in the folder searched first",
    );
    example.assert_stale(&["Module `L.tla` differs"]);
}

#[test]
fn a_record_edited_by_hand() {
    let example = Example::new();
    example.record(&["S", "L"]);
    let file = example
        .scratch
        .root()
        .join("examples/e/proof/proof.receipt.md");
    let whole = std::fs::read(&file).unwrap();
    let cut = whole.len() - 20;
    let hash = String::from_utf8(whole.clone())
        .unwrap()
        .rfind("Content")
        .unwrap();
    let edits: Vec<Vec<u8>> = vec![
        String::from_utf8(whole.clone())
            .unwrap()
            .replace("The end", "The End")
            .into_bytes(),
        whole[..cut].to_vec(),
        whole[..hash].to_vec(),
        String::from_utf8(whole.clone())
            .unwrap()
            .replace('\n', "\r\n")
            .into_bytes(),
        vec![0xff],
        [whole.clone(), b"more\n".to_vec()].concat(),
    ];
    for body in edits {
        std::fs::write(&file, &body).unwrap();
        let (status, problems) = example.compare();
        assert_eq!((status, problems.len()), (Status::Edited, 1));
        assert!(problems[0].starts_with("proof.receipt.md was edited: "));
    }
}

#[test]
fn an_edit_counts_before_any_other_difference() {
    let example = Example::new();
    example.record(&["S", "L"]);
    let text = example.scratch.read("examples/e/proof/proof.receipt.md");
    let _file = example.scratch.put(
        "examples/e/proof/proof.receipt.md",
        &text.replace("The end", "An end"),
    );
    let _changed = example.scratch.put("examples/e/spec/S.tla", "changed");
    assert_eq!(example.compare().0, Status::Edited);
}

#[test]
fn a_record_that_leaves_a_version_out() {
    let example = Example::new();
    let sources = example
        .proofs()
        .sources(&["S".to_owned(), "L".to_owned()], example.scratch.root())
        .unwrap();
    let lines: Vec<String> = sources
        .iter()
        .filter(|line| line.kind() != Kind::Version)
        .map(ToString::to_string)
        .collect();
    let text = Record::seal(&format!("# Record\n{}\n", lines.join("\n"))).unwrap();
    let _file = example
        .scratch
        .put("examples/e/proof/proof.receipt.md", &text);
    example.assert_stale(&[
        "Version `tlapm` is not named",
        "Version `tla-rs` is not named",
    ]);
}

#[test]
fn paths_or_a_pin_that_cannot_be_read() {
    let example = Example::new();
    example.record(&["S", "L"]);
    let _file = example.scratch.put("Cargo.toml", "");
    example.assert_stale(&["pins 0 commits of tla-rs"]);
    let _gate = example.scratch.put("scripts/proof-gate.py", "");
    example.assert_stale(&["scripts/proof-gate.py pins no tlapm"]);
    let _paths = example.scratch.put("examples/e/config.path", "spec");
    example.assert_stale(&["is not `<name> = <path>`"]);
}

#[test]
fn names_the_checkout_cannot_give() {
    let example = Example::new();
    example.record(&["S", "L"]);
    let text = example.scratch.read("examples/e/proof/proof.receipt.md");
    let body = &text[..text.rfind("Content: ").unwrap()];
    let more = "- Version `other`: `1`\n- Core `c`: `1`\n- Refused errors `x`: `1`\n";
    let _file = example.scratch.put(
        "examples/e/proof/proof.receipt.md",
        &Record::seal(&format!("{body}{more}")).unwrap(),
    );
    example.assert_stale(&[
        "Version `other` is not in",
        "Core `c` is not in",
        "Refused errors `x` is not in",
    ]);
}

#[test]
fn sources_of_a_module_no_folder_holds() {
    let example = Example::new();
    let error = example
        .proofs()
        .sources(&["Gone".to_owned()], example.scratch.root())
        .unwrap_err();
    assert_eq!(error.to_string(), "the checkout has no Module `Gone.tla`");
}

#[test]
fn the_folders_and_files_of_the_proofs() {
    let example = Example::new();
    let proofs = example.proofs();
    let root = example.scratch.root();
    assert_eq!(proofs.example(), root.join("examples/e"));
    assert_eq!(
        proofs.file(),
        root.join("examples/e/proof/proof.receipt.md")
    );
    let folders = proofs.folders().unwrap();
    assert_eq!(
        folders,
        [
            root.join("examples/e/proof"),
            root.join("examples/e/spec"),
            root.join("examples/e/spec/lib")
        ]
    );
    assert_eq!(
        ProofRecord::module_file("L", &folders),
        Some(root.join("examples/e/spec/lib/L.tla"))
    );
    assert_eq!(ProofRecord::module_file("None", &folders), None);
    assert_eq!(
        proofs.proof_files().unwrap(),
        [
            "P.tla",
            "PAssumptions.cfg",
            "PAssumptions.tla",
            "assumptions.txt"
        ]
    );
}

#[test]
fn a_file_that_cannot_be_read_stops_the_comparison() {
    use std::os::unix::fs::PermissionsExt;
    let example = Example::new();
    example.record(&["S", "L"]);
    let file = example.scratch.root().join("examples/e/spec/S.tla");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    let found = example.proofs().compare(example.scratch.root());
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        matches!(found, Err(ultrastate_receipts::ReceiptError::Io { .. })),
        "{found:?}"
    );
}
