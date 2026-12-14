// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The check crates generated from the cluster fixtures, built with cargo and run to the end
//! against `tla-rs`: α against `InitNode`, over every value of each small type and through its
//! inverse, step agreement on every distinct pair the exploration applies and on every pair the
//! obligations admit, and equal successor sets on every state, each failing on a bug planted in
//! the generated code; and the Synod example's bug control. A process of its own: it builds each
//! workspace outside the repository's, once.
#![cfg(test)]

#[path = "../../utils_tests/alpha_counts.rs"]
mod alpha_counts;
mod check_crate_bug_control;
mod check_crate_fixtures_edges;
mod check_crate_fixtures_pairs;
mod check_crate_fixtures_receipt;
#[path = "../../utils_tests/check_workspace.rs"]
mod check_workspace;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use alpha_counts::alpha_counts;
use check_workspace::{
    build, check, generate, line, number, scratch, succeeded, target, write_workspace,
};

/// `path` in `dir` with its first `from` replaced by `to`, which must occur.
fn plant(dir: &Path, path: &str, from: &str, to: &str) {
    let file = dir.join(path);
    let text = std::fs::read_to_string(&file).unwrap();
    let bug = text.replacen(from, to, 1);
    assert_ne!(bug, text, "{from} in {path}");
    std::fs::write(&file, bug).unwrap();
}

/// The workspace of `tiny`, `wide`, `mixed`, `tinybug`, `tinyinit`, `tinyalpha`, `tinydecode`,
/// `wideskip` and `widedecode`, generated and built once. `mixed` holds the shapes of values the others do not.
/// `tinybug` is `tiny` with two bugs in its generated core: from the count 0, `Bump` also flips
/// `acked`, and `Node::try_new` admits a `v` of 2. `tinyinit` is `tiny` with a bug in its generated
/// core: `TinyCluster::init` starts each node with the other's id. `tinyalpha` is `tiny` with three bugs in its
/// α: a message's `from` is always 0, a node's `me` is always 0, and the local event `Crash` is
/// tagged `Crush`. `tinydecode` is `tiny` with a bug in its inverse of α: an event `Push` takes
/// its `from` from its `to`. `wideskip` is `wide` with two bugs in its observers: step agreement
/// skips each state's first action, and the successor sets skip each state with an odd number of
/// actions. `widedecode` is `wide` with a bug in its inverse of α: a node's level -1 decodes as 0.
fn workspace() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = scratch("check_fixtures");
        generate(&dir, "TinyCluster.cfg", "tiny", &[]);
        generate(&dir, "WideCluster.cfg", "wide", &["--multiple_out_files"]);
        generate(&dir, "MixedCluster.cfg", "mixed", &[]);
        generate(&dir, "TinyCluster.cfg", "tinybug", &[]);
        plant(
            &dir,
            "tinybug/src/lib.rs",
            "r.v = narrow(1);",
            "r.v = narrow(1);\n            r.acked = !r.acked;",
        );
        plant(
            &dir,
            "tinybug/src/lib.rs",
            "(0..=1).contains(&v)",
            "(0..=2).contains(&v)",
        );
        generate(&dir, "TinyCluster.cfg", "tinyinit", &[]);
        plant(
            &dir,
            "tinyinit/src/lib.rs",
            "nodes: ID.map(init_node),",
            "nodes: ID.map(|p| init_node(1 - p)),",
        );
        generate(&dir, "TinyCluster.cfg", "tinyalpha", &[]);
        plant(
            &dir,
            "tinyalpha_check/src/alpha/message.rs",
            "(\"from\", from.alpha(oracle)?)",
            "(\"from\", Value::Int(0))",
        );
        plant(
            &dir,
            "tinyalpha_check/src/alpha/node.rs",
            "(\"me\", self.me().alpha(oracle)?)",
            "(\"me\", Value::Int(0))",
        );
        plant(
            &dir,
            "tinyalpha_check/src/alpha/local_event.rs",
            "(\"tag\", Value::str(\"Crash\"))",
            "(\"tag\", Value::str(\"Crush\"))",
        );
        generate(&dir, "TinyCluster.cfg", "tinydecode", &[]);
        plant(
            &dir,
            "tinydecode_check/src/decode/event.rs",
            "[\"tag\", \"to\", \"from\", \"v\"]",
            "[\"tag\", \"to\", \"to\", \"v\"]",
        );
        plant_wide(&dir);
        write_workspace(
            &dir,
            &[
                "tiny",
                "wide",
                "mixed",
                "tinybug",
                "tinyinit",
                "tinyalpha",
                "tinydecode",
                "wideskip",
                "widedecode",
            ],
        );
        build(&dir);
        dir
    })
}

/// Generates `wideskip` and `widedecode` into `dir`, each with its bugs.
fn plant_wide(dir: &Path) {
    generate(dir, "WideCluster.cfg", "wideskip", &[]);
    plant(
        dir,
        "wideskip_check/src/types/step_agreement/step_agreement_observer.rs",
        "for action in actions {",
        "for action in actions.iter().skip(1) {",
    );
    plant(
        dir,
        "wideskip_check/src/types/successor_sets/successor_sets_observer.rs",
        "self.check(state, actions);",
        "if actions.len() % 2 == 0 {\n            self.check(state, actions);\n        }",
    );
    generate(dir, "WideCluster.cfg", "widedecode", &[]);
    plant(
        dir,
        "widedecode_check/src/decode/node.rs",
        "i32::decode(&x1)?)",
        "i32::decode(&x1)?.max(0))",
    );
}

/// The report the check binary of `name` printed for `args`, and its exit code.
fn report(name: &str, args: &[&str]) -> (String, Option<i32>) {
    let _dir = workspace();
    let output = check(name, args);
    let printed = String::from_utf8(output.stdout).unwrap();
    (printed, output.status.code())
}

/// `printed`, the report of a complete run of `name`, found no disagreement and the invariants
/// violated that the fixture violates: tiny's `Agreed` is false in some states, which fails the
/// run.
fn agrees(name: &str, printed: &str, code: Option<i32>) {
    assert_eq!(line(printed, "ended"), "complete");
    assert!(!printed.contains("failure:"), "{printed}");
    let (violated, verdict, exit) = if name == "tiny" {
        ("Agreed", "fail", 1)
    } else {
        ("none", "pass", 0)
    };
    assert_eq!(line(printed, "violated"), violated);
    assert_eq!(line(printed, "verdict"), verdict);
    assert_eq!(code, Some(exit));
}

#[test]
fn the_fixture_clusters_explore_to_the_counts_of_tla_rs() {
    for (name, states, steps) in [("tiny", 612, 2340), ("wide", 1835, 6633)] {
        let (printed, code) = report(name, &["plain", "--threads=2"]);
        agrees(name, &printed, code);
        assert_eq!(number(&printed, "states"), states);
        assert_eq!(number(&printed, "steps"), steps);
    }
}

#[test]
fn every_pair_the_fixture_explorations_apply_agrees_with_step() {
    for name in ["tiny", "wide"] {
        let (printed, code) = report(name, &["steps", "--threads=3"]);
        agrees(name, &printed, code);
        let applied = number(&printed, "pairs applied");
        assert!(applied > 0);
        assert_eq!(number(&printed, "pairs checked"), applied);
    }
}

#[test]
fn a_bug_in_the_generated_step_fails_step_agreement_naming_both_results() {
    let (printed, code) = report("tinybug", &["steps", "--threads=1"]);
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    let failure = line(&printed, "failure");
    assert_eq!(failure, "step and Step disagree");
    for part in ["node: Node {", "event: Bump", "generated: [", "tla-rs: ["] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
}

#[test]
fn a_bound_ends_the_run_and_the_report_says_so() {
    let (printed, code) = report("wide", &["steps", "--threads=1", "--max_states=10"]);
    assert_eq!(code, Some(0), "{printed}");
    assert_eq!(line(&printed, "max states"), "10");
    assert_eq!(line(&printed, "ended"), "at the bound of 10 states");
    assert_eq!(number(&printed, "states"), 10);
}

#[test]
fn a_wrong_command_line_is_refused() {
    for args in [
        &[][..],
        &["sideways"],
        &["plain", "--threads=0"],
        &["plain", "--x"],
    ] {
        let _dir = workspace();
        let output = check("tiny", args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("usage: tiny_check"), "{error}");
    }
}

#[test]
fn another_model_is_refused() {
    let _dir = workspace();
    let config = check_workspace::repo()
        .join("crates/ultrastate_codegen/tests/fixtures/clusters/WideCluster.cfg");
    let model = format!("--config={}", config.display());
    let output = check("tiny", &["steps", &model]);
    assert_eq!(output.status.code(), Some(2));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.contains("the model's variables are nodes, net, seen"),
        "{error}"
    );
}

/// The `type` line of `name` in `printed`: its values, the values of its type, the distinct α
/// values and those in its TLA+ set.
fn counts(printed: &str, name: &str) -> String {
    line(printed, &format!("type {name}")).to_owned()
}

#[test]
fn alpha_of_the_fixtures_is_init_node_and_injective_over_every_small_type() {
    for name in ["tiny", "wide", "mixed"] {
        let (printed, code) = report(name, &["alpha"]);
        assert_eq!(code, Some(0), "{printed}");
        assert_eq!(line(&printed, "verdict"), "pass");
        let (nodes, types, skipped) = alpha_counts(name);
        assert_eq!(number(&printed, "init nodes"), nodes);
        for (ty, n, in_type) in types {
            let expected =
                format!("values {n}, expected {n}, distinct {n}, in type {in_type}, decoded {n}");
            assert_eq!(counts(&printed, ty), expected, "{printed}");
        }
        assert!(!printed.contains("states:"), "{printed}");
        for (ty, reason) in skipped {
            assert_eq!(line(&printed, &format!("skipped {ty}")), *reason);
        }
        assert_eq!(
            printed.matches("\nskipped ").count(),
            skipped.len(),
            "{printed}"
        );
    }
}

#[test]
fn a_constructor_that_admits_a_value_outside_its_type_fails_alpha_naming_the_count() {
    let (printed, code) = report("tinybug", &["alpha"]);
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    assert_eq!(
        counts(&printed, "Node"),
        "values 12, expected 8, distinct 12, in type 8, decoded 12"
    );
    for part in [
        "failure: Node: 12 values enumerated, of the 8 of its type",
        "failure: α of the Node Node { me: 0, v: 2, acked: false } is",
    ] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
}

#[test]
fn alpha_non_injective_unlike_init_node_or_outside_its_set_fails_naming_the_values() {
    let (printed, code) = report("tinyalpha", &["alpha"]);
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    assert_eq!(
        counts(&printed, "Node"),
        "values 8, expected 8, distinct 4, in type 8, decoded 4"
    );
    assert_eq!(
        counts(&printed, "Message"),
        "values 10, expected 10, distinct 6, in type 10, decoded 6"
    );
    assert_eq!(
        counts(&printed, "LocalEvent"),
        "values 4, expected 4, distinct 4, in type 3, decoded 3"
    );
    assert_eq!(
        counts(&printed, "Event"),
        "values 14, expected 14, distinct 14, in type 14, decoded 14"
    );
    for part in [
        "failure: α maps two values of Node to one",
        "first: Node { me: 0, v: 0, acked: false }",
        "second: Node { me: 1, v: 0, acked: false }",
        "failure: α maps two values of Message to one",
        "first: Push { to: 0, from: 0, v: 0 }",
        "second: Push { to: 0, from: 1, v: 0 }",
        "failure: α maps two values of Option<Message> to one",
        "second: Some(Push { to: 0, from: 1, v: 0 })",
        "failure: α of init_node(1) is not InitNode(1)",
        "generated: [",
        "tla-rs: [",
        "failure: α of the LocalEvent Crash is [tag |-> \"Crush\"], which is not in LocalEvent",
        "failure: decoding α of the Node Node { me: 1, v: 0, acked: false } gives Ok(Node { me: \
         0, v: 0, acked: false })",
        "failure: decoding α of the LocalEvent Crash gives Err(DecodeError { ty: \"LocalEvent\", \
         value: \"[tag |-> \\\"Crush\\\"]\", why: \"a tag the type lacks\" })",
    ] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
    assert!(!printed.contains("init_node(0)"), "{printed}");
    // The bugs in `from` and `me` also merge values of the types that hold a message or a node:
    // `NodeOut`, `MessageSet`, `Option<Message>` and `[Node; 2]`. Decoding α of a value fails to
    // give it back once for each type whose α is wrong: those six and `LocalEvent`.
    assert_eq!(printed.matches("failure:").count(), 15, "{printed}");
}

/// The generated tests of the fixture check crates pass, the release-only ones on the complete
/// exploration included: the fixtures' explorations are small.
#[test]
fn the_generated_tests_of_the_fixture_check_crates_pass() {
    let dir = workspace();
    let output = std::process::Command::new(env!("CARGO"))
        .args(["test", "--offline"])
        .args(["-p", "tiny_check", "-p", "wide_check", "-p", "mixed_check"])
        .args(["--", "--include-ignored"])
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target())
        .output()
        .unwrap();
    succeeded(&output, "cargo test");
    let printed = String::from_utf8_lossy(&output.stdout);
    for test in [
        "alpha_agrees_with_init_node_and_is_injective",
        "step_agrees_with_step_on_every_pair_the_obligations_admit",
        "step_agrees_with_step_on_every_pair_a_bounded_exploration_applies",
        "every_state_of_a_bounded_exploration_has_the_successors_of_tla_rs",
        "step_agrees_with_step_on_every_pair_the_complete_exploration_applies",
        "every_reachable_state_has_the_successors_of_tla_rs",
    ] {
        let passed = format!("test utils::run_tests::{test} ... ok");
        assert_eq!(printed.matches(&passed).count(), 3, "{printed}");
    }
    assert_eq!(
        printed.matches("6 passed; 0 failed").count(),
        3,
        "{printed}"
    );
}

#[test]
fn a_constructor_checks_a_domain_with_gaps_and_each_set_of_an_array() {
    let core = std::fs::read_to_string(workspace().join("mixed/src/lib.rs")).unwrap();
    let constructor = "        let valid = (0..=1).contains(&me)\n            && [1, 3].contains(&n)\n            \
                       && peers.iter().all(|&item0| (item0 & !3) == 0);";
    assert!(core.contains(constructor), "{core}");
}

#[test]
fn a_sequence_struct_builds_from_items_and_refuses_one_past_its_capacity() {
    let path = workspace().join("wide/src/types/message_seq2/mod.rs");
    let seq = std::fs::read_to_string(path).unwrap();
    for part in [
        "    /// The sequence of `items`; `None` when they number more than 2.\n    #[must_use]\n    \
         pub fn try_from_items(items: impl IntoIterator<Item = Message>) -> Option<Self> {",
        "            let slot = q.items.get_mut(usize::from(q.len))?;\n            *slot = x;\n",
    ] {
        assert!(seq.contains(part), "{part} in\n{seq}");
    }
}
