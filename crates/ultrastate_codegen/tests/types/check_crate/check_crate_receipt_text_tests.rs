// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the generated receipt says of the definitions the configuration replaces.

use crate::utils_tests::{fixture, run_gen, spec_scratch, stderr, synod_spec};

/// The gaps of the receipt that `gen` prints for `RichCluster` with `NodeOut`'s capacity written
/// as `capacity` and `lines` added to the configuration.
fn rich_gaps(case: &str, capacity: &str, lines: &str) -> String {
    let (spec, out) = spec_scratch(&format!("receipt_gaps_{case}"), &fixture("clusters"));
    let node = std::fs::read_to_string(spec.join("RichNode.tla")).unwrap();
    let written = "out : BSeq(Message, 1)]";
    assert!(node.contains(written));
    let node = node.replace(written, &format!("out : BSeq(Message, {capacity})]"));
    let node = node.replace("NodeOut ==", "Cap == 1\nOther == 1\nNodeOut ==");
    std::fs::write(spec.join("RichNode.tla"), node).unwrap();
    let config = std::fs::read_to_string(spec.join("RichCluster.cfg")).unwrap();
    std::fs::write(spec.join("RichCluster.cfg"), format!("{config}{lines}")).unwrap();
    let output = run_gen(&[
        "--skip_obligations",
        "--check_crate",
        "--folder_out_name=rich",
        spec.to_str().unwrap(),
        spec.join("RichCluster.cfg").to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    std::fs::read_to_string(
        out.join("rich_check/src/types/conformance_receipt/conformance_receipt_gaps.rs"),
    )
    .unwrap()
}

#[test]
fn the_receipt_says_whether_the_specification_or_a_replacement_gives_the_outbox_its_capacity() {
    let of_text = "comes from the specification's `NodeOut`, and the obligations";
    let of_other = "comes from another replaced definition, which the specification's `NodeOut`";
    for (case, capacity, lines, says, other) in [
        ("text", "1", "", of_text, of_other),
        ("aside", "1", "CONSTANT Other = 2\n", of_text, of_other),
        ("value", "Cap", "CONSTANT Cap = 2\n", of_other, of_text),
    ] {
        let gaps = rich_gaps(case, capacity, lines);
        // A line of a string literal that continues on the next ends in a backslash.
        let words = gaps.replace('\\', " ");
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains(says), "{case}: {words}");
        assert!(!words.contains(other), "{case}: {words}");
    }
}

/// Synod's configuration replaces `Ballot` of `Voting`, and here also a `Status` added to it:
/// the receipt names both as definitions the core does not read, and α still looks the values of
/// the priest's own `Status` up in its set.
#[test]
fn a_replaced_definition_of_another_module_leaves_the_core_s_of_that_name() {
    let (spec, out) = spec_scratch("receipt_of_another_module", &synod_spec());
    let edit = |file: &str, old: &str, new: &str| {
        let path = spec.join(file);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains(old), "{old} in {file}");
        std::fs::write(&path, text.replacen(old, new, 1)).unwrap();
    };
    let line = "Ballot <-[Voting] MCBallot";
    edit(
        "lib/Voting.tla",
        "\nBallot ==",
        "\nStatus == {1}\nBallot ==",
    );
    edit(
        "config/MCSynodCluster.cfg",
        line,
        "Ballot <-[Voting] MCBallot\n  Status <-[Voting] MCBallot",
    );
    let output = run_gen(&[
        "--skip_obligations",
        "--check_crate",
        "--folder_out_name=synod",
        spec.to_str().unwrap(),
        spec.join("config/MCSynodCluster.cfg").to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let check = out.join("synod_check/src");
    let gaps = std::fs::read_to_string(
        check.join("types/conformance_receipt/conformance_receipt_gaps.rs"),
    )
    .unwrap();
    for replaced in [line, "Status <-[Voting] MCBallot"] {
        assert!(
            gaps.contains(&format!("The definition that `{replaced}` replaces,")),
            "{replaced} in\n{gaps}"
        );
    }
    assert!(gaps.contains("the generated core does not."), "{gaps}");
    assert!(!gaps.contains("both follow"), "{gaps}");
    let status = std::fs::read_to_string(check.join("values/status.rs")).unwrap();
    assert!(status.contains("Some(\"Status\")"), "{status}");
}
