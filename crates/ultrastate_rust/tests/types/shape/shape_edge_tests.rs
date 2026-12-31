// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use ultrastate_rust::{
    Arg, AstTerm, Binder, CoreShape, MatchBranch, PrintedDef, PrintedField, PrintedInductive,
    PrintedRecord, PrintedSpec, PrintedVariant,
};

const Z: &str = "Corelib.Numbers.BinNums.Z";
const LIST: &str = "Corelib.Init.Datatypes.list";
const PFX: &str = "Proof.Spec.";

fn id(s: &str) -> AstTerm {
    AstTerm::Ident(s.to_owned())
}

fn pid(s: &str) -> AstTerm {
    AstTerm::Ident(format!("{PFX}{s}"))
}

fn list_of(elem: AstTerm) -> AstTerm {
    AstTerm::App {
        head: Box::new(id(LIST)),
        args: vec![Arg::new(elem)],
        explicit_implicit: false,
    }
}

fn def_val(name: &str, body: AstTerm, ty: AstTerm) -> PrintedDef {
    PrintedDef::Definition {
        name: name.to_owned(),
        body,
        ty,
    }
}

fn prop_true(name: &str) -> PrintedDef {
    def_val(
        name,
        id("Corelib.Init.Logic.True"),
        AstTerm::Sort("Prop".to_owned()),
    )
}

fn base_defs() -> BTreeMap<String, PrintedDef> {
    let mut m = BTreeMap::new();
    let _c = m.insert(
        "Constants".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "Constants".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkConstants".to_owned(),
            vec![PrintedField::new("N".to_owned(), id(Z))],
        )),
    );
    let _n = m.insert(
        "Node".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "Node".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkNode".to_owned(),
            vec![PrintedField::new("x".to_owned(), id(Z))],
        )),
    );
    let _e = m.insert(
        "Event".to_owned(),
        PrintedDef::Inductive(PrintedInductive::new(
            "Event".to_owned(),
            vec![],
            "Set".to_owned(),
            false,
            vec![PrintedVariant::new("Go".to_owned(), vec![])],
        )),
    );
    let _no = m.insert(
        "NodeOut".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "NodeOut".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkOut".to_owned(),
            vec![
                PrintedField::new("node".to_owned(), pid("Node")),
                PrintedField::new("out".to_owned(), list_of(pid("Node"))),
            ],
        )),
    );
    let _nok = m.insert("NodeOK".to_owned(), prop_true("NodeOK"));
    let _eok = m.insert("EventOK".to_owned(), prop_true("EventOK"));
    let _in = m.insert(
        "InitNode".to_owned(),
        def_val("InitNode", pid("mkNode"), pid("Node")),
    );
    let step_body = AstTerm::Fun {
        binders: vec![
            Binder::new("s".to_owned(), pid("Node"), false),
            Binder::new("e".to_owned(), pid("Event"), false),
        ],
        body: Box::new(pid("mkOut")),
    };
    let _st = m.insert(
        "Step".to_owned(),
        def_val("Step", step_body, pid("NodeOut")),
    );
    let _as = m.insert("Assumptions".to_owned(), prop_true("Assumptions"));
    m
}

fn cluster_defs(of_msg: PrintedDef) -> BTreeMap<String, PrintedDef> {
    let mut m = base_defs();
    let _rm = m.remove("EventOK");
    let _msg = m.insert(
        "Message".to_owned(),
        PrintedDef::Inductive(PrintedInductive::new(
            "Message".to_owned(),
            vec![],
            "Set".to_owned(),
            false,
            vec![PrintedVariant::new(
                "Ping".to_owned(),
                vec![Binder::new("a".to_owned(), id(Z), false)],
            )],
        )),
    );
    let _ev = m.insert(
        "Event".to_owned(),
        PrintedDef::Inductive(PrintedInductive::new(
            "Event".to_owned(),
            vec![],
            "Set".to_owned(),
            false,
            vec![PrintedVariant::new(
                "EvPing".to_owned(),
                vec![Binder::new("a".to_owned(), id(Z), false)],
            )],
        )),
    );
    let _lok = m.insert("LocalEventOK".to_owned(), prop_true("LocalEventOK"));
    let _mok = m.insert("MessageOK".to_owned(), prop_true("MessageOK"));
    let _om = m.insert("of_message".to_owned(), of_msg);
    m
}

#[test]
fn test_shape_without_constants_and_def_checks() {
    let shape = CoreShape::validate(&PrintedSpec::new(base_defs())).unwrap();
    assert!(!shape.uses_constants_param());
    assert_eq!(shape.step_event_param(), "e");

    // Non-Node `out` element requires `{Elem}OK`.
    let mut missing_msg_ok = base_defs();
    let _msg = missing_msg_ok.insert(
        "Msg".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "Msg".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkMsg".to_owned(),
            vec![],
        )),
    );
    let _no = missing_msg_ok.insert(
        "NodeOut".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "NodeOut".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkOut".to_owned(),
            vec![
                PrintedField::new("node".to_owned(), pid("Node")),
                PrintedField::new("out".to_owned(), list_of(pid("Msg"))),
            ],
        )),
    );
    assert!(CoreShape::validate(&PrintedSpec::new(missing_msg_ok))
        .unwrap_err()
        .to_string()
        .contains("MsgOK"));

    // Invalid `Constants` field type.
    let mut bad_const = base_defs();
    let _c = bad_const.insert(
        "Constants".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "Constants".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkConstants".to_owned(),
            vec![PrintedField::new("xs".to_owned(), list_of(id(Z)))],
        )),
    );
    assert!(CoreShape::validate(&PrintedSpec::new(bad_const))
        .unwrap_err()
        .to_string()
        .contains("must be of `Z` or `bool`"));

    // Missing `MessageOK` when `LocalEventOK` is present.
    let mut no_mok = cluster_defs(def_val("of_message", pid("Go"), pid("Event")));
    let _rm = no_mok.remove("MessageOK");
    assert!(CoreShape::validate(&PrintedSpec::new(no_mok))
        .unwrap_err()
        .to_string()
        .contains("neither `EventOK` nor `LocalEventOK` with `MessageOK`"));
}

#[test]
fn test_shape_refusals_node_eq_and_prop_sort() {
    // `NodeEq` is exempted as a Prop definition even if its printed `ty` is `Set`.
    let mut with_node_eq = base_defs();
    let _ne = with_node_eq.insert(
        "NodeEq".to_owned(),
        def_val(
            "NodeEq",
            id("Corelib.Init.Logic.True"),
            AstTerm::Sort("Set".to_owned()),
        ),
    );
    assert!(CoreShape::validate(&PrintedSpec::new(with_node_eq)).is_ok());

    // Literal `Sort("Prop")` inside `Step` is refused.
    let mut prop_sort = base_defs();
    let _st = prop_sort.insert(
        "Step".to_owned(),
        def_val(
            "Step",
            AstTerm::Fun {
                binders: vec![
                    Binder::new("s".to_owned(), pid("Node"), false),
                    Binder::new("e".to_owned(), pid("Event"), false),
                ],
                body: Box::new(AstTerm::Sort("Prop".to_owned())),
            },
            pid("NodeOut"),
        ),
    );
    assert!(CoreShape::validate(&PrintedSpec::new(prop_sort))
        .unwrap_err()
        .to_string()
        .contains("a proposition has no Rust counterpart"));
}

#[test]
fn test_shape_step_arity_and_extra_step_param_branches() {
    let make_step = |binders: Vec<Binder>| {
        let mut m = base_defs();
        let _st = m.insert(
            "Step".to_owned(),
            def_val(
                "Step",
                AstTerm::Fun {
                    binders,
                    body: Box::new(pid("mkOut")),
                },
                pid("NodeOut"),
            ),
        );
        CoreShape::validate(&PrintedSpec::new(m))
            .unwrap_err()
            .to_string()
    };

    assert!(
        make_step(vec![Binder::new("s".to_owned(), pid("Node"), false)])
            .contains("must take a `Node` and an `Event`")
    );

    let b = |name: &str, ty: AstTerm| Binder::new(name.to_owned(), ty, false);
    assert!(make_step(vec![
        b("s", pid("Node")),
        b("e", pid("Event")),
        b("extra", id(Z))
    ])
    .contains("`extra`"));
    assert!(make_step(vec![
        b("s", pid("Node")),
        b("s2", pid("Node")),
        b("e", pid("Event"))
    ])
    .contains("`s`"));
    assert!(make_step(vec![
        b("s", pid("Node")),
        b("extra", id(Z)),
        b("e", pid("Event"))
    ])
    .contains("`extra`"));
    assert!(make_step(vec![
        b("e", pid("Event")),
        b("extra", id(Z)),
        b("s", pid("Node"))
    ])
    .contains("`extra`"));
    assert!(make_step(vec![
        b("first", pid("Node")),
        b("b", pid("Node")),
        b("z_extra", id(Z)),
        b("s", pid("Node")),
        b("e", pid("Event")),
    ])
    .contains("`first`"));
}

#[test]
fn test_shape_of_message_defensive_checks() {
    let msg_to_ev = || AstTerm::Forall {
        binders: vec![Binder::new("m".to_owned(), pid("Message"), false)],
        body: Box::new(pid("Event")),
    };
    let good_match = || AstTerm::Match {
        scrutinee: Box::new(id("m")),
        has_as: false,
        ret: None,
        branches: vec![MatchBranch::new(
            format!("{PFX}Ping"),
            vec!["a".to_owned()],
            AstTerm::App {
                head: Box::new(pid("EvPing")),
                args: vec![Arg::new(id("a"))],
                explicit_implicit: false,
            },
        )],
    };
    let check = |body: AstTerm, ty: AstTerm| {
        CoreShape::validate(&PrintedSpec::new(cluster_defs(def_val(
            "of_message",
            body,
            ty,
        ))))
        .unwrap_err()
        .to_string()
    };

    let two_ty = AstTerm::Forall {
        binders: vec![
            Binder::new("a".to_owned(), id(Z), false),
            Binder::new("m".to_owned(), pid("Message"), false),
        ],
        body: Box::new(pid("Event")),
    };
    assert!(check(good_match(), two_ty).contains("Message -> Event"));

    let z_ty = AstTerm::Forall {
        binders: vec![Binder::new("x".to_owned(), id(Z), false)],
        body: Box::new(pid("Event")),
    };
    assert!(check(good_match(), z_ty).contains("Message -> Event"));

    assert!(check(good_match(), msg_to_ev()).contains("only a `Message` parameter"));

    let z_body = AstTerm::Fun {
        binders: vec![Binder::new("x".to_owned(), id(Z), false)],
        body: Box::new(good_match()),
    };
    assert!(check(z_body, msg_to_ev()).contains("only a `Message` parameter"));
}

#[test]
fn test_shape_of_message_branch_arity_checks() {
    let msg_to_ev = || AstTerm::Forall {
        binders: vec![Binder::new("m".to_owned(), pid("Message"), false)],
        body: Box::new(pid("Event")),
    };
    let check = |body: AstTerm, ty: AstTerm| {
        CoreShape::validate(&PrintedSpec::new(cluster_defs(def_val(
            "of_message",
            body,
            ty,
        ))))
        .unwrap_err()
        .to_string()
    };

    let wrong_msg_binders = AstTerm::Fun {
        binders: vec![Binder::new("m".to_owned(), pid("Message"), false)],
        body: Box::new(AstTerm::Match {
            scrutinee: Box::new(id("m")),
            has_as: false,
            ret: None,
            branches: vec![MatchBranch::new(
                format!("{PFX}Ping"),
                vec![],
                pid("EvPing"),
            )],
        }),
    };
    assert!(check(wrong_msg_binders, msg_to_ev()).contains("forward all arguments"));

    let wrong_ev_args = AstTerm::Fun {
        binders: vec![Binder::new("m".to_owned(), pid("Message"), false)],
        body: Box::new(AstTerm::Match {
            scrutinee: Box::new(id("m")),
            has_as: false,
            ret: None,
            branches: vec![MatchBranch::new(
                format!("{PFX}Ping"),
                vec!["a".to_owned()],
                AstTerm::App {
                    head: Box::new(pid("EvPing")),
                    args: vec![Arg::new(id("a")), Arg::new(id("a"))],
                    explicit_implicit: false,
                },
            )],
        }),
    };
    assert!(check(wrong_ev_args, msg_to_ev()).contains("forward all arguments"));
}
