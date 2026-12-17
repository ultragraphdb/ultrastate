// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

use crate::utils_tests::{three_ports, Votes};

/// The program with these arguments, its output captured.
fn program(arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_election_node"));
    let _configured: &mut Command = command
        .args(arguments)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// Stops the program, as a crash would.
fn crash(mut child: Child) {
    child.kill().unwrap();
    assert!(!child.wait().unwrap().success());
}

#[test]
fn two_programs_elect_the_first_to_campaign() {
    let votes = Votes::new("programs");
    let (folder, port) = (votes.path().to_str().unwrap(), three_ports().to_string());
    let mut zero = program(&["0", folder, &port]).spawn().unwrap();
    let mut lines = BufReader::new(zero.stdout.take().unwrap()).lines();
    assert_eq!(lines.next().unwrap().unwrap(), "node 0: has not voted");
    let voted = lines.next().unwrap().unwrap();
    assert_eq!(voted, "node 0: voted for 0, has the votes of 0");

    let one = program(&["1", folder, &port]).spawn().unwrap();
    let last = lines
        .map(Result::unwrap)
        .find(|line| line.contains("LEADS"));
    assert_eq!(
        last.unwrap(),
        "node 0: voted for 0, has the votes of 0 1, LEADS"
    );
    crash(zero);
    crash(one);
    assert_eq!(std::fs::read_to_string(votes.vote(1)).unwrap(), "0");
}

#[test]
fn wrong_arguments_print_the_usage() {
    for arguments in [
        &[][..],
        &["0"],
        &["x", "."],
        &["0", ".", "x"],
        &["0", ".", "1", "2"],
    ] {
        let output = program(arguments).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("usage: "));
    }
}

#[test]
fn a_node_that_cannot_run_names_the_error() {
    let output = program(&["3", "."]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let error = String::from_utf8(output.stderr).unwrap();
    assert_eq!(error, "election_node: the election has no node 3\n");
}
