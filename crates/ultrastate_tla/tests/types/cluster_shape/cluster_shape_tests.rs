// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_tla::{ClusterShape, Refusal, SubsetError, TlaModule};

use crate::utils_tests::{fixture, synod_model};

/// The names of `vars` in `module`.
fn names(module: &TlaModule, vars: &[tla_tools_resolve::VarId]) -> Vec<String> {
    let spec = module.spec();
    vars.iter()
        .map(|var| spec.variables[var.index()].name.as_str().to_owned())
        .collect()
}

#[test]
fn reads_the_synod_cluster() {
    let module = synod_model().module();
    let shape = ClusterShape::read(module).unwrap();
    let name = |def| module.definition_name(def).to_owned();
    assert_eq!(shape.module(), "SynodCluster");
    assert_eq!(name(shape.init()), "Init");
    assert_eq!(name(shape.next()), "Next");
    assert_eq!(name(shape.action()), "Take");
    assert_eq!(name(shape.result()), "r");
    assert_eq!(name(shape.node_ids()), "Priest");
    assert_eq!(name(shape.local_events()), "LocalEvent");
    assert_eq!(
        names(module, &[shape.nodes(), shape.net()]),
        ["nodes", "net"]
    );
    assert_eq!(shape.address(), "to");
    let initial: Vec<_> = shape.initial().iter().map(|(var, _)| *var).collect();
    assert_eq!(names(module, &initial), ["nodes", "net", "votes"]);
    let history: Vec<_> = shape.history().iter().map(|(var, _)| *var).collect();
    assert_eq!(names(module, &history), ["votes"]);
    let (_, update) = shape.history()[0];
    let location = module.definition_location(shape.action());
    assert_eq!((location.module(), location.line()), ("SynodCluster", 33));
    assert!(matches!(
        update.kind,
        tla_tools_resolve::ExprKind::If { .. }
    ));
}

#[test]
fn takes_the_conjuncts_of_the_action_in_any_order() {
    let module = TlaModule::read(&fixture("cluster_shape/ShapeCluster.tla")).unwrap();
    let shape = ClusterShape::read(&module).unwrap();
    let history: Vec<_> = shape.history().iter().map(|(var, _)| *var).collect();
    assert_eq!(names(&module, &history), ["hist"]);
    assert_eq!(module.definition_name(shape.node_ids()), "Id");
}

/// The refusal of `ShapeCluster.tla` with the line `from` replaced by `to`.
fn refusal_of(case: &str, from: &str, to: &str) -> SubsetError {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("cluster_shape")
        .join(case);
    std::fs::create_dir_all(&dir).unwrap();
    let base = fixture("cluster_shape");
    let _node = std::fs::copy(base.join("ShapeNode.tla"), dir.join("ShapeNode.tla")).unwrap();
    let text = std::fs::read_to_string(base.join("ShapeCluster.tla")).unwrap();
    assert!(text.contains(from), "{case}: {from}");
    std::fs::write(dir.join("ShapeCluster.tla"), text.replace(from, to)).unwrap();
    let module = TlaModule::read(&dir.join("ShapeCluster.tla")).unwrap();
    ClusterShape::read(&module).unwrap_err()
}

/// A refused shape: its name, the line replaced and its replacement, the construct named and
/// where it stands.
type Refused = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    (usize, usize),
);

/// Each refused shape.
const REFUSED: [Refused; 21] = [
    (
        "no_delivery",
        "          \\/ \\E m \\in net : m.to = p /\\ Take(p, m)",
        "",
        "Next, other than \\E p \\in Nodes",
        (19, 11),
    ),
    (
        "removing_delivery",
        "      /\\ net' = net \\cup Range(r.out)",
        "      /\\ net' = (net \\cup Range(r.out)) \\ {e}",
        "an update of the network other than net \\cup Range(r.out): a delivery reads a message \
         without removing it",
        (17, 17),
    ),
    (
        "extra_conjunct",
        "  IN  /\\ hist' = [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
        "  IN  /\\ TRUE",
        "a conjunct of the action other than its change guard",
        (15, 10),
    ),
    (
        "left_unassigned",
        "  IN  /\\ hist' = [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
        "  IN",
        "the variable hist, which the action Take leaves unassigned",
        (12, 1),
    ),
    (
        "assigned_twice",
        "      /\\ net' = net \\cup Range(r.out)",
        "      /\\ net' = net \\cup Range(r.out)\n      /\\ hist' = hist",
        "the variable hist, which the action assigns twice",
        (18, 10),
    ),
    (
        "guard",
        "      /\\ r.node # nodes[p] \\/ ~ (Range(r.out) \\subseteq net)",
        "      /\\ r.node # nodes[p]",
        "a change guard other than r.node # nodes[p]",
        (15, 10),
    ),
    (
        "filter",
        "          \\/ \\E m \\in net : m.to = p /\\ Take(p, m)",
        "          \\/ \\E m \\in net : m.to # p /\\ Take(p, m)",
        "a delivery filter other than m.to = p",
        (20, 29),
    ),
    (
        "other_delivery",
        "          \\/ \\E m \\in net : m.to = p /\\ Take(p, m)",
        "          \\/ \\E m \\in net : m.to = p /\\ Take(m.to, m)",
        "a delivery other than the local events' action applied to p and the message",
        (20, 41),
    ),
    (
        "several_initial_states",
        "        /\\ hist = [p \\in Id |-> {}]",
        "        /\\ hist \\in [Id -> {{}}]",
        "a conjunct of Init other than x = value",
        (11, 12),
    ),
    (
        "initialized_twice",
        "        /\\ net = {}",
        "        /\\ net = {}\n        /\\ net = {}",
        "the variable net, which Init assigns twice",
        (11, 12),
    ),
    (
        "uninitialized",
        "        /\\ net = {}",
        "",
        "the variable net, which Init leaves unassigned",
        (9, 1),
    ),
    (
        "primed_history",
        "  IN  /\\ hist' = [hist EXCEPT ![p] = @ \\cup {r.node.v}]",
        "  IN  /\\ hist' = [hist EXCEPT ![p] = @ \\cup {nodes'[p].v}]",
        "a history update that primes a variable",
        (14, 18),
    ),
    (
        "nodes_update",
        "      /\\ nodes' = [nodes EXCEPT ![p] = r.node]",
        "      /\\ nodes' = [nodes EXCEPT ![p] = InitNode(p)]",
        "an update of the nodes other than [nodes EXCEPT ![p] = r.node]",
        (16, 19),
    ),
    (
        "range",
        "Range(sq) == {sq[i] : i \\in DOMAIN sq}",
        "Range(sq) == {sq[1]}",
        "a Range other than Range(sq) == {sq[i] : i \\in DOMAIN sq}",
        (7, 1),
    ),
    (
        "next_parameters",
        "Next == \\E p \\in Id :",
        "Next(x) == \\E p \\in Id :",
        "Next, which takes parameters",
        (18, 1),
    ),
    (
        "function_next",
        "Next == \\E p \\in Id :",
        "Next[x \\in Id] == \\E p \\in Id :",
        "Next, a function definition",
        (18, 1),
    ),
    (
        "unnamed_node_ids",
        "Next == \\E p \\in Id :",
        "Next == \\E p \\in 0..1 :",
        "a set of the node identities that no definition without parameters names",
        (18, 18),
    ),
    (
        "delivery_from_a_set",
        "          \\/ \\E m \\in net : m.to = p /\\ Take(p, m)",
        "          \\/ \\E m \\in Message : m.to = p /\\ Take(p, m)",
        "a delivery from other than a variable",
        (20, 23),
    ),
    (
        "step_result",
        "  LET r == Step(nodes[p], e)",
        "  LET r == Step(InitNode(p), e)",
        "a LET definition r other than Step(nodes[p], e)",
        (13, 7),
    ),
    (
        "no_guard",
        "      /\\ r.node # nodes[p] \\/ ~ (Range(r.out) \\subseteq net)",
        "",
        "an action without the change guard",
        (12, 1),
    ),
    (
        "primed_initial_value",
        "        /\\ net = {}",
        "        /\\ net = {nodes'[0]}",
        "the initial value of net, which primes a variable",
        (10, 18),
    ),
];

#[test]
fn refuses_every_other_shape() {
    for (case, from, to, construct, (line, column)) in REFUSED {
        let error = refusal_of(case, from, to);
        let Refusal::ClusterShape(what) = error.refusal() else {
            panic!("{case}: {error}");
        };
        assert!(what.starts_with(construct), "{case}: {error}");
        let location = error.location().unwrap();
        assert_eq!(
            (location.module(), location.line(), location.column()),
            ("ShapeCluster", line, column),
            "{case}: {error}"
        );
    }
}

#[test]
fn a_cluster_needs_init_and_next() {
    let error = refusal_of(
        "no_next",
        "Next == \\E p \\in Id :",
        "Other == \\E p \\in Id :",
    );
    assert_eq!(
        error.refusal(),
        &Refusal::MissingDefinition("Next".to_owned())
    );
    let no_init = refusal_of("no_init", "Init == /\\ nodes", "Start == /\\ nodes");
    assert_eq!(
        no_init.refusal(),
        &Refusal::MissingDefinition("Init".to_owned())
    );
    assert_eq!(no_init.to_string(), "TLA-core requires the definition Init");
}
