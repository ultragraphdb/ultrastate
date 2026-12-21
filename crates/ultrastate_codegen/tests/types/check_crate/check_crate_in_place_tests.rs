// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Cores generated with `--in_place`: the step in place held to `step` by their check crates, one
//! that differs caught, and what the option refuses. A process of its own: it builds the workspace
//! outside the repository's, once.
#![cfg(test)]

#[expect(
    dead_code,
    unused_imports,
    reason = "this target builds the cores that step in place alone"
)]
#[path = "../../utils_tests/check_workspace.rs"]
mod check_workspace;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use check_workspace::{
    build, check, cluster_fixtures, generate, line, repo, spec_scratch, write_workspace,
};

/// The folder of the machine fixtures.
fn machines() -> PathBuf {
    repo().join("crates/ultrastate_codegen/tests/fixtures/machines")
}

/// The errors planted in the step in place of a crate: its name, the function, and its text
/// without the error and with it.
const PLANTED: [(&str, &str, &str, &str); 3] = [
    (
        "missing",
        "step_set_in_place",
        "        s.fresh = false;\n",
        "",
    ),
    (
        "late",
        "step_earliest_in_place",
        "if s.fresh",
        "if !s.fresh",
    ),
    (
        "output",
        "step_next_due_in_place",
        "    } else {\n        None",
        "    } else {\n        tell_in_place(0)",
    ),
];

/// The workspace of the crates, their check crates and the crates with an error planted.
fn workspace() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let (spec, dir) = spec_scratch("check_in_place", &machines());
        let flags = &["--in_place", "--unsigned"];
        generate(&spec, &dir, "Table.cfg", "itable", flags);
        generate(&spec, &dir, "Swap.cfg", "iswap", &["--in_place"]);
        let several = &["--in_place", "--multiple_out_files"];
        generate(&spec, &dir, "Queue.cfg", "iqueue", several);
        let (clusters, _) = spec_scratch("check_in_place_clusters", &cluster_fixtures());
        generate(&clusters, &dir, "MixedCluster.cfg", "imixed", several);
        generate(&clusters, &dir, "ClassCluster.cfg", "iclass", several);
        let mut names = vec!["itable", "iswap", "iqueue", "imixed", "iclass"];
        for (name, function, from, to) in PLANTED {
            generate(&spec, &dir, "Table.cfg", name, flags);
            let file = dir.join(name).join("src/lib.rs");
            let text = std::fs::read_to_string(&file).unwrap();
            let (before, after) = text.split_once(&format!("\nfn {function}")).unwrap();
            assert!(after.contains(from), "{function}: {after}");
            let planted = format!("{before}\nfn {function}{}", after.replacen(from, to, 1));
            std::fs::write(&file, planted).unwrap();
            names.push(name);
        }
        write_workspace(&dir, &names);
        build(&dir);
        dir
    })
}

/// The report the check binary of `name` printed for `mode`.
fn report(name: &str, mode: &str) -> String {
    let _dir = workspace();
    let cluster = match name {
        "imixed" => Some("MixedCluster.cfg"),
        "iclass" => Some("ClassCluster.cfg"),
        _ => None,
    };
    let config = cluster.map(|file| {
        let path = cluster_fixtures().join(file);
        format!("--config={}", path.display())
    });
    let mut args = vec![mode, "--threads=2"];
    args.extend(config.as_deref());
    let output = check(name, &args);
    let error = String::from_utf8(output.stderr).unwrap();
    let printed = String::from_utf8(output.stdout).unwrap();
    assert!(!printed.is_empty(), "{name} {mode}: {error}");
    printed
}

#[test]
fn the_step_in_place_agrees_with_step_on_every_pair_the_checks_build() {
    for name in ["itable", "iswap", "iqueue", "imixed", "iclass"] {
        for mode in ["steps", "obligation_steps"] {
            let printed = report(name, mode);
            assert_eq!(line(&printed, "verdict"), "pass", "{name}: {printed}");
        }
    }
}

#[test]
fn a_step_in_place_that_differs_from_step_is_caught() {
    for (name, ..) in PLANTED {
        for mode in ["steps", "obligation_steps"] {
            let printed = report(name, mode);
            assert_eq!(line(&printed, "verdict"), "fail", "{name}: {printed}");
            let said = "step_in_place and step disagree";
            assert!(printed.contains(said), "{name} {mode}: {printed}");
        }
    }
}

/// The text of the function `name` of `code`.
fn function<'c>(code: &'c str, name: &str) -> &'c str {
    let start = code.find(&format!("fn {name}(")).unwrap();
    let end = start + code[start..].find("\n}\n").unwrap();
    &code[start..end]
}

/// No function of the table's step in place copies the node, which production sizes make large.
#[test]
fn the_step_in_place_of_the_table_copies_no_node() {
    let code = std::fs::read_to_string(workspace().join("itable/src/lib.rs")).unwrap();
    let (_, derived) = code.split_once("fn step_open_in_place").unwrap();
    assert!(
        !derived.contains("*s;") && !derived.contains("*s ="),
        "{derived}"
    );
    assert!(!derived.contains("s: Node"), "{derived}");
    let clear = function(&code, "step_clear_in_place");
    assert!(
        clear.contains("at_mut(&mut s.at, widen(e_slot))"),
        "{clear}"
    );
    assert!(clear.ends_with("s.fresh = false;\n    None"), "{clear}");
    let unchanged = "pub fn step(s: Node, e: Event) -> NodeOut {";
    assert!(code.contains(unchanged), "{code}");
}

/// A field an update writes is read before it, and a node the form has no assignments for is
/// computed and assigned whole.
#[test]
fn an_update_reads_the_node_as_it_was() {
    let code = std::fs::read_to_string(workspace().join("iswap/src/lib.rs")).unwrap();
    let swap = function(&code, "step_swap_in_place");
    let exchange = "core::mem::swap(&mut s.a, &mut s.b);";
    assert!(swap.contains(exchange), "{swap}");
    let turn = function(&code, "step_turn_in_place");
    let read = "let value = ";
    assert!(turn.find(read) < turn.find("if let Some(slot)"), "{turn}");
    let whole = function(&code, "step_whole_in_place");
    assert!(whole.contains("*s = clear_value;"), "{whole}");
}

/// The receipt of a core that steps in place claims it, and that of any other says nothing of it.
#[test]
fn the_receipt_claims_the_step_in_place() {
    let claims = "src/types/conformance_receipt/conformance_receipt_claims.rs";
    let text = |name: &str| std::fs::read_to_string(workspace().join(name).join(claims)).unwrap();
    assert!(text("itable_check").contains("**Step in place.**"));
    let (spec, dir) = spec_scratch("check_in_place_without", &machines());
    generate(&spec, &dir, "Table.cfg", "plain", &[]);
    let plain = std::fs::read_to_string(dir.join("plain_check").join(claims)).unwrap();
    assert!(!plain.contains("step_in_place"), "{plain}");
    assert!(!dir.join("plain_check/src/utils/both_steps.rs").exists());
}

/// What `gen --in_place` says of the table with `from` replaced by `to`, which it must refuse and
/// generate without the option.
fn refusal(name: &str, edits: &[(&str, &str)]) -> String {
    let (spec, out) = spec_scratch(&format!("in_place_refused_{name}"), &machines());
    let file = spec.join("Table.tla");
    let mut text = std::fs::read_to_string(&file).unwrap();
    for (from, to) in edits {
        assert!(text.contains(from), "{from}");
        text = text.replace(from, to);
    }
    std::fs::write(&file, text).unwrap();
    let gen_with = |flags: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_gen"))
            .args(flags)
            .args(["--skip_obligations", "--folder_out_name=refused"])
            .args([&spec, &spec.join("Table.cfg"), &out])
            .output()
            .unwrap()
    };
    let output = gen_with(&["--in_place"]);
    assert!(!output.status.success(), "{name}");
    assert!(!out.join("refused").exists(), "{name}");
    let plain = gen_with(&[]);
    let error = String::from_utf8(plain.stderr).unwrap();
    assert!(plain.status.success(), "{name}: {error}");
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_name_the_option_gives_is_refused() {
    let function = refusal("function", &[("First(s)", "Tell_in_place(s)")]);
    let said = "a definition printed as tell_in_place, the name --in_place gives a function";
    assert!(function.contains(said), "{function}");
    let ty = refusal(
        "type",
        &[
            (
                "\nNode == [",
                "\nOut == [none : Size]\nNode == [kept : Out, ",
            ),
            ("InitNode == [", "InitNode == [kept |-> [none |-> 0], "),
        ],
    );
    assert!(
        ty.contains("a type Out, the name --in_place gives the output"),
        "{ty}"
    );
}

#[test]
fn a_step_that_gives_more_than_a_node_and_an_output_is_refused() {
    let error = refusal("more", &[("out |->", "more |-> 0, out |->")]);
    let said = "a Step that gives another record than [node, out], with --in_place";
    assert!(error.contains(said), "{error}");
}
