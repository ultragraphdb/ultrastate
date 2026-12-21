// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{sha256, Command, ReceiptError};

use crate::utils_tests::toy_checkout::{FAR, OTHER, PLAIN, RECORD, SCHEDULED, SPEC, TOY};
use crate::utils_tests::{python_fixture, ToyCheckout};

/// What `write` printed from `template`, or its error.
fn write(checkout: &ToyCheckout, args: &[&str], template: &str) -> Result<String, ReceiptError> {
    let mut all = vec![
        "--root".to_owned(),
        checkout.root().display().to_string(),
        "write".to_owned(),
    ];
    all.extend(args.iter().map(|arg| (*arg).to_owned()));
    let command = Command::parse(&all, checkout.root()).unwrap();
    let mut out = Vec::new();
    let status = command.run(&mut template.as_bytes(), &mut out, &mut Vec::new())?;
    assert_eq!(status, 0);
    Ok(String::from_utf8(out).unwrap())
}

/// The sources of the receipt of a crate of the toy checkout, as its checks would give them.
fn crate_sources(model: &str, core: Option<&str>) -> Vec<String> {
    let config = format!("{SPEC}/config");
    let mut sources = vec![
        format!("--file Configuration:{model}.cfg={config}/{model}.cfg"),
        format!("--file Module:{model}.tla={config}/{model}.tla"),
        format!("--file Module:Toy.tla={SPEC}/Toy.tla"),
        format!("--file Module:Lib.tla={SPEC}/lib/Lib.tla"),
    ];
    sources.extend(core.map(str::to_owned));
    sources.push("--pin tla-rs".to_owned());
    sources.push(
        "--file Refused errors:conformance/refused/checks.txt=conformance/refused/checks.txt"
            .to_owned(),
    );
    sources
}

fn reproduce(checkout: &ToyCheckout, name: &str, sources: &[String]) {
    let mut args = vec!["named", "-"];
    for source in sources {
        let (option, value) = source.split_once(' ').unwrap();
        args.extend([option, value]);
    }
    let printed = write(checkout, &args, &ToyCheckout::template(name)).unwrap();
    assert_eq!(
        printed,
        python_fixture(&format!("records/{name}.fixture")),
        "{name}"
    );
}

#[test]
fn write_named_reproduces_each_receipt_the_python_wrote() {
    let checkout = ToyCheckout::new();
    let toy = "--core toy=examples/toy/out/toy";
    reproduce(&checkout, TOY, &crate_sources("MCToy", Some(toy)));
    let other = checkout.read(OTHER);
    let core = other
        .lines()
        .find(|line| line.starts_with("- Core"))
        .unwrap();
    let value = core.split('`').nth(3).unwrap();
    reproduce(
        &checkout,
        OTHER,
        &crate_sources("MCOther", Some(&format!("--value Core:toy_other={value}"))),
    );
    let far = format!("--value Core:toy_far={}", "c".repeat(64));
    reproduce(&checkout, FAR, &crate_sources("MCFar", Some(&far)));
    let plain = [
        "--file Configuration:MCPlain.cfg=examples/plain/spec/config/MCPlain.cfg".to_owned(),
        "--file Module:MCPlain.tla=examples/plain/spec/config/MCPlain.tla".to_owned(),
        "--file Module:Plain.tla=examples/plain/spec/Plain.tla".to_owned(),
        "--core plain=examples/plain/out/plain".to_owned(),
        "--pin tla-rs".to_owned(),
        "--file Refused errors:conformance/refused/checks.txt=conformance/refused/checks.txt"
            .to_owned(),
    ];
    reproduce(&checkout, PLAIN, &plain);
}

#[test]
fn write_named_reproduces_the_receipt_of_the_scheduled_models() {
    let checkout = ToyCheckout::new();
    let text = ToyCheckout::template(SCHEDULED);
    let table = checkout.read("conformance/expected.tsv");
    let row = |id: &str| {
        table
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap()
            .to_owned()
    };
    let mut sources = vec![
        "--pin tla-rs".to_owned(),
        "--file Refused errors:conformance/refused/gate.txt=conformance/refused/gate.txt"
            .to_owned(),
    ];
    let mut template = String::new();
    let mut parts = text.split("{sources}\n");
    template.push_str(parts.next().unwrap());
    template.push_str("{sources}\n");
    for (id, part) in ["MCToy", "MCOther"].iter().zip(parts) {
        sources.push(format!("--value Row:{id}={}", sha256(row(id))));
        sources.extend(crate_sources(id, None).into_iter().take(4));
        template.push_str(part);
    }
    // One `{sources}` line holds every named line, so the prose between the entries moves in
    // with them: compare the named lines and the prose apart.
    let mut args = vec!["named", "-"];
    for source in &sources {
        let (option, value) = source.split_once(' ').unwrap();
        args.extend([option, value]);
    }
    let printed = write(&checkout, &args, &template).unwrap();
    let wanted = python_fixture(&format!("records/{SCHEDULED}.fixture"));
    let named = |record: &str| {
        record
            .lines()
            .filter(|line| line.starts_with("- "))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(named(&printed), named(&wanted));
}

#[test]
fn write_proof_reproduces_the_record_the_python_wrote_and_writes_it() {
    let checkout = ToyCheckout::new();
    let template = ToyCheckout::template(RECORD);
    let args = [
        "proof",
        "examples/toy",
        "--module",
        "Toy",
        "--module",
        "Lib",
    ];
    let printed = write(&checkout, &[&args[..], &["--print"]].concat(), &template).unwrap();
    assert_eq!(
        printed,
        python_fixture(&format!("records/{RECORD}.fixture"))
    );
    checkout.remove(RECORD);
    assert_eq!(write(&checkout, &args, &template).unwrap(), "");
    assert_eq!(checkout.read(RECORD), printed);
}

#[test]
fn write_named_writes_its_file_and_prints_nothing() {
    let checkout = ToyCheckout::new();
    let printed = write(
        &checkout,
        &["named", "out.md", "--text", "Row:R=r"],
        "# R\n{sources}\n",
    )
    .unwrap();
    assert_eq!(printed, "");
    let text = checkout.read("out.md");
    assert_eq!(
        text,
        ultrastate_receipts::Record::seal(&format!("# R\n- Row `R`: `{}`\n", sha256("r"))).unwrap()
    );
}

#[test]
fn the_text_holds_one_whole_line_of_sources() {
    let checkout = ToyCheckout::new();
    for (template, count) in [
        ("# R\n", 0),
        ("{sources}\n{sources}\n", 2),
        ("a {sources}\n", 0),
        ("{sources}", 0),
        ("x\n{sources}x\n", 0),
    ] {
        let error = write(&checkout, &["named", "-"], template).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("the text holds {count} lines `{{sources}}`, not one"),
            "{template:?}"
        );
    }
    assert_eq!(
        write(&checkout, &["named", "-"], "x\n{sources}\n").unwrap(),
        format!("x\nContent: {}\n", sha256("x\n"))
    );
    let error = write(&checkout, &["named", "-"], "a\n{sources}\nb").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the text of a receipt ends in a line break"
    );
}

#[test]
fn a_source_the_checkout_lacks() {
    let checkout = ToyCheckout::new();
    let root = checkout.root().display().to_string();
    let cases = [
        (
            vec!["--file", "Module:A.tla=none/A.tla"],
            format!("the checkout has no {root}/none/A.tla"),
        ),
        (
            vec!["--core", "c=examples/toy"],
            format!("the checkout has no {root}/examples/toy"),
        ),
        (
            vec!["--pin", "tlc"],
            "no pin of `tlc`: tla-rs or tlapm".to_owned(),
        ),
    ];
    for (sources, error) in cases {
        let args = [&["named", "-"][..], &sources].concat();
        assert_eq!(
            write(&checkout, &args, "{sources}\n")
                .unwrap_err()
                .to_string(),
            error
        );
    }
    let pinned = write(&checkout, &["named", "-", "--pin", "tlapm"], "{sources}\n").unwrap();
    assert!(pinned.starts_with("- Version `tlapm`: `bbbb`\n"));
    let error = write(
        &checkout,
        &["proof", "examples/toy", "--module", "Gone"],
        "{sources}\n",
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "the checkout has no Module `Gone.tla`");
}

#[test]
fn seal_reproduces_each_record_the_python_wrote_and_writes_it() {
    let checkout = ToyCheckout::new();
    for name in [TOY, OTHER, FAR, PLAIN, RECORD, SCHEDULED] {
        let record = python_fixture(&format!("records/{name}.fixture"));
        let text = &record[..=record.trim_end().rfind('\n').unwrap()];
        assert_eq!(seal(&checkout, "-", text).unwrap(), record, "{name}");
    }
    let record = python_fixture(&format!("records/{TOY}.fixture"));
    let text = &record[..=record.trim_end().rfind('\n').unwrap()];
    assert_eq!(seal(&checkout, "sealed.md", text).unwrap(), "");
    assert_eq!(checkout.read("sealed.md"), record);
    let unsealed = seal(&checkout, "-", "no line break").unwrap_err();
    assert!(unsealed.to_string().contains("line break"), "{unsealed}");
}

/// What `seal` printed from `text`, or its error.
fn seal(checkout: &ToyCheckout, file: &str, text: &str) -> Result<String, ReceiptError> {
    let root = checkout.root().display().to_string();
    let args = [
        "--root".to_owned(),
        root,
        "seal".to_owned(),
        file.to_owned(),
    ];
    let command = Command::parse(&args, checkout.root()).unwrap();
    let mut out = Vec::new();
    let status = command.run(&mut text.as_bytes(), &mut out, &mut Vec::new())?;
    assert_eq!(status, 0);
    Ok(String::from_utf8(out).unwrap())
}

/// What `pins` printed for `tools`, or its error.
fn pins(checkout: &ToyCheckout, tools: &str) -> Result<String, ReceiptError> {
    let args: Vec<String> = format!("pins {tools}")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let command = Command::parse(&args, checkout.root()).unwrap();
    let mut out = Vec::new();
    let _status = command.run(&mut "".as_bytes(), &mut out, &mut Vec::new())?;
    Ok(String::from_utf8(out).unwrap())
}

#[test]
fn pins_prints_what_a_root_states_them_with() {
    let checkout = ToyCheckout::new();
    let both = pins(&checkout, "").unwrap();
    assert_eq!(both.lines().last(), Some("tlapm = bbbb"));
    assert_eq!(pins(&checkout, "tla-rs tlapm").unwrap(), both);
    assert_eq!(pins(&checkout, "tlapm").unwrap(), "tlapm = bbbb\n");
    let _pins = checkout.put("conformance/pins", &both);
    checkout.replace("scripts/proof-gate.py", "bbbb", "dddd");
    assert_eq!(pins(&checkout, "").unwrap(), both);
    assert_eq!(
        pins(&checkout, "rocq").unwrap_err().to_string(),
        "no pin of `rocq`: tla-rs or tlapm"
    );
}
