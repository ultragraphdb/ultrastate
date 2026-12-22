// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Each error of the translation that the design lists, planted in the generated text: Rocq
//! refuses it, either in the proofs of `Exec.v` or in the cases.

use std::path::{Path, PathBuf};

use ultrastate_rocq::Translation;

use crate::utils_tests::rocq::{compile, compiled_library, has_rocq};
use crate::utils_tests::{copied_example, raft_cases, raft_rocq, replace_in, replaced, scratch};

/// Who must refuse a planted error.
#[derive(Clone, Copy, Debug)]
enum Refuser {
    /// The proofs of `Exec.v`, that it computes what `Spec.v` states.
    Exec,
    /// A file of cases whose name begins so.
    Cases(&'static str),
}

/// A planted error: its name, the replacements in `Spec.v` and in `Exec.v`, and who refuses it.
struct Plant {
    name: &'static str,
    spec: &'static [(&'static str, &'static str)],
    exec: &'static [(&'static str, &'static str)],
    refuser: Refuser,
}

const PLANTS: [Plant; 8] = [
    Plant {
        name: "a reversed guard in Step",
        spec: &[(
            "if leads s && (target s =? e_server) then Send",
            "if negb (leads s && (target s =? e_server)) then Send",
        )],
        exec: &[],
        refuser: Refuser::Cases("Two_steps"),
    },
    Plant {
        name: "a history variable not updated",
        spec: &[(
            "then held st x \\/ x = (term (nodes st p), e_server) else",
            "then held st x else",
        )],
        exec: &[(
            "then heldX sx ++ [(term (nodesX sx p), e_server)] else",
            "then heldX sx else",
        )],
        refuser: Refuser::Cases("Two_states"),
    },
    Plant {
        name: "an action missing from Next",
        spec: &[(
            "  | Abort => True\n  | Restart => True\n  | _ => False",
            "  | Restart => True\n  | _ => False",
        )],
        exec: &[("  [Abort] ++\n", "")],
        refuser: Refuser::Cases("Two_states"),
    },
    Plant {
        name: "an additional initial state",
        spec: &[("  (forall m, ~ net st m) /\\\n", "")],
        exec: &[],
        refuser: Refuser::Exec,
    },
    Plant {
        name: "a property translated as True",
        spec: &[(
            "Definition StandsWhenReady (st : State) : Prop :=\n  forall p, Server p -> stand (nodes st p) = true -> held st (term (nodes st p), p).",
            "Definition StandsWhenReady (st : State) : Prop := True.",
        )],
        exec: &[(
            "Definition StandsWhenReadyX (sx : StateX) : bool :=\n  forallb\n    (fun p => negb (stand (nodesX sx p)) || existsb ((pair_eqb Z.eqb Z.eqb) (term (nodesX sx p), p)) (heldX sx))\n    (members N).",
            "Definition StandsWhenReadyX (sx : StateX) : bool := true.",
        )],
        refuser: Refuser::Cases("Two_states"),
    },
    Plant {
        name: "a number in place of a constant",
        spec: &[(
            "  | Raft a1 _ => 0 <= a1 <= MaxTerm",
            "  | Raft a1 _ => 0 <= a1 <= 1",
        )],
        exec: &[("(zr 0 MaxTerm)", "(zr 0 1)")],
        refuser: Refuser::Cases("ThreeBuggy_states"),
    },
    Plant {
        name: "an added assumption",
        spec: &[("Buggy = false.\n", "Buggy = false /\\ N = 3.\n")],
        exec: &[(
            "Bool.eqb Buggy false).",
            "(Bool.eqb Buggy false && (N =? 3))).",
        )],
        refuser: Refuser::Cases("Two_start"),
    },
    Plant {
        name: "an Exec.v that differs from Spec.v",
        spec: &[],
        exec: &[("        leads (nodesX sx p) &&\n", "        true &&\n")],
        refuser: Refuser::Exec,
    },
];

/// A folder with `spec`, `exec` and the cases of the raft example, and the files to compile in
/// order.
fn folder(at: &Path, spec: &str, exec: &str) -> (PathBuf, Vec<String>) {
    std::fs::create_dir_all(at).unwrap();
    std::fs::write(at.join("Spec.v"), spec).unwrap();
    std::fs::write(at.join("Exec.v"), exec).unwrap();
    let mut files = vec!["Spec.v".to_owned(), "Exec.v".to_owned()];
    for (name, text) in raft_cases().files() {
        std::fs::write(at.join(name), text).unwrap();
        files.push(name.to_owned());
    }
    (at.to_path_buf(), files)
}

/// `Spec.v` and `Exec.v` of the raft example with its `Abort` written as `Quiet(s)`: a newer
/// specification than the one of the cases.
fn newer(scratch: &Path) -> (String, String) {
    let rocq = copied_example("raft/raft_transfer", &scratch.join("newer"));
    replace_in(
        &rocq.join("../spec/RaftTransfer.tla"),
        "\"Abort\" -> Quiet([s EXCEPT !.target = Nil])",
        "\"Abort\" -> Quiet(s)",
    );
    let translation = Translation::read(&rocq).unwrap();
    (translation.spec().unwrap(), translation.exec().unwrap())
}

#[test]
fn rocq_refuses_each_planted_error_of_the_translation() {
    if !has_rocq("rocq_refuses_each_planted_error_of_the_translation") {
        return;
    }
    let scratch = scratch("planted");
    let lib = compiled_library(&scratch);
    let translation = Translation::read(&raft_rocq()).unwrap();
    let (spec, exec) = (translation.spec().unwrap(), translation.exec().unwrap());
    let planted = |text: &str, edits: &[(&str, &str)]| {
        let each = edits.iter();
        each.fold(text.to_owned(), |text, (old, new)| {
            replaced(&text, old, new)
        })
    };
    let mut folders = Vec::new();
    let mut add = |name: &str, (at, files): (PathBuf, Vec<String>)| {
        folders.push((name.to_owned(), at, files));
    };
    add("none", folder(&scratch.join("none"), &spec, &exec));
    for plant in &PLANTS {
        let at = scratch.join(plant.name.replace(' ', "_"));
        let texts = (planted(&spec, plant.spec), planted(&exec, plant.exec));
        add(plant.name, folder(&at, &texts.0, &texts.1));
    }
    let (newer_spec, newer_exec) = newer(&scratch);
    let of_older = folder(&scratch.join("older"), &newer_spec, &newer_exec);
    add("cases of an older specification", of_older);
    let compiled = compile(&lib, folders);
    let none = &compiled["none"];
    assert_eq!(none.refused, None, "{}", none.output);
    let older = &compiled["cases of an older specification"];
    let by = older.refused.as_deref().unwrap_or_default();
    assert!(by.starts_with("Two_steps"), "{}", older.output);
    for plant in &PLANTS {
        let result = &compiled[plant.name];
        let refused = result.refused.as_deref();
        let is_refused = match plant.refuser {
            Refuser::Exec => refused == Some("Exec.v"),
            Refuser::Cases(file) => refused.is_some_and(|name| name.starts_with(file)),
        };
        assert!(
            is_refused,
            "{}: refused by {refused:?}\n{}",
            plant.name, result.output
        );
    }
}
