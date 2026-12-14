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
        "(\"tag\", Value::str(\"Crash\"))",
        "(\"tag\", Value::str(\"Crush\"))",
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
