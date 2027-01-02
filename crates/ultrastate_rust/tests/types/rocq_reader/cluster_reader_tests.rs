// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_rust::{
    ClusterSchema, CoreDomains, CoreList, CoreShape, HistoryKind, RocqReader, RocqTool,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

struct ReaderCase {
    rel: &'static str,
    core_txt: &'static str,
    n_nodes: usize,
    want_props: &'static [&'static str],
    want_decided: &'static [&'static str],
    spec_eqb: bool,
    has_bits: bool,
}

fn reader_cases() -> [ReaderCase; 4] {
    [
        ReaderCase {
            rel: "conformance/fixtures/rocq/counter/rocq",
            core_txt: "crate counter_core\ncluster CounterCluster\nset full\ninstance mkConstants 2 2\n",
            n_nodes: 2,
            want_props: &["HeardOfFull", "FullIsFull"],
            want_decided: &["FullIsFull"],
            spec_eqb: true,
            has_bits: false,
        },
        ReaderCase {
            rel: "examples/paxos/paxos_single/rocq",
            core_txt: "crate paxos_single_core\ncluster SynodCluster\nset votes\nsearch covering\ncovered Consistent\nstill proved\ninstance mkConstants 3 1 1 false\n",
            n_nodes: 3,
            want_props: &["Consistent", "OutcomeChosen"],
            want_decided: &["Consistent", "OutcomeChosen"],
            spec_eqb: false,
            has_bits: true,
        },
        ReaderCase {
            rel: "examples/paxos/paxos_multi/rocq",
            core_txt: "crate paxos_multi_core\ncluster ParliamentCluster\nset votes\ninstance mkConstants 3 1 1 1 false\n",
            n_nodes: 3,
            want_props: &["Consistent", "OutcomeChosen", "Ordering"],
            want_decided: &["Consistent", "OutcomeChosen", "Ordering"],
            spec_eqb: false,
            has_bits: true,
        },
        ReaderCase {
            rel: "examples/vsr/rocq",
            core_txt: "crate vsr_core\ncluster VsrCluster\ninstance mkConstants 3 1 1 1 1 1 2 true false\n",
            n_nodes: 3,
            want_props: &[
                "CommitInLog",
                "CommittedAgree",
                "CommittedKept",
                "CommittedSurvives",
            ],
            want_decided: &[
                "CommitInLog",
                "CommittedAgree",
                "CommittedKept",
                "CommittedSurvives",
            ],
            spec_eqb: false,
            has_bits: true,
        },
    ]
}

fn verify_reader_case(root: &std::path::Path, case: &ReaderCase) {
    let folder = root.join(case.rel);
    let core_list = CoreList::parse(case.core_txt).unwrap();
    let tool = RocqTool::find(&folder, None, None).unwrap();
    let (spec, cluster) = RocqReader::new(tool)
        .read_with_cluster(&folder, &core_list)
        .unwrap();
    let cluster = cluster.unwrap_or_else(|| panic!("{}: missing cluster", case.rel));
    assert_eq!(cluster.properties_order(), case.want_props, "{}", case.rel);
    assert_eq!(
        cluster.decided_properties(),
        case.want_props,
        "{}",
        case.rel
    );
    let got_explored: Vec<&str> = cluster
        .explored_properties()
        .iter()
        .map(String::as_str)
        .collect();
    let mut sorted_want_exp: Vec<&str> = case.want_decided.to_vec();
    sorted_want_exp.sort_unstable();
    assert_eq!(got_explored, sorted_want_exp, "{}", case.rel);
    assert_eq!(cluster.spec_has_node_eqb(), case.spec_eqb, "{}", case.rel);
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core_list).unwrap();
    let schema = ClusterSchema::analyze(&spec, &cluster, &shape, &domains, &core_list)
        .unwrap_or_else(|e| panic!("{}: schema error: {e}", case.rel));
    assert_eq!(schema.node_count(), case.n_nodes, "{}", case.rel);
    assert_eq!(schema.node_has_bits(), case.has_bits, "{}", case.rel);
    assert_eq!(schema.histories().len(), 1, "{}", case.rel);
    if case.rel.contains("vsr") {
        assert!(matches!(
            schema.histories()[0].kind(),
            HistoryKind::Seq { .. }
        ));
    } else {
        assert!(matches!(
            schema.histories()[0].kind(),
            HistoryKind::Set { .. }
        ));
    }
}

#[test]
fn test_read_cluster_and_schema_four_real_specs() {
    if !crate::utils_tests::has_rocq("test_read_cluster_and_schema_four_real_specs") {
        return;
    }
    let root = repo_root();
    for case in &reader_cases() {
        verify_reader_case(&root, case);
    }
}
