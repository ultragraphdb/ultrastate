// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use crate::utils_tests::Scratch;

const PATHS: &str = "spec = spec\nconfig = spec\nlib = spec\npaper = .\nout = out\n";
const TEMPLATE: &str = "# Receipt of `m`\n\n{sources}\n\nWritten by another repository.\n";

/// Another repository, below the system's temporary folder: one specification, the crate
/// generated from it and the list that names its receipt.
fn another_repository() -> Scratch {
    let scratch = Scratch::new();
    for (path, text) in [
        ("Cargo.toml", "[workspace.dependencies]\ntla-tools-core = { git = \"https://example.org/tla\", rev = \"0123abc\" }\n"),
        ("makefile", "receipt-m:\n\t@true\nverify-receipt-m:\n\t@true\n"),
        ("conformance/receipts.tsv", "file\twrite\tverify\tpush\nmodel/out/m.receipt.md\treceipt-m\tverify-receipt-m\tfails\n"),
        ("conformance/refused/checks.txt", "# none yet\n"),
        ("model/config.path", PATHS),
        ("model/spec/M.tla", "---- MODULE M ----\nEXTENDS Naturals, Base\n====\n"),
        ("model/spec/Base.tla", "---- MODULE Base ----\n====\n"),
        ("model/spec/M.cfg", "INVARIANT TypeOK\n"),
        ("model/out/m/Cargo.toml", "# GENERATED\n[package]\nname = \"m\"\n"),
        ("model/out/m/src/lib.rs", "// GENERATED\n\npub fn step() {}\n"),
    ] {
        let _file = scratch.put(path, text);
    }
    scratch
}

/// Runs the binary in `cwd` with `args`, `input` on its standard input.
fn run(cwd: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ultrastate_receipts"))
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn write_receipt(repository: &Scratch) -> Output {
    let root = repository.root().display().to_string();
    let args = [
        "write",
        "named",
        "model/out/m.receipt.md",
        "--root",
        &root,
        "--file",
        "Configuration:M.cfg=model/spec/M.cfg",
        "--file",
        "Module:M.tla=model/spec/M.tla",
        "--file",
        "Module:Base.tla=model/spec/Base.tla",
        "--core",
        "m=model/out/m",
        "--pin",
        "tla-rs",
        "--file",
        "Refused errors:conformance/refused/checks.txt=conformance/refused/checks.txt",
    ];
    run(repository.root(), &args, TEMPLATE)
}

#[test]
fn the_binary_serves_another_repository_by_its_root() {
    let repository = another_repository();
    let root = repository.root().display().to_string();
    let written = write_receipt(&repository);
    assert_eq!(
        (
            written.status.code(),
            text(&written.stdout),
            text(&written.stderr)
        ),
        (Some(0), String::new(), String::new())
    );
    let receipt = repository.read("model/out/m.receipt.md");
    assert!(
        receipt.contains("- Version `tla-rs`: `0123abc`\n"),
        "{receipt}"
    );
    let elsewhere = std::env::temp_dir();
    let checked = run(&elsewhere, &["check", "--root", &root], "");
    let wanted = "current    model/out/m.receipt.md\n           no proof\n\nno proof   model\n\n1 of 1 receipts are current\n";
    assert_eq!(
        (checked.status.code(), text(&checked.stdout)),
        (Some(0), wanted.to_owned())
    );
    let below = repository.root().join("model/spec");
    let stale = run(&below, &["stale"], "");
    assert_eq!(
        (stale.status.code(), text(&stale.stdout)),
        (Some(0), "[]\n".to_owned())
    );
    let status = run(&below, &["status", "../out/m.receipt.md"], "");
    assert_eq!(text(&status.stdout), "current\n");
}

#[test]
fn a_changed_specification_fails_the_check() {
    let repository = another_repository();
    let root = repository.root().display().to_string();
    let _written = write_receipt(&repository);
    let _file = repository.put(
        "model/spec/Base.tla",
        "---- MODULE Base ----\nB == 1\n====\n",
    );
    let checked = run(repository.root(), &["check", "--root", &root], "");
    let out = text(&checked.stdout);
    assert_eq!(checked.status.code(), Some(1));
    assert!(
        out.starts_with(
            "stale      model/out/m.receipt.md\n           Module `Base.tla` differs: "
        ),
        "{out}"
    );
    assert!(
        out.contains(
            "\ncheck-receipts failed (1):\n  model/out/m.receipt.md is stale: make receipt-m\n"
        ),
        "{out}"
    );
    let stale = run(repository.root(), &["stale", "--root", &root], "");
    let entry = "[{\"name\": \"m.receipt\", \"target\": \"receipt-m\", \"file\": \"model/out/m.receipt.md\"}]\n";
    assert_eq!(text(&stale.stdout), entry);
}

#[test]
fn a_command_line_it_does_not_take_exits_2_and_an_error_1() {
    let repository = another_repository();
    let usage = run(repository.root(), &["verify"], "");
    assert_eq!(usage.status.code(), Some(2));
    assert!(text(&usage.stderr)
        .starts_with("ultrastate_receipts: usage: ultrastate_receipts <command>"));
    let none = repository.root().join("none").display().to_string();
    let failed = run(repository.root(), &["check", "--root", &none], "");
    assert_eq!(failed.status.code(), Some(1));
    assert!(text(&failed.stderr).starts_with(&format!("ultrastate_receipts: {none}: ")));
}
