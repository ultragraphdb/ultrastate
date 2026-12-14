// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The CHOOSE fixture: a CHOOSE of the greatest element as a reverse scan over a domain without
//! gaps, a search otherwise; `Step`, which applies each CHOOSE, is checked against `tla-rs` over
//! every set of its domain. The process holds its model.
#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use tla_tools_value::Value;
use ultrastate_codegen::{CrateWriter, GeneratedCrate, Generator, Provenance};
use ultrastate_tla::TlaModel;

fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&fixture("Choose.cfg")).unwrap())
}

fn generated() -> &'static GeneratedCrate {
    static CRATE: OnceLock<GeneratedCrate> = OnceLock::new();
    CRATE.get_or_init(|| Generator::new(model(), false).generate().unwrap())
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

/// The code of the function `name`.
fn function(name: &str) -> String {
    let f = generated().functions().iter().find(|f| f.name() == name);
    f.unwrap_or_else(|| panic!("no function {name}"))
        .code()
        .to_owned()
}

/// The CHOOSE of `function`'s first `if` branch.
fn choose(function_name: &str) -> String {
    let code = function(function_name);
    let start = code
        .find("witness(")
        .unwrap_or_else(|| panic!("no CHOOSE in\n{code}"));
    let end = code[start..].find(" } else").unwrap();
    code[start..start + end].to_owned()
}

#[test]
fn the_greatest_is_a_reverse_scan_when_the_conjunct_bounds_a_domain_without_gaps() {
    assert_eq!(
        choose("greatest_slot"),
        "witness(SLOT.iter().copied().rev().find(|&y| bit_in(y, q)))"
    );
    assert_eq!(
        choose("greatest_top"),
        "witness(SLOT.iter().copied().rev().find(|&y| bit_in(y, q)))"
    );
    assert_eq!(
        choose("greatest_dom"),
        "witness(DOM.iter().copied().rev().find(|&y| bit_in(y, q)))"
    );
}

#[test]
fn the_greatest_is_a_search_for_any_other_conjunct_or_domain() {
    assert_eq!(
        choose("greatest_gapped"),
        "witness(GAPPED.iter().copied().find(|&y| bit_in(y, q) && ((y + 1)..=5).all(|z| !bit_in(z, q))))"
    );
    assert_eq!(
        choose("greatest_short"),
        "witness(SLOT.iter().copied().find(|&y| bit_in(y, q) && ((y + 1)..=2).all(|z| !bit_in(z, q))))"
    );
    assert_eq!(
        choose("greatest_skip"),
        "witness(SLOT.iter().copied().find(|&y| bit_in(y, q) && ((y + 2)..=3).all(|z| !bit_in(z, q))))"
    );
    assert_eq!(
        choose("greatest_other"),
        "witness(SLOT.iter().copied().find(|&y| bit_in(y, q) && ((y + 1)..=3).all(|z| !bit_in(z + 1, q))))"
    );
    assert_eq!(
        choose("greatest_same"),
        "witness(SLOT.iter().copied().find(|&y| bit_in(y, q) && (y <= y) && ((y + 1)..=3).all(|z| !(bit_in(z, q) && (z <= y)))))"
    );
    assert_eq!(
        choose("greatest_sub"),
        "witness(bits(q).find(|&y| bit_in(y, q) && ((y + 1)..=7).all(|z| !bit_in(z, q))))"
    );
}

#[test]
fn the_least_is_a_forward_scan_over_0_to_n_only() {
    assert_eq!(
        choose("least_slot"),
        "witness(SLOT.iter().copied().find(|&y| bit_in(y, q)))"
    );
    assert_eq!(
        choose("least_dom"),
        "witness(DOM.iter().copied().find(|&y| bit_in(y, q) && (0..=(y - 1)).all(|z| !bit_in(z, q))))"
    );
}

#[test]
fn step_add_computes_the_let_once() {
    let code = function("step_add");
    assert!(
        code.contains("    let q = s.q | bit(i32::from(e_p)); quiet({ let mut r = s; r.q = q; "),
        "{code}"
    );
    assert_eq!(code.matches("bit(").count(), 1, "{code}");
    assert!(
        code.contains("r.slot = narrow(greatest_slot(q));"),
        "{code}"
    );
    assert!(code.contains("r.ldom = narrow(least_dom(q));"), "{code}");
}

/// The values of the function `value`, a tuple or another function, in ascending arguments.
fn func_values(value: &Value) -> Vec<Value> {
    let value = value.materialize().unwrap();
    if let Value::Tuple(items) = &value {
        items.to_vec()
    } else if let Value::Func(func) = &value {
        func.values.to_vec()
    } else {
        panic!("{value} is not a function")
    }
}

/// `tla-rs`'s value of `Expected`: per set, its CHOOSEs as the driver prints them.
fn expected() -> Vec<String> {
    let def = model().module().definition("Expected").unwrap();
    let table = model().eval_definition(def).unwrap();
    let line = |row: &Value| {
        let ints: Vec<String> = func_values(row)
            .iter()
            .map(|v| v.as_int().unwrap().to_string())
            .collect();
        ints.join(" ")
    };
    func_values(&table).iter().map(line).collect()
}

/// Per set `m` but the empty one, the node its elements make, added in ascending order.
const DRIVER: &str = r#"
use choose::{init_node, step, Event, Message};
fn main() {
    for m in 1_u32..256 {
        let mut s = init_node(0);
        for p in 0..8 {
            if (m >> p) & 1 == 1 {
                s = step(s, Event::from(Message::add(p).unwrap())).node();
            }
        }
        println!("{} {} {} {} {} {} {} {} {} {} {}", s.slot(), s.top(), s.dom(), s.gapped(),
                 s.short(), s.skip(), s.other(), s.same(), s.sub(), s.least(), s.ldom());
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

#[test]
fn step_computes_what_tla_rs_computes_for_every_set() {
    let dir = scratch("choose_driver");
    let provenance = Provenance::new("t", "Choose.tla", "c", true, "", "gen");
    let _report = CrateWriter::new(&dir)
        .write(&generated().crate_files("choose"), &provenance)
        .unwrap();
    let lib = [
        "--edition",
        "2021",
        "--crate-type",
        "rlib",
        "--crate-name",
        "choose",
        "-D",
        "warnings",
    ];
    rustc(&dir, &[&lib[..], &["src/lib.rs"]].concat());
    std::fs::write(dir.join("main.rs"), DRIVER).unwrap();
    rustc(
        &dir,
        &[
            "--edition",
            "2021",
            "--extern",
            "choose=libchoose.rlib",
            "-L",
            ".",
            "main.rs",
        ],
    );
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
    assert_eq!(want.len(), 255);
    assert_eq!(lines, want);
}
