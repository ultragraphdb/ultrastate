// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_receipts::Command;

fn parse(text: &str) -> Command {
    let args: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
    Command::parse(&args, Path::new("/c")).unwrap()
}

fn refused(text: &str) -> String {
    let args: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
    Command::parse(&args, Path::new("/c"))
        .unwrap_err()
        .to_string()
}

#[test]
fn parses_all_six_cluster_gate_commands() {
    assert!(matches!(
        parse("--root /r gate --covering --files /f examples/a"),
        Command::GateCovering { .. }
    ));
    assert!(matches!(
        parse("--root /r gate --covering --self-test"),
        Command::GateCoveringSelfTest { .. }
    ));
    assert!(matches!(
        parse("--root /r gate --states --files /f --explorer /e examples/a"),
        Command::GateStates { .. }
    ));
    assert!(matches!(
        parse("--root /r gate --states --files /f --cargo /cg examples/a"),
        Command::GateStates { .. }
    ));
    assert!(matches!(
        parse("--root /r gate --states --self-test"),
        Command::GateStatesSelfTest { .. }
    ));
    assert!(matches!(
        parse("--root /r gate --cluster --files /f --cargo /cg examples/a"),
        Command::GateCluster { .. }
    ));
    assert!(matches!(
        parse("--root /r gate --cluster --self-test"),
        Command::GateClusterSelfTest { .. }
    ));
}

#[test]
fn refuses_invalid_mode_and_flag_combinations() {
    assert!(refused("--root /r gate --core --cluster --files /f a").contains("only one of"));
    assert!(refused("--root /r gate --covering --states --files /f a").contains("only one of"));
    assert_eq!(
        refused("--root /r gate --cluster --files /f --explorer /e a"),
        "gate --cluster does not take --explorer"
    );
    assert_eq!(
        refused("--root /r gate --cluster --self-test --explorer /e"),
        "gate --cluster does not take --explorer"
    );
    assert_eq!(
        refused("--root /r gate --states --files /f --explorer /e --cargo /cg a"),
        "gate --states does not take both --explorer and --cargo"
    );
    assert_eq!(
        refused("--root /r gate --states --self-test --explorer /e"),
        "gate --states --self-test takes no folder, no --files and no --explorer"
    );
    assert_eq!(
        refused("--root /r gate --covering --files /f --cargo /cg a"),
        "gate --covering does not take --cargo"
    );
    assert_eq!(
        refused("--root /r gate --covering --files /f --explorer /e a"),
        "gate --covering does not take --explorer"
    );
    assert_eq!(
        refused("--root /r gate --core --files /f --cargo /cg a"),
        "gate --core does not take --cargo"
    );
    assert_eq!(
        refused("--root /r gate --core --files /f --explorer /e a"),
        "gate --core does not take --explorer"
    );
    assert_eq!(
        refused("--root /r gate --cargo /cg a"),
        "--cargo goes with --states or --cluster"
    );
    assert_eq!(
        refused("--root /r gate --explorer /e a"),
        "--explorer goes with --states"
    );
    assert_eq!(
        refused("--root /r gate --covering a"),
        "gate --covering requires --files DIR"
    );
    assert_eq!(
        refused("--root /r gate --states --files /f"),
        "gate --states takes one folder"
    );
    assert_eq!(
        refused("--root /r gate --cluster --files /f a b"),
        "gate --cluster takes one folder"
    );
    assert_eq!(
        refused("--root /r gate --cluster --files /f --rustc rc a"),
        "gate --cluster does not take --rustc"
    );
    assert_eq!(
        refused("--root /r gate --covering --files /f --only x a"),
        "gate --covering does not take --only"
    );
    assert_eq!(
        refused("--root /r gate --states --files /f --cases c a"),
        "gate --states does not take --cases"
    );
}
