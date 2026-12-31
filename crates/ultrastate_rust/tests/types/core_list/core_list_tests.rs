// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rust::{CoreList, InstanceArg};

#[test]
fn test_parse_core_list_skips_comments_and_cluster_directives() {
    let text = "\
# lease core config
crate lease_core
instance mkConstants 2 10 3 100
cluster LeaseCluster
set grants
search covering
covered OneHolder
still computed
restart Reset
";
    let parsed = CoreList::parse(text).unwrap();
    assert_eq!(parsed.crate_name(), "lease_core");
    assert_eq!(parsed.constructor(), "mkConstants");
    assert_eq!(
        parsed.args(),
        &[
            InstanceArg::Int(2),
            InstanceArg::Int(10),
            InstanceArg::Int(3),
            InstanceArg::Int(100),
        ]
    );
    assert_eq!(parsed.extra_instances(), 0);
    assert_eq!(
        parsed.instance_gallina(),
        "Proof.Spec.mkConstants 2 10 3 100"
    );
}

#[test]
fn test_parse_core_list_bool_negative_and_extra_instances() {
    let text = "\
crate paxos_single_core
instance mkConstants 3 -1 1 false
instance mkConstants 5 2 2 true
";
    let parsed = CoreList::parse(text).unwrap();
    assert_eq!(
        parsed.args(),
        &[
            InstanceArg::Int(3),
            InstanceArg::Int(-1),
            InstanceArg::Int(1),
            InstanceArg::Bool(false),
        ]
    );
    assert_eq!(parsed.extra_instances(), 1);
    assert_eq!(
        parsed.instance_gallina(),
        "Proof.Spec.mkConstants 3 (-1) 1 false"
    );
}

#[test]
fn test_parse_core_list_refusals() {
    assert!(CoreList::parse("instance mkConstants 1\n")
        .unwrap_err()
        .to_string()
        .contains("missing required `crate` line"));
    assert!(CoreList::parse("crate foo\n")
        .unwrap_err()
        .to_string()
        .contains("missing required `instance` line"));
    assert!(CoreList::parse("crate foo\ncrate bar\ninstance mkC 1\n")
        .unwrap_err()
        .to_string()
        .contains("duplicate `crate` line"));
    assert!(CoreList::parse("crate 9bad\ninstance mkC 1\n")
        .unwrap_err()
        .to_string()
        .contains("invalid crate name"));
    assert!(CoreList::parse("crate foo\ninstance mkC 2147483648\n")
        .unwrap_err()
        .to_string()
        .contains("past i32"));
    assert!(CoreList::parse("crate foo\nunknown bar\ninstance mkC 1\n")
        .unwrap_err()
        .to_string()
        .contains("unknown directive"));
    assert_eq!(InstanceArg::Int(0).to_gallina(), "0");
    assert!(CoreList::parse("\n\nunknown x\n")
        .unwrap_err()
        .to_string()
        .contains("core.txt:3"));
    for bad in ["_", "9mk", "mk-bad"] {
        assert!(
            CoreList::parse(&format!("crate foo\ninstance {bad} 1\n"))
                .unwrap_err()
                .to_string()
                .contains("invalid constructor name"),
            "{bad}"
        );
    }
    for good in ["_mk", "a_b", "a'b"] {
        assert_eq!(
            CoreList::parse(&format!("crate foo\ninstance {good} 1\n"))
                .unwrap()
                .constructor(),
            good
        );
    }
}
