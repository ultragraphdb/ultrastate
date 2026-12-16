// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The Synod priest without its cluster, generated for 100,001 ballots: more messages than an
//! index numbers, and more ballots and local events than a constant lists. A driver compiled
//! against the crate with debug assertions takes one priest through a ballot near the bound; each
//! state and message equals `tla-rs`'s for the same events. The process holds the model.
#![cfg(test)]

#[path = "../../utils_tests/spec_scratch.rs"]
mod spec_scratch;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use spec_scratch::spec_scratch;
use ultrastate_tla::{TlaModel, Value};

/// The model: the events of one priest, his state after each of them and the message it sends,
/// as integers.
const MODEL: &str = r#"---- MODULE Large ----
EXTENDS SynodPriest, Sequences
Events == <<
  [tag |-> "TryNewBallot", b |-> 100000],
  [tag |-> "TryNewBallot", b |-> 99999],
  [tag |-> "SendNextBallot", to |-> 2],
  [tag |-> "NextBallot", to |-> 0, b |-> 99999],
  [tag |-> "SendLastVote"],
  [tag |-> "LastVote", to |-> 0, b |-> 99999, pst |-> 1, vbal |-> 99996, vdec |-> 0],
  [tag |-> "LastVote", to |-> 0, b |-> 99999, pst |-> 2, vbal |-> 99998, vdec |-> 1],
  [tag |-> "StartPolling", q |-> {1, 2}, d |-> 0],
  [tag |-> "SendBeginBallot", to |-> 1],
  [tag |-> "BeginBallot", to |-> 0, b |-> 99998, d |-> 0],
  [tag |-> "BeginBallot", to |-> 0, b |-> 99999, d |-> 1],
  [tag |-> "SendVoted"],
  [tag |-> "Voted", to |-> 0, b |-> 99999, pst |-> 1],
  [tag |-> "Voted", to |-> 0, b |-> 99999, pst |-> 2],
  [tag |-> "Succeed"],
  [tag |-> "NextBallot", to |-> 0, b |-> 100000],
  [tag |-> "Forget"]
>>
Bit(b) == IF b THEN 1 ELSE 0
Shown(s) ==
  <<s.outcome, s.lastTried, s.prevBal, s.prevDec, s.nextBal, Cardinality(s.quorum),
    Cardinality(s.voters), s.decree, Bit(s.prevVotes[2].got), s.prevVotes[2].bal,
    s.prevVotes[2].dec>>
Sent(out) ==
  IF Len(out) = 0 THEN <<>>
  ELSE <<out[1].to, IF out[1].tag = "Success" THEN -1 ELSE out[1].b>>
S1 == Step(InitNode(0), Events[1])
S2 == Step(S1.node, Events[2])
S3 == Step(S2.node, Events[3])
S4 == Step(S3.node, Events[4])
S5 == Step(S4.node, Events[5])
S6 == Step(S5.node, Events[6])
S7 == Step(S6.node, Events[7])
S8 == Step(S7.node, Events[8])
S9 == Step(S8.node, Events[9])
S10 == Step(S9.node, Events[10])
S11 == Step(S10.node, Events[11])
S12 == Step(S11.node, Events[12])
S13 == Step(S12.node, Events[13])
S14 == Step(S13.node, Events[14])
S15 == Step(S14.node, Events[15])
S16 == Step(S15.node, Events[16])
S17 == Step(S16.node, Events[17])
Row(r) == Shown(r.node) \o Sent(r.out)
Rows == <<Row(S1), Row(S2), Row(S3), Row(S4), Row(S5), Row(S6), Row(S7), Row(S8), Row(S9),
          Row(S10), Row(S11), Row(S12), Row(S13), Row(S14), Row(S15), Row(S16), Row(S17)>>
====
"#;

/// The configuration of the model.
const CONFIG: &str = "CONSTANTS\n  N = 3\n  MaxBallot = 100000\n  MaxDecree = 1\n  Buggy = FALSE\n";

/// The driver: the same events, and a line for each step as `Rows` gives it.
const DRIVER: &str = r#"
use large::{BALLOT, Event, MessageCase, init_node, step};

fn main() {
    assert_eq!(BALLOT, 0..=100_000);
    assert_eq!(Event::next_ballot(0, 100_001), None);
    let events = [
        Event::try_new_ballot(100_000),
        Event::try_new_ballot(99_999),
        Event::send_next_ballot(2),
        Event::next_ballot(0, 99_999),
        Some(Event::send_last_vote()),
        Event::last_vote(0, 99_999, 1, 99_996, 0),
        Event::last_vote(0, 99_999, 2, 99_998, 1),
        Event::start_polling(0b110, 0),
        Event::send_begin_ballot(1),
        Event::begin_ballot(0, 99_998, 0),
        Event::begin_ballot(0, 99_999, 1),
        Some(Event::send_voted()),
        Event::voted(0, 99_999, 1),
        Event::voted(0, 99_999, 2),
        Some(Event::succeed()),
        Event::next_ballot(0, 100_000),
        Some(Event::forget()),
    ];
    let mut s = init_node(0);
    for event in events {
        let r = step(s, event.unwrap());
        s = r.node();
        let vote = s.prev_votes()[2];
        let mut row = vec![
            s.outcome(), s.last_tried(), s.prev_bal(), s.prev_dec(), s.next_bal(),
            s.quorum().count_ones() as i32, s.voters().count_ones() as i32, s.decree(),
            i32::from(vote.got()), vote.bal(), vote.dec(),
        ];
        if let Some(message) = r.out() {
            row.extend(match message.case() {
                MessageCase::NextBallot { to, b }
                | MessageCase::LastVote { to, b, .. }
                | MessageCase::BeginBallot { to, b, .. }
                | MessageCase::Voted { to, b, .. } => [i32::from(to), i32::from(b)],
                MessageCase::Success { to, .. } => [i32::from(to), -1],
            });
        }
        let row: Vec<String> = row.iter().map(i32::to_string).collect();
        println!("{}", row.join(" "));
    }
}
"#;

/// The standard output of the run `output`, which must succeed.
fn succeeded(output: Output, what: &str) -> String {
    assert!(
        output.status.success(),
        "{what}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The output of the driver compiled against the crate in `out`.
fn drive(out: &Path) -> String {
    let rustc = |args: &[&str], file: &Path| {
        Command::new("rustc")
            .args(["--edition", "2021", "-C", "debug-assertions=on"])
            .args(["-D", "warnings"])
            .args(args)
            .arg("--out-dir")
            .arg(out)
            .arg(file)
            .output()
            .unwrap()
    };
    let lib = out.join("large/src/lib.rs");
    let built = rustc(&["--crate-type", "lib", "--crate-name", "large"], &lib);
    let _crate = succeeded(built, "the crate");
    let source = out.join("driver.rs");
    std::fs::write(&source, DRIVER).unwrap();
    let rlib = format!("large={}", out.join("liblarge.rlib").display());
    let _driver = succeeded(rustc(&["--extern", &rlib], &source), "the driver");
    let run = Command::new(out.join("driver")).output().unwrap();
    succeeded(run, "the driver's run")
}

/// The integers of the tuple `value`.
fn row(value: &Value) -> Vec<i32> {
    let Value::Tuple(items) = value else {
        panic!("not a tuple: {value}");
    };
    items.iter().map(|item| item.as_int().unwrap()).collect()
}

#[test]
fn steps_as_the_specification_does_at_100000_ballots() {
    let example =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/paxos/paxos_single");
    let (spec, out) = spec_scratch("large", &example.join("spec"));
    let config = spec.join("Large.cfg");
    std::fs::write(spec.join("Large.tla"), MODEL).unwrap();
    std::fs::write(&config, CONFIG).unwrap();
    let generated = Command::new(env!("CARGO_BIN_EXE_gen"))
        .args([
            "--skip_obligations",
            "--multiple_out_files",
            "--folder_out_name=large",
        ])
        .args([&spec, &config, &out])
        .output()
        .unwrap();
    let _report = succeeded(generated, "gen");
    let read = |file: &str| std::fs::read_to_string(out.join("large/src").join(file)).unwrap();
    assert!(!read("constants.rs").contains("LOCAL_EVENT"));
    assert!(read("lib.rs").contains("It leaves out the list of the values of `LocalEvent`"));
    // The integers are stored as `i32`, and `i32::from` converts none of them.
    assert!(read("lib.rs").contains("#![expect(\n    clippy::useless_conversion,"));

    let model = TlaModel::load(&config).unwrap();
    let rows = model
        .eval_definition(model.module().definition("Rows").unwrap())
        .unwrap();
    let Value::Tuple(rows) = rows else {
        panic!("Rows is not a tuple: {rows}");
    };
    let expected: Vec<Vec<i32>> = rows.iter().map(row).collect();
    let got: Vec<Vec<i32>> = drive(&out)
        .lines()
        .map(|line| line.split(' ').map(|word| word.parse().unwrap()).collect())
        .collect();
    assert_eq!(expected.len(), 17);
    assert_eq!(got, expected);
    // The ballot was won with the decree of the latest vote reported, then forgotten.
    assert_eq!(expected[14][..5], [1, 99_999, 99_999, 1, 99_999]);
}
