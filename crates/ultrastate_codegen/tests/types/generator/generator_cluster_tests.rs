// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;
use std::process::Output;

use paxos_single::{Action, SynodCluster};
use ultrastate_codegen::Generator;

use crate::utils_tests::{
    assert_code_contains, body, code_find, committed_crate, fixture, run_gen, spec_scratch, stderr,
    synod_model,
};

#[test]
fn the_synod_cluster_is_generated_with_its_claims() {
    let generated = Generator::new(synod_model(), true).generate().unwrap();
    let cluster = generated.cluster().unwrap();
    assert_eq!(
        (cluster.name(), cluster.source_module()),
        ("SynodCluster", "SynodCluster")
    );
    let types: Vec<&str> = cluster.types().iter().map(|t| t.name()).collect();
    assert_eq!(types, ["MessageSet", "BallotDecreeSet", "Action"]);
    let impls: Vec<&str> = cluster.impls().iter().map(|(s, _)| s.as_str()).collect();
    assert_eq!(impls, ["actions", "next", "claims"]);
    assert_eq!(cluster.claims(), ["Consistent"]);
    assert_eq!(cluster.left(), ["TypeOK", "OutcomeChosen", "VotingSpec"]);
    assert!(cluster.events().is_none());
    assert!(cluster.state().contains("pub struct SynodCluster {"));
    assert!(!generated.types().iter().any(|t| t.name() == "MessageSet"));
    let lib = body(&std::fs::read_to_string(committed_crate().join("src/lib.rs")).unwrap());
    let doc = crate_doc(&lib);
    for text in [
        "The crate holds the cluster of `SynodCluster.tla` too: its state `SynodCluster`",
        "The invariant `Consistent` is a method of the state.",
        "The checks decide `TypeOK`, `OutcomeChosen`, `VotingSpec`, which the crate does not.",
    ] {
        assert!(doc.contains(text), "{text}\n{doc}");
    }
}

/// The crate docs of `lib`, one line.
fn crate_doc(lib: &str) -> String {
    lib.lines()
        .filter_map(|l| l.strip_prefix("//! "))
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_wide_cluster_has_its_types_and_names_its_claims() {
    let (spec, dir) = spec_scratch("cluster_wide_doc", &fixture("clusters"));
    let cfg = spec.join("WideCluster.cfg");
    let output = run_gen(&[
        "--folder_out_name=wide",
        spec.to_str().unwrap(),
        cfg.to_str().unwrap(),
        dir.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let lib = body(&std::fs::read_to_string(dir.join("wide/src/lib.rs")).unwrap());
    let doc = crate_doc(&lib);
    for text in [
        "The invariants `Shared`, `Apart`, `Fresh`, `Heard`, `Raised`, `Bounded`, `Tuples` are \
         methods of the state.",
        "The checks decide `TypeOK`, `Odd`, `Whole`, `Past`, `Computed`, `Mixed`, `NotTuple`, \
         `Arity`, `Truth`, `Across`, `InIds`, which the crate does not.",
    ] {
        assert!(doc.contains(text), "{text}\n{doc}");
    }
    for code in [
        "pub const LOCAL: [Event; 2]",
        "pub struct TupleSet {\n    /// The bits, `32` to a word.\n    words: [u32; 1],",
        "pub struct TupleSet2 {\n    /// The bits, `16` to a word.\n    words: [u16; 1],",
        "if (-1..=1).contains(&x0) && (0..=5).contains(&x1) && x2 == 7 {\n            usize::try_from((x0 + 1) * 6 + x1).ok()",
        "i32::try_from(at(&self.seen, p).len()).unwrap_or(i32::MAX) <= 3",
        ".all(|y| (x.0 <= 2) && (x.1 >= 2) && (!(x.0 == y.0) || ((x.1 - y.1) <= 2)))",
        "for m in r.out.iter() {\n            net = net.with(m);",
        "if r.node == at(&self.nodes, p) && r.out.iter().all(|m| self.net.contains(m)) {",
    ] {
        assert_code_contains(&lib, code);
    }
}

/// The body of the committed cluster's file `file`.
fn cluster_file(file: &str) -> String {
    let path = committed_crate().join("src/cluster").join(file);
    body(&std::fs::read_to_string(path).unwrap())
}

#[test]
fn next_is_the_action_with_its_guard_and_updates() {
    let next = cluster_file("synod_cluster_next.rs");
    for line in [
        "let r = step(at(&self.nodes, p), e);",
        "if r.node == at(&self.nodes, p) && r.out.is_none_or(|m| self.net.contains(m)) {",
        "*slot_2 = old.with((i32::from(r.node.prev_bal), i32::from(r.node.prev_dec)));",
        "if let Some(slot) = at_mut(&mut nodes, p) {",
        "net = net.with(m);",
        "Some(Self { nodes, net, votes })",
    ] {
        assert_code_contains(&next, line);
    }
}

#[test]
fn the_actions_are_the_local_events_then_the_deliveries() {
    let actions = cluster_file("synod_cluster_actions.rs");
    let local = code_find(&actions, "LOCAL_EVENT.into_iter()").unwrap();
    let delivered = code_find(&actions, "net.iter()").unwrap();
    assert!(local < delivered, "{actions}");
    assert_code_contains(
        &actions,
        "| Message(MessageCase::Success { to, .. }) => i32::from(to),",
    );
    let init = SynodCluster::init();
    let all: Vec<Action> = init.actions().collect();
    assert_eq!(all.len(), 3 * paxos_single::LOCAL_EVENT.len());
    assert_eq!(
        (all[0].node(), all[0].event()),
        (0, paxos_single::LOCAL_EVENT[0])
    );
    assert!(init.consistent() && init.net().is_empty());
    assert_eq!(init.net().iter().count(), init.net().len());
}

#[test]
fn a_delivered_message_stays_in_the_network() {
    let init = SynodCluster::init();
    let mut state = init;
    let mut sent = None;
    for action in init.actions() {
        let Some(next) = state.next(action) else {
            continue;
        };
        if !next.net().is_empty() {
            sent = next.net().iter().next();
            state = next;
            break;
        }
        state = next;
    }
    let message = sent.unwrap();
    let delivery = state
        .actions()
        .find(|a| a.event() == paxos_single::Event::from(message))
        .unwrap();
    let after = state.next(delivery).unwrap_or(state);
    assert!(after.net().contains(message));
    assert_eq!(after.votes(), state.votes());
}

/// The distinct states reachable from `init` and the edges: the successful `next` calls from
/// each distinct state.
fn explore() -> (usize, usize) {
    let init = SynodCluster::init();
    let mut seen: HashSet<SynodCluster> = HashSet::from([init]);
    let mut frontier = vec![init];
    let mut edges = 0;
    while !frontier.is_empty() {
        let mut next_frontier = Vec::new();
        for state in &frontier {
            for action in state.actions() {
                if let Some(next) = state.next(action) {
                    edges += 1;
                    if seen.insert(next) {
                        next_frontier.push(next);
                    }
                }
            }
        }
        frontier = next_frontier;
    }
    (seen.len(), edges)
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "explores 3,085,868 states: run with --release"
)]
fn the_synod_cluster_has_the_states_and_edges_of_tla_rs() {
    assert_eq!(explore(), (3_085_868, 15_662_381));
}

/// The output of `gen` on a copy of the fixture `clusters` with each `(file, from, to)` of
/// `edits` applied, `from` replaced by `to`, and the configuration `config` when one is given.
fn generate_variant(case: &str, edits: &[(&str, &str, &str)], config: Option<&str>) -> Output {
    let (spec, dir) = spec_scratch(&format!("cluster_{case}"), &fixture("clusters"));
    for file in ["TinyNode.tla", "TinyCluster.tla", "TinyCluster.cfg"] {
        let mut text = std::fs::read_to_string(spec.join(file)).unwrap();
        for (_, from, to) in edits.iter().filter(|(f, _, _)| *f == file) {
            assert!(text.contains(from), "{case}: {from}");
            text = text.replace(from, to);
        }
        if let (Some(config), "TinyCluster.cfg") = (config, file) {
            text = config.to_owned();
        }
        std::fs::write(spec.join(file), text).unwrap();
    }
    let cfg = spec.join("TinyCluster.cfg");
    run_gen(&[
        "--folder_out_name=tiny",
        spec.to_str().unwrap(),
        cfg.to_str().unwrap(),
        dir.to_str().unwrap(),
    ])
}

/// A refused cluster: its name, the edits (file, text, replacement), and the refusal `gen`
/// reports.
type Refused = (
    &'static str,
    &'static [(&'static str, &'static str, &'static str)],
    &'static str,
);

/// Each refused cluster.
const REFUSED: [Refused; 11] = [
    (
        "nodes_type",
        &[(
            "TinyCluster.tla",
            "nodes \\in [Id -> Node]",
            "nodes \\in [Id -> Val]",
        )],
        "TinyCluster.tla:5:11: not translated: the nodes nodes, which are not a function from Id to Node",
    ),
    (
        "nodes_value",
        &[(
            "TinyCluster.tla",
            "nodes \\in [Id -> Node]",
            "nodes \\in Val",
        )],
        "TinyCluster.tla:5:11: not translated: the nodes nodes, which are not a function from Id to Node",
    ),
    (
        "net_type",
        &[(
            "TinyCluster.tla",
            "net \\subseteq Message",
            "net \\subseteq (Id \\X Val)",
        )],
        "TinyCluster.tla:5:18: not translated: the network net, which is not a set of Message",
    ),
    (
        "address",
        &[
            (
                "TinyNode.tla",
                "[tag : {\"Ack\"}, to : Id]",
                "[tag : {\"Ack\"}, dest : Id]",
            ),
            (
                "TinyNode.tla",
                "<<[tag |-> \"Ack\", to |-> e.from]>>",
                "<<[tag |-> \"Ack\", dest |-> e.from]>>",
            ),
        ],
        "TinyNode.tla:9:1: not translated: the message Ack, whose field to is not a node identity",
    ),
    (
        "history_enum",
        &[(
            "TinyCluster.tla",
            "SUBSET (Id \\X Val)",
            "SUBSET (Id \\X {\"a\", \"b\"})",
        )],
        "TinyCluster.tla:9:14: not translated: SUBSET of a product of other than integer ranges",
    ),
    (
        "history_gaps",
        &[(
            "TinyCluster.tla",
            "SUBSET (Id \\X Val)",
            "SUBSET (Id \\X {0, 2})",
        )],
        "TinyCluster.tla:9:14: not translated: SUBSET of a product of a set of integers with gaps",
    ),
    (
        "history_size",
        &[(
            "TinyCluster.tla",
            "SUBSET (Id \\X Val)",
            "SUBSET ((0..300) \\X (0..300))",
        )],
        "TinyCluster.tla:9:14: not translated: SUBSET of more than 65536 values",
    ),
    (
        "message_size",
        &[(
            "TinyNode.tla",
            "from : Id, v : Val]",
            "from : Id, v : 0..300000]",
        )],
        "TinyNode.tla:9:1: not translated: Message, a type of 1200006 values: an index numbers at \
         most 2^20 (1048576)",
    ),
    (
        "removing_delivery",
        &[(
            "TinyCluster.tla",
            "net' = net \\cup Range(r.out)",
            "net' = (net \\cup Range(r.out)) \\ {e}",
        )],
        "TinyCluster.tla:17:17: not a TLA-core cluster: an update of the network other than",
    ),
    (
        "several_initial_states",
        &[(
            "TinyCluster.tla",
            "/\\ hist = [p \\in Id |-> {}]",
            "/\\ hist \\in [Id -> {{}}]",
        )],
        "TinyCluster.tla:12:12: not a TLA-core cluster: a conjunct of Init other than x = value",
    ),
    (
        "history_value",
        &[(
            "TinyCluster.tla",
            "THEN [hist EXCEPT ![p] = @ \\cup {<<p, r.node.v>>}]",
            "THEN [hist EXCEPT ![p] = {<<x, y>> : x \\in Id, y \\in Val}]",
        )],
        "TinyCluster.tla:19:43: not translated: a set map of more than one bound",
    ),
];

#[test]
fn refuses_a_cluster_it_cannot_translate() {
    for (case, edits, message) in REFUSED {
        let output = generate_variant(case, edits, None);
        assert_eq!(output.status.code(), Some(1), "{case}: {}", stderr(&output));
        assert!(
            stderr(&output).contains(message),
            "{case}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn refuses_a_claim_whose_predicate_a_method_takes() {
    let config = "SPECIFICATION Spec\nINVARIANT Init\n";
    let output = generate_variant("claim_init", &[], Some(config));
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let expected = "not translated: the claim Init, whose predicate init a method takes";
    assert!(stderr(&output).contains(expected), "{}", stderr(&output));
}
