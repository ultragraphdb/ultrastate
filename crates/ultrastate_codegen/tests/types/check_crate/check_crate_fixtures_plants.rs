// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The fixture check crates with errors planted in their generated code, which the checks must
//! refuse.

use std::path::Path;

use super::check_workspace::generate;

/// An error in the text of a generated file: the crate it is planted in, the file below the
/// workspace, the text it replaces and its own, and each check that refuses it, as the list
/// `conformance/refused/checks.txt` names it, with a part of the failure the check reports.
pub(super) struct Plant {
    pub(super) error: &'static str,
    pub(super) name: &'static str,
    path: &'static str,
    from: &'static str,
    to: &'static str,
    pub(super) refused: &'static [(&'static str, &'static str)],
}

/// The crates the errors are planted in: the name, the configuration of the cluster fixtures it
/// is generated from, and the generator's flags.
pub(super) const PLANTED: [(&str, &str, &[&str]); 15] = [
    ("tinybug", "TinyCluster.cfg", &[]),
    ("tinyinit", "TinyCluster.cfg", &[]),
    ("tinyalpha", "TinyCluster.cfg", &[]),
    ("tinydecode", "TinyCluster.cfg", &[]),
    ("wideskip", "WideCluster.cfg", &[]),
    ("widedecode", "WideCluster.cfg", &[]),
    ("tinyread", "TinyCluster.cfg", &[]),
    ("tinywhole", "TinyCluster.cfg", &[]),
    ("tinyfield", "TinyCluster.cfg", &[]),
    ("tinyhidden", "TinyCluster.cfg", &[]),
    ("richrest", "RichCluster.cfg", &["--multiple_out_files"]),
    ("classbug", "ClassCluster.cfg", &[]),
    ("mixedsearch", "MixedCluster.cfg", &[]),
    ("mixedcount", "MixedCluster.cfg", &[]),
    ("mixedreach", "MixedCluster.cfg", &[]),
];

/// The errors. `tinybug`'s `Bump` flips `acked` from the count 0. The steps of `tinyread`,
/// `tinywhole`, `tinyfield` and `tinyhidden` agree with `Step`. In `richrest` the places past a
/// sequence's end are what α does not show.
pub(super) const PLANTS: [Plant; 20] = [
    Plant {
        error: "a step that changes a field Step leaves as it was",
        name: "tinybug",
        path: "tinybug/src/lib.rs",
        from: "r.v = narrow(1);",
        to: "r.v = narrow(1);\n            r.acked = !r.acked;",
        refused: &[
            ("steps", "failure: step and Step disagree"),
            ("edges", "failure: the successors of TinyCluster {"),
            (
                "obligation_steps",
                "failure: step and Step disagree\n  arm: Bump (exact)",
            ),
            ("receipt", "failure: edges: the successors of TinyCluster {"),
        ],
    },
    Plant {
        error: "a constructor that admits a value outside its type",
        name: "tinybug",
        path: "tinybug/src/lib.rs",
        from: "(0..=1).contains(&v)",
        to: "(0..=2).contains(&v)",
        refused: &[(
            "alpha",
            "failure: Node: 12 values enumerated, of the 8 of its type",
        )],
    },
    Plant {
        error: "initial states in which the nodes hold each other's id",
        name: "tinyinit",
        path: "tinyinit/src/lib.rs",
        from: "nodes: ID.map(init_node),",
        to: "nodes: ID.map(|p| init_node(1 - p)),",
        refused: &[
            ("edges", "failure: the initial states differ"),
            ("receipt", "failure: edges: the initial states differ"),
        ],
    },
    Plant {
        error: "an α that maps two messages to one",
        name: "tinyalpha",
        path: "tinyalpha_check/src/alpha/message.rs",
        from: "(\"from\", from.alpha(oracle)?)",
        to: "(\"from\", Value::Int(0))",
        refused: &[("alpha", "failure: α maps two values of Message to one")],
    },
    Plant {
        error: "an α that maps two nodes to one",
        name: "tinyalpha",
        path: "tinyalpha_check/src/alpha/node.rs",
        from: "(\"me\", self.me().alpha(oracle)?)",
        to: "(\"me\", Value::Int(0))",
        refused: &[
            ("alpha", "failure: α of init_node(1) is not InitNode(1)"),
            (
                "obligation_steps",
                "failure: decode is not the inverse of α",
            ),
        ],
    },
    Plant {
        error: "an α whose value lies outside the TLA+ set of its type",
        name: "tinyalpha",
        path: "tinyalpha_check/src/alpha/local_event.rs",
        from: "(\"tag\", oracle.string(\"Crash\"))",
        to: "(\"tag\", oracle.string(\"Crush\"))",
        refused: &[(
            "alpha",
            "failure: α of the LocalEvent Crash is [tag |-> \"Crush\"], which is not in LocalEvent",
        )],
    },
    Plant {
        error: "a decoder of events that is not the inverse of α",
        name: "tinydecode",
        path: "tinydecode_check/src/decode/event.rs",
        from: "[\"tag\", \"to\", \"from\", \"v\"]",
        to: "[\"tag\", \"to\", \"to\", \"v\"]",
        refused: &[
            (
                "alpha",
                "failure: decoding α of the Event Push { to: 0, from: 1, v: 0 } gives",
            ),
            (
                "obligation_steps",
                "failure: decode is not the inverse of α",
            ),
        ],
    },
    Plant {
        error: "a comparison of steps that leaves out an action of each state",
        name: "wideskip",
        path: "wideskip_check/src/types/step_agreement/step_agreement_observer.rs",
        from: "for action in actions {",
        to: "for action in actions.iter().skip(1) {",
        refused: &[("steps", " actions shown to step agreement of the ")],
    },
    Plant {
        error: "a comparison of successors that leaves out states",
        name: "wideskip",
        path: "wideskip_check/src/types/successor_sets/successor_sets_observer.rs",
        from: "self.check(state, actions);",
        to: "if actions.len() % 2 == 0 {\n            self.check(state, actions);\n        }",
        refused: &[(
            "edges",
            " states compared of the 1835 the exploration visited",
        )],
    },
    Plant {
        error: "a decoder of states that is not the inverse of α",
        name: "widedecode",
        path: "widedecode_check/src/decode/node.rs",
        from: "i32::decode(&x1)?)",
        to: "i32::decode(&x1)?.max(0))",
        refused: &[(
            "edges",
            "failure: decoding α of the state WideCluster { nodes: [Node { me: 0, lvl: -1 }",
        )],
    },
    Plant {
        error: "an arm of step that reads a field its arm of Step does not read",
        name: "tinyread",
        path: "tinyread/src/lib.rs",
        from: "r.v = narrow(1);",
        to: "r.v = narrow(if s.me > 1 { 0 } else { 1 });",
        refused: &[(
            "obligation_steps",
            "failure: the arm Bump of step reads me, and that of Step does not",
        )],
    },
    Plant {
        error: "an arm of step whose reads the analysis cannot follow",
        name: "tinywhole",
        path: "tinywhole/src/lib.rs",
        from: "r.v = narrow(1);",
        to: "for _ in ID {}\n            r.v = narrow(1);",
        refused: &[(
            "obligation_steps",
            "failure: the arm Bump of step may read every field: an expression is not followed",
        )],
    },
    Plant {
        error: "a field of the node taken for another",
        name: "tinyfield",
        path: "tinyfield_check/src/utils/node_fields.rs",
        from: "0 => a.me() == b.me(),",
        to: "0 => a.v() == b.v(),",
        refused: &[(
            "obligation_steps",
            "failure: the field me of Node is [] in the core",
        )],
    },
    Plant {
        error: "a field of a type that α does not read",
        name: "tinyhidden",
        path: "tinyhidden_check/src/utils/node_fields.rs",
        from: "(\"NodeOut\", &[\"node\", \"out\"])",
        to: "(\"NodeOut\", &[\"node\"])",
        refused: &[(
            "obligation_steps",
            "failure: the fields of NodeOut are not those α reads",
        )],
    },
    Plant {
        error: "a step that leaves a value where α does not show it",
        name: "richrest",
        path: "richrest/src/types/int_seq2/mod.rs",
        from: "q.len += 1;\n        }\n        q\n",
        to: "q.len += 1;
            if let Some(rest) = q.items.get_mut(usize::from(q.len)) {
                *rest = narrow(1);
            }\n        }\n        q\n",
        refused: &[("obligation_steps", "\n  α hides the difference: NodeOut { ")],
    },
    Plant {
        error: "an initial node that holds a value where α does not show it",
        name: "richrest",
        path: "richrest/src/types/int_seq2/mod.rs",
        from: "items: [Self::FILL; 2],\n    };",
        to: "items: [Self::FILL, 1],\n    };",
        refused: &[(
            "alpha",
            "init_node(0) is not what InitNode(0) decodes to\n  node: Node { ",
        )],
    },
    Plant {
        error: "a step wrong on one value of the fields an abstracted arm reads",
        name: "classbug",
        path: "classbug/src/lib.rs",
        from: "let top_value = top(s);",
        to: "let top_value = if s.votes == [3, 1, 4, 1] && e_d == 73 { 5 } else { top(s) };",
        refused: &[("obligation_steps", "failure: step and Step disagree\n")],
    },
    Plant {
        error: "a comparison in the search of tla-rs that leaves out states",
        name: "mixedsearch",
        path: "mixedsearch_check/src/types/conformance_receipt/conformance_receipt_run.rs",
        from: "sets.searched(state, successors);",
        to: "if successors.len() % 2 == 0 {\n            sets.searched(state, successors);\n        }",
        refused: &[(
            "receipt",
            "failure: edges: no generated state reached is <<",
        )],
    },
    Plant {
        error: "a comparison in the search of tla-rs that counts states twice",
        name: "mixedcount",
        path: "mixedcount_check/src/types/successor_sets/mod.rs",
        from: "let found = [\n            1,",
        to: "let found = [\n            2,",
        refused: &[(
            "receipt",
            "failure: the exploration reached 96 states, and the successors of 192 were compared",
        )],
    },
    Plant {
        error: "two states kept under one fingerprint",
        name: "mixedreach",
        path: "mixedreach_check/src/types/successor_sets/successor_sets_search.rs",
        from: ".hash_one(state)",
        to: ".hash_one((state, std::time::Instant::now()))",
        refused: &[("receipt", "failure: edges: the state MixedCluster {")],
    },
];

/// Generates the crates of `PLANTED` from the cluster fixtures in `spec` into `dir`, each with
/// its errors; the text an error replaces must occur.
pub(super) fn plant_all(spec: &Path, dir: &Path) {
    for (name, config, flags) in PLANTED {
        generate(spec, dir, config, name, flags);
    }
    for plant in &PLANTS {
        let file = dir.join(plant.path);
        let text = std::fs::read_to_string(&file).unwrap();
        let wrong = text.replacen(plant.from, plant.to, 1);
        assert_ne!(wrong, text, "{} in {}", plant.from, plant.path);
        std::fs::write(&file, wrong).unwrap();
    }
}
