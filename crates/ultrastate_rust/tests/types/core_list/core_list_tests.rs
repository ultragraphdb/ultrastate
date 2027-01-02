// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use ultrastate_rust::{CoreList, InstanceArg, SearchMode, StillMode};

#[test]
fn test_parse_core_list_parses_cluster_directives_and_skips_restart() {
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
    let cl = parsed.cluster();
    assert_eq!(cl.cluster_name(), Some("LeaseCluster"));
    assert_eq!(cl.set_vars(), &["grants".to_owned()]);
    assert_eq!(cl.search_mode(), Some(SearchMode::Covering));
    assert_eq!(cl.covered(), &["OneHolder".to_owned()]);
    assert_eq!(cl.still_mode(), Some(&StillMode::Computed));
    let mut explored = BTreeSet::new();
    let _ins = explored.insert("OneHolder".to_owned());
    cl.validate_for_covering(true, true, &explored).unwrap();
    assert!(cl
        .validate_for_covering(false, true, &explored)
        .unwrap_err()
        .to_string()
        .contains("cluster specification"));
    assert!(cl
        .validate_for_covering(true, false, &explored)
        .unwrap_err()
        .to_string()
        .contains("history variable"));
    assert!(cl
        .validate_for_covering(true, true, &BTreeSet::new())
        .unwrap_err()
        .to_string()
        .contains("OneHolder_explored"));
}

#[test]
fn test_parse_core_list_cluster_refusals() {
    let cases = [
        (
            "crate c\ninstance mkC 1\ncluster A\ncluster B\n",
            "duplicate `cluster`",
        ),
        ("crate c\ninstance mkC 1\nset a\nset a\n", "duplicate `set`"),
        (
            "crate c\ninstance mkC 1\nsearch maybe\n",
            "`full` or `covering`",
        ),
        (
            "crate c\ninstance mkC 1\ncovered P\n",
            "`covered` requires `search covering`",
        ),
        (
            "crate c\ninstance mkC 1\nsearch covering\nstill bad\n",
            "`still` expects",
        ),
        (
            "crate c\ninstance mkC 1\nsearch covering\nstill proved extra\n",
            "`still` expects",
        ),
        (
            "crate c\ninstance mkC 1\nsearch full\nsearch covering\n",
            "duplicate `search`",
        ),
        (
            "crate c\ninstance mkC 1\nsearch covering\ncovered P\ncovered P\n",
            "duplicate `covered`",
        ),
        (
            "crate c\ninstance mkC 1\nsearch covering\nstill computed\nstill computed\n",
            "duplicate `still`",
        ),
        (
            "crate c\ninstance mkC 1\ncluster 1bad\n",
            "invalid cluster name",
        ),
        (
            "crate c\ninstance mkC 1\ncluster a-b\n",
            "invalid cluster name",
        ),
        (
            "crate c\ninstance mkC 1\nsearch covering\nstill invariant 1bad\n",
            "`still` expects",
        ),
        (
            "crate c\ninstance mkC 1\nsearch full extra\n",
            "`full` or `covering`",
        ),
    ];
    for (text, needle) in cases {
        let err = CoreList::parse(text).unwrap_err().to_string();
        assert!(err.contains(needle), "{needle} not in {err}");
    }
}

#[test]
fn test_parse_core_list_still_and_cluster_idents() {
    for good in ["_c", "a_b", "a'b"] {
        let parsed =
            CoreList::parse(&format!("crate c\ninstance mkC 1\ncluster {good}\n")).unwrap();
        assert_eq!(parsed.cluster().cluster_name(), Some(good));
    }
    let proved =
        CoreList::parse("crate c\ninstance mkC 1\nsearch covering\nstill proved\n").unwrap();
    assert_eq!(proved.cluster().still_mode(), Some(&StillMode::Proved));
    let inv =
        CoreList::parse("crate c\ninstance mkC 1\nsearch covering\nstill invariant Inv\n").unwrap();
    assert_eq!(
        inv.cluster().still_mode(),
        Some(&StillMode::Invariant("Inv".to_owned()))
    );
    assert!(inv
        .cluster()
        .validate_for_covering(true, true, &BTreeSet::new())
        .unwrap_err()
        .to_string()
        .contains("still invariant Inv"));
    let no_still = CoreList::parse("crate c\ninstance mkC 1\nsearch covering\n").unwrap();
    assert!(no_still
        .cluster()
        .validate_for_covering(true, true, &BTreeSet::new())
        .unwrap_err()
        .to_string()
        .contains("requires a `still proved` or `still computed` line"));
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
