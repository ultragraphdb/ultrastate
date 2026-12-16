// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The fixture check crates with bugs planted in their generated code, which the checks must
//! catch.

use std::path::Path;

use super::check_workspace::generate;

/// `path` in `dir` with its first `from` replaced by `to`, which must occur.
fn plant(dir: &Path, path: &str, from: &str, to: &str) {
    let file = dir.join(path);
    let text = std::fs::read_to_string(&file).unwrap();
    let bug = text.replacen(from, to, 1);
    assert_ne!(bug, text, "{from} in {path}");
    std::fs::write(&file, bug).unwrap();
}

/// Generates `tinybug`, `tinyinit`, `tinyalpha` and `tinydecode` from the cluster fixtures in
/// `spec` into `dir`, each with its bugs.
pub(super) fn plant_tiny(spec: &Path, dir: &Path) {
    generate(spec, dir, "TinyCluster.cfg", "tinybug", &[]);
    plant(
        dir,
        "tinybug/src/lib.rs",
        "r.v = narrow(1);",
        "r.v = narrow(1);\n            r.acked = !r.acked;",
    );
    plant(
        dir,
        "tinybug/src/lib.rs",
        "(0..=1).contains(&v)",
        "(0..=2).contains(&v)",
    );
    generate(spec, dir, "TinyCluster.cfg", "tinyinit", &[]);
    plant(
        dir,
        "tinyinit/src/lib.rs",
        "nodes: ID.map(init_node),",
        "nodes: ID.map(|p| init_node(1 - p)),",
    );
    generate(spec, dir, "TinyCluster.cfg", "tinyalpha", &[]);
    plant(
        dir,
        "tinyalpha_check/src/alpha/message.rs",
        "(\"from\", from.alpha(oracle)?)",
        "(\"from\", Value::Int(0))",
    );
    plant(
        dir,
        "tinyalpha_check/src/alpha/node.rs",
        "(\"me\", self.me().alpha(oracle)?)",
        "(\"me\", Value::Int(0))",
    );
    plant(
        dir,
        "tinyalpha_check/src/alpha/local_event.rs",
        "(\"tag\", oracle.string(\"Crash\"))",
        "(\"tag\", oracle.string(\"Crush\"))",
    );
    generate(spec, dir, "TinyCluster.cfg", "tinydecode", &[]);
    plant(
        dir,
        "tinydecode_check/src/decode/event.rs",
        "[\"tag\", \"to\", \"from\", \"v\"]",
        "[\"tag\", \"to\", \"to\", \"v\"]",
    );
}

/// Generates `wideskip` and `widedecode` from the cluster fixtures in `spec` into `dir`, each
/// with its bugs.
pub(super) fn plant_wide(spec: &Path, dir: &Path) {
    generate(spec, dir, "WideCluster.cfg", "wideskip", &[]);
    plant(
        dir,
        "wideskip_check/src/types/step_agreement/step_agreement_observer.rs",
        "for action in actions {",
        "for action in actions.iter().skip(1) {",
    );
    plant(
        dir,
        "wideskip_check/src/types/successor_sets/successor_sets_observer.rs",
        "self.check(state, actions);",
        "if actions.len() % 2 == 0 {\n            self.check(state, actions);\n        }",
    );
    generate(spec, dir, "WideCluster.cfg", "widedecode", &[]);
    plant(
        dir,
        "widedecode_check/src/decode/node.rs",
        "i32::decode(&x1)?)",
        "i32::decode(&x1)?.max(0))",
    );
}

/// Generates `tinyread`, `tinywhole`, `tinyfield` and `tinyhidden` from the cluster fixtures in
/// `spec` into `dir`, each with its fault; the steps of all four agree with `Step`.
pub(super) fn plant_reads(spec: &Path, dir: &Path) {
    generate(spec, dir, "TinyCluster.cfg", "tinyread", &[]);
    plant(
        dir,
        "tinyread/src/lib.rs",
        "r.v = narrow(1);",
        "r.v = narrow(if s.me > 1 { 0 } else { 1 });",
    );
    generate(spec, dir, "TinyCluster.cfg", "tinywhole", &[]);
    plant(
        dir,
        "tinywhole/src/lib.rs",
        "r.v = narrow(1);",
        "for _ in ID {}\n            r.v = narrow(1);",
    );
    generate(spec, dir, "TinyCluster.cfg", "tinyfield", &[]);
    plant(
        dir,
        "tinyfield_check/src/utils/node_fields.rs",
        "0 => a.me() == b.me(),",
        "0 => a.v() == b.v(),",
    );
    generate(spec, dir, "TinyCluster.cfg", "tinyhidden", &[]);
    plant(
        dir,
        "tinyhidden_check/src/utils/node_fields.rs",
        "(\"NodeOut\", &[\"node\", \"out\"])",
        "(\"NodeOut\", &[\"node\"])",
    );
}

/// Generates `richrest` from the cluster fixtures in `spec` into `dir`. `Append` of its sequences
/// of integers leaves a value in the place after the last, and `init_node` starts with one, which α
/// does not show.
pub(super) fn plant_rest(spec: &Path, dir: &Path) {
    let flags = ["--multiple_out_files"];
    generate(spec, dir, "RichCluster.cfg", "richrest", &flags);
    plant(
        dir,
        "richrest/src/types/int_seq2/mod.rs",
        "q.len += 1;\n        }\n        q\n",
        "q.len += 1;
            if let Some(rest) = q.items.get_mut(usize::from(q.len)) {
                *rest = narrow(1);
            }\n        }\n        q\n",
    );
    plant(
        dir,
        "richrest/src/types/int_seq2/mod.rs",
        "items: [Self::FILL; 2],\n    };",
        "items: [Self::FILL, 1],\n    };",
    );
}

/// Generates `classbug` from the cluster fixtures in `spec` into `dir`, with its bug.
pub(super) fn plant_class(spec: &Path, dir: &Path) {
    generate(spec, dir, "ClassCluster.cfg", "classbug", &[]);
    plant(
        dir,
        "classbug/src/lib.rs",
        "let top_value = top(s);",
        "let top_value = if s.votes == [3, 1, 4, 1] && e_d == 73 { 5 } else { top(s) };",
    );
}

/// Generates `mixedsearch`, `mixedcount` and `mixedreach` from the cluster fixtures in `spec` into
/// `dir`, each with a fault in the successor sets a receipt compares in `tla-rs`'s search.
pub(super) fn plant_search(spec: &Path, dir: &Path) {
    generate(spec, dir, "MixedCluster.cfg", "mixedsearch", &[]);
    plant(
        dir,
        "mixedsearch_check/src/types/conformance_receipt/conformance_receipt_run.rs",
        "sets.searched(state, successors);",
        "if successors.len() % 2 == 0 {\n            sets.searched(state, successors);\n        }",
    );
    generate(spec, dir, "MixedCluster.cfg", "mixedcount", &[]);
    plant(
        dir,
        "mixedcount_check/src/types/successor_sets/mod.rs",
        "let found = [\n            1,",
        "let found = [\n            2,",
    );
    generate(spec, dir, "MixedCluster.cfg", "mixedreach", &[]);
    plant(
        dir,
        "mixedreach_check/src/types/successor_sets/successor_sets_search.rs",
        ".hash_one(state)",
        ".hash_one((state, std::time::Instant::now()))",
    );
}
