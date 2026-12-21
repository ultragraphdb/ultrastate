// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::io::{Read, Write};
use std::path::Path;

use ultrastate_receipts::{Command, ReceiptError};

use crate::utils_tests::toy_checkout::{OTHER, RECORD, SCHEDULED, SPEC, TOY};
use crate::utils_tests::{python_fixture, ToyCheckout};

/// What a command printed on its two outputs, and its exit status.
fn run(checkout: &ToyCheckout, text: &str) -> (u8, String, String) {
    let mut args = vec!["--root".to_owned(), checkout.root().display().to_string()];
    args.extend(text.split(' ').map(str::to_owned));
    let command = Command::parse(&args, checkout.root()).unwrap();
    let (mut out, mut errors) = (Vec::new(), Vec::new());
    let status = command
        .run(&mut "".as_bytes(), &mut out, &mut errors)
        .unwrap();
    (
        status,
        String::from_utf8(out).unwrap(),
        String::from_utf8(errors).unwrap(),
    )
}

/// A reader or writer that always fails.
struct Broken;

impl Read for Broken {
    fn read(&mut self, _buffer: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("broken"))
    }
}

impl Write for Broken {
    fn write(&mut self, _buffer: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("broken"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn check_prints_the_report_and_exits_0_on_a_current_checkout() {
    let checkout = ToyCheckout::new();
    assert_eq!(
        run(&checkout, "check"),
        (0, python_fixture("check.txt"), String::new())
    );
}

#[test]
fn stale_prints_one_line_of_json() {
    let checkout = ToyCheckout::new();
    checkout.edit(TOY);
    let (status, out, errors) = run(&checkout, "stale --targets all");
    assert_eq!((status, errors.as_str()), (0, ""));
    assert_eq!(
        out,
        format!(
            "{}\n",
            checkout
                .open()
                .targets(ultrastate_receipts::Targets::All)
                .unwrap()
        )
    );
    assert_eq!(out.lines().count(), 1);
}

#[test]
fn adopt_names_what_it_took_over_on_the_second_output() {
    let checkout = ToyCheckout::new();
    let kept = checkout.root().join("kept");
    let _file = checkout.put(&format!("kept/{TOY}"), &checkout.read(TOY));
    checkout.edit(TOY);
    let (status, out, errors) = run(&checkout, &format!("adopt {}", kept.display()));
    assert_eq!((status, out.as_str()), (0, ""));
    assert_eq!(errors, format!("adopted {TOY}, current\n"));
}

#[test]
fn status_of_each_kind_of_record() {
    let checkout = ToyCheckout::new();
    for name in [TOY, OTHER, RECORD, SCHEDULED] {
        assert_eq!(
            run(&checkout, &format!("status {name}")),
            (0, "current\n".to_owned(), String::new()),
            "{name}"
        );
    }
    checkout.append(&format!("{SPEC}/Toy.tla"), "\\* more\n");
    let (_, out, _) = run(&checkout, &format!("status {RECORD}"));
    assert!(
        out.starts_with("stale\nModule `Toy.tla` differs: "),
        "{out}"
    );
    assert_eq!(out.lines().count(), 2);
    let (_, scheduled, _) = run(&checkout, &format!("status {SCHEDULED}"));
    assert_eq!(scheduled.lines().count(), 3);
    checkout.remove(TOY);
    assert_eq!(run(&checkout, &format!("status {TOY}")).1, "missing\n");
}

#[test]
fn status_takes_the_file_through_a_link() {
    let checkout = ToyCheckout::new();
    std::os::unix::fs::symlink(
        checkout.root().join("examples/toy/proof"),
        checkout.root().join("linked"),
    )
    .unwrap();
    assert_eq!(
        run(&checkout, "status linked/proof.receipt.md").1,
        "current\n"
    );
    assert_eq!(
        run(
            &checkout,
            "status linked/../conformance/scheduled.receipt.md"
        )
        .1,
        "missing\n"
    );
}

#[test]
fn a_root_that_is_not_a_checkout() {
    let checkout = ToyCheckout::new();
    let none = checkout.root().join("none");
    for text in [
        "check",
        "stale",
        "adopt kept",
        "status a.md",
        "write proof e",
    ] {
        let mut args = vec!["--root".to_owned(), none.display().to_string()];
        args.extend(text.split(' ').map(str::to_owned));
        let command = Command::parse(&args, checkout.root()).unwrap();
        let found = command.run(&mut "".as_bytes(), &mut Vec::new(), &mut Vec::new());
        assert!(
            matches!(found, Err(ReceiptError::Io { .. })),
            "{text}: {found:?}"
        );
    }
}

#[test]
fn an_input_or_output_that_fails() {
    let checkout = ToyCheckout::new();
    let root = checkout.root().display().to_string();
    let parse = |text: &str| {
        let mut args = vec!["--root".to_owned(), root.clone()];
        args.extend(text.split(' ').map(str::to_owned));
        Command::parse(&args, Path::new("/")).unwrap()
    };
    let read = parse("write named -")
        .run(&mut Broken, &mut Vec::new(), &mut Vec::new())
        .unwrap_err();
    assert_eq!(read.to_string(), "standard input: broken");
    let written = parse("check")
        .run(&mut "".as_bytes(), &mut Broken, &mut Vec::new())
        .unwrap_err();
    assert_eq!(written.to_string(), "standard output: broken");
    let printed = parse("stale").run(&mut "".as_bytes(), &mut Broken, &mut Vec::new());
    assert!(printed.is_err());
    let _file = checkout.put(&format!("kept/{TOY}"), &checkout.read(TOY));
    checkout.edit(TOY);
    let kept = format!("adopt {root}/kept");
    assert!(parse(&kept)
        .run(&mut "".as_bytes(), &mut Vec::new(), &mut Broken)
        .is_err());
    let mut flushed = Broken;
    assert!(flushed.flush().is_ok());
}

#[test]
fn stale_rows_prints_the_rows_without_a_current_entry() {
    let checkout = ToyCheckout::new();
    assert_eq!(
        run(&checkout, "stale --rows"),
        (0, String::new(), String::new())
    );
    checkout.edit(SCHEDULED);
    assert_eq!(
        run(&checkout, "stale --rows"),
        (0, "MCToy\nMCOther\n".to_owned(), String::new())
    );
}

#[test]
fn names_scheduled_prints_what_the_receipt_names() {
    let checkout = ToyCheckout::new();
    let (status, out, _) = run(&checkout, "names scheduled");
    assert_eq!(status, 0);
    assert!(out.starts_with("- Version `tla-rs`: `aaaa`\n"), "{out}");
    assert!(out.contains("## MCOther\n- Row `MCOther`: `"), "{out}");
}
