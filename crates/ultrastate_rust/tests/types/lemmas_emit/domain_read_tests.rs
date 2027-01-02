// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust unit tests for per-field and per-variant `SubsetOf` emission in `Domain_read.v`
//! and the `Step_reads_*.v` rewrite step.

use std::collections::{BTreeMap, BTreeSet};

use ultrastate_rust::{
    emit_check_rs, emit_lemmas, plan_arm_cases, Arg, AstTerm, Binder, CoreDomains, CoreList,
    CoreShape, MatchBranch, PrintedDef, PrintedField, PrintedInductive, PrintedRecord, PrintedSpec,
    PrintedVariant, DEFAULT_ARM_BUDGET,
};

const Z: &str = "Corelib.Numbers.BinNums.Z";
const BOOL: &str = "Corelib.Init.Datatypes.bool";
const LIST: &str = "Corelib.Init.Datatypes.list";
const PFX: &str = "Proof.Spec.";
const AND: &str = "Corelib.Init.Logic.and";
const EQ: &str = "Corelib.Init.Logic.eq";
const LE: &str = "Stdlib.ZArith.BinInt.Z.le";
const SUBSET_OF: &str = "UltraState.Finite.SubsetOf";
const ZR: &str = "UltraState.Ranges.zr";

fn id(name: &str) -> AstTerm {
    AstTerm::Ident(name.to_owned())
}

fn pid(name: &str) -> AstTerm {
    AstTerm::Ident(format!("{PFX}{name}"))
}

fn app(head: AstTerm, args: Vec<AstTerm>) -> AstTerm {
    AstTerm::App {
        head: Box::new(head),
        args: args.into_iter().map(Arg::new).collect(),
        explicit_implicit: false,
    }
}

fn fun(name: &str, ty: AstTerm, body: AstTerm) -> AstTerm {
    AstTerm::Fun {
        binders: vec![Binder::new(name.to_owned(), ty, false)],
        body: Box::new(body),
    }
}

fn set_ty() -> AstTerm {
    AstTerm::Forall {
        binders: vec![Binder::new("_".to_owned(), id(Z), false)],
        body: Box::new(id(BOOL)),
    }
}

fn range_le(term: AstTerm, lo: i64, hi: i64) -> AstTerm {
    app(
        id(AND),
        vec![
            app(id(LE), vec![AstTerm::Int(lo), term.clone()]),
            app(id(LE), vec![term, AstTerm::Int(hi)]),
        ],
    )
}

fn subset_zr(target: AstTerm, lo: i64, hi: i64) -> AstTerm {
    app(
        id(SUBSET_OF),
        vec![
            app(id(ZR), vec![AstTerm::Int(lo), AstTerm::Int(hi)]),
            target,
        ],
    )
}

fn forall_in_zr(target: AstTerm, lo: i64, hi: i64) -> AstTerm {
    let hyp = app(
        id(EQ),
        vec![id(BOOL), app(target, vec![id("x")]), AstTerm::Bool(true)],
    );
    AstTerm::Forall {
        binders: vec![Binder::new("x".to_owned(), id(Z), false)],
        body: Box::new(AstTerm::Forall {
            binders: vec![Binder::new("_".to_owned(), hyp, false)],
            body: Box::new(range_le(id("x"), lo, hi)),
        }),
    }
}

fn mixed_subset_spec() -> PrintedSpec {
    let mut defs = BTreeMap::new();
    insert_mixed_types(&mut defs);
    insert_mixed_preds(&mut defs);
    insert_mixed_prog(&mut defs);
    PrintedSpec::new(defs)
}

fn insert_mixed_types(defs: &mut BTreeMap<String, PrintedDef>) {
    let _c = defs.insert(
        "Constants".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "Constants".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkConstants".to_owned(),
            vec![PrintedField::new("N".to_owned(), id(Z))],
        )),
    );
    let _n = defs.insert(
        "Node".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "Node".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkNode".to_owned(),
            vec![
                PrintedField::new("sub_f".to_owned(), set_ty()),
                PrintedField::new("all_f".to_owned(), set_ty()),
            ],
        )),
    );
    let _o = defs.insert(
        "NodeOut".to_owned(),
        PrintedDef::Record(PrintedRecord::new(
            "NodeOut".to_owned(),
            vec![],
            "Set".to_owned(),
            "mkOut".to_owned(),
            vec![
                PrintedField::new("node".to_owned(), pid("Node")),
                PrintedField::new("out".to_owned(), app(id(LIST), vec![pid("Node")])),
            ],
        )),
    );
    let _e = defs.insert(
        "Event".to_owned(),
        PrintedDef::Inductive(PrintedInductive::new(
            "Event".to_owned(),
            vec![],
            "Set".to_owned(),
            false,
            vec![
                PrintedVariant::new(
                    "UseSub".to_owned(),
                    vec![Binder::new("a1".to_owned(), set_ty(), false)],
                ),
                PrintedVariant::new(
                    "UseAll".to_owned(),
                    vec![Binder::new("a1".to_owned(), set_ty(), false)],
                ),
            ],
        )),
    );
}

fn insert_mixed_preds(defs: &mut BTreeMap<String, PrintedDef>) {
    let _h = defs.insert(
        "SubHelper".to_owned(),
        PrintedDef::Definition {
            name: format!("{PFX}SubHelper"),
            body: fun("q", set_ty(), subset_zr(id("q"), 0, 1)),
            ty: AstTerm::Sort("Prop".to_owned()),
        },
    );
    let _nok = defs.insert(
        "NodeOK".to_owned(),
        PrintedDef::Definition {
            name: format!("{PFX}NodeOK"),
            body: fun(
                "s",
                pid("Node"),
                app(
                    id(AND),
                    vec![
                        subset_zr(app(pid("sub_f"), vec![id("s")]), 0, 1),
                        forall_in_zr(app(pid("all_f"), vec![id("s")]), 0, 1),
                    ],
                ),
            ),
            ty: AstTerm::Sort("Prop".to_owned()),
        },
    );
    let _eok = defs.insert(
        "EventOK".to_owned(),
        PrintedDef::Definition {
            name: format!("{PFX}EventOK"),
            body: fun(
                "e",
                pid("Event"),
                AstTerm::Match {
                    scrutinee: Box::new(id("e")),
                    has_as: false,
                    ret: None,
                    branches: vec![
                        MatchBranch::new(
                            format!("{PFX}UseSub"),
                            vec!["q".to_owned()],
                            app(pid("SubHelper"), vec![id("q")]),
                        ),
                        MatchBranch::new(
                            format!("{PFX}UseAll"),
                            vec!["q".to_owned()],
                            forall_in_zr(id("q"), 0, 1),
                        ),
                    ],
                },
            ),
            ty: AstTerm::Sort("Prop".to_owned()),
        },
    );
}

fn insert_mixed_prog(defs: &mut BTreeMap<String, PrintedDef>) {
    let _init = defs.insert(
        "InitNode".to_owned(),
        PrintedDef::Definition {
            name: format!("{PFX}InitNode"),
            body: app(
                pid("mkNode"),
                vec![
                    fun("_", id(Z), AstTerm::Bool(false)),
                    fun("_", id(Z), AstTerm::Bool(false)),
                ],
            ),
            ty: pid("Node"),
        },
    );
    let _step = defs.insert(
        "Step".to_owned(),
        PrintedDef::Definition {
            name: format!("{PFX}Step"),
            body: fun(
                "s",
                pid("Node"),
                fun(
                    "e",
                    pid("Event"),
                    app(
                        pid("mkOut"),
                        vec![id("s"), id("Corelib.Init.Datatypes.nil")],
                    ),
                ),
            ),
            ty: AstTerm::Sort("Set".to_owned()),
        },
    );
    let _assump = defs.insert(
        "Assumptions".to_owned(),
        PrintedDef::Definition {
            name: format!("{PFX}Assumptions"),
            body: fun("c", pid("Constants"), id("Corelib.Init.Logic.True")),
            ty: AstTerm::Sort("Prop".to_owned()),
        },
    );
}

fn replace_event_ok_with_sub_helper(spec: &PrintedSpec) -> PrintedSpec {
    let mut defs: BTreeMap<String, PrintedDef> = spec
        .iter()
        .map(|(k, v)| (k.to_owned(), v.clone()))
        .collect();
    let _eok = defs.insert(
        "EventOK".to_owned(),
        PrintedDef::Definition {
            name: format!("{PFX}EventOK"),
            body: fun(
                "e",
                pid("Event"),
                AstTerm::Match {
                    scrutinee: Box::new(id("e")),
                    has_as: false,
                    ret: None,
                    branches: vec![
                        MatchBranch::new(
                            format!("{PFX}UseSub"),
                            vec!["q".to_owned()],
                            app(pid("SubHelper"), vec![id("q")]),
                        ),
                        MatchBranch::new(
                            format!("{PFX}UseAll"),
                            vec!["q".to_owned()],
                            app(pid("SubHelper"), vec![id("q")]),
                        ),
                    ],
                },
            ),
            ty: AstTerm::Sort("Prop".to_owned()),
        },
    );
    PrintedSpec::new(defs)
}

#[test]
fn test_domain_read_refuses_unconstrained_set_event_arg() {
    let spec = mixed_subset_spec();
    let list = CoreList::parse("crate mixed_core\ninstance mkConstants 1\n").unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &list).unwrap();
    let mut expected_reads = BTreeMap::new();
    let _s = expected_reads.insert("UseSub".to_owned(), BTreeSet::new());
    let _a = expected_reads.insert("UseAll".to_owned(), BTreeSet::new());
    let plans = plan_arm_cases(&shape, &domains, &expected_reads, DEFAULT_ARM_BUDGET).unwrap();
    let err_lem = emit_lemmas(&spec, &shape, &domains, &expected_reads, &plans)
        .unwrap_err()
        .to_string();
    assert!(
        err_lem.contains("UseAll") && err_lem.contains("SubsetOf"),
        "{err_lem}"
    );
    let err_chk = emit_check_rs(
        "mixed_core",
        &spec,
        &shape,
        &domains,
        &expected_reads,
        DEFAULT_ARM_BUDGET,
    )
    .unwrap_err()
    .to_string();
    assert!(
        err_chk.contains("UseAll") && err_chk.contains("SubsetOf"),
        "{err_chk}"
    );
}

#[test]
fn test_domain_read_subset_of_is_per_field_and_per_variant_and_step_reads_rewrites() {
    let ok_spec = replace_event_ok_with_sub_helper(&mixed_subset_spec());
    let list = CoreList::parse("crate mixed_core\ninstance mkConstants 1\n").unwrap();
    let shape = CoreShape::validate(&ok_spec).unwrap();
    let domains = CoreDomains::analyze(&ok_spec, &shape, &list).unwrap();
    let mut expected_reads = BTreeMap::new();
    let _s = expected_reads.insert("UseSub".to_owned(), BTreeSet::new());
    let _a = expected_reads.insert("UseAll".to_owned(), BTreeSet::new());
    let plans = plan_arm_cases(&shape, &domains, &expected_reads, DEFAULT_ARM_BUDGET).unwrap();
    let lemmas = emit_lemmas(&ok_spec, &shape, &domains, &expected_reads, &plans).unwrap();
    let domain_read = lemmas.get("Domain_read.v").unwrap();
    assert!(
        domain_read.contains("SubsetOf (zr 0 1) (sub_f s)"),
        "{domain_read}"
    );
    assert!(
        !domain_read.contains("SubsetOf (zr 0 1) (all_f s)"),
        "{domain_read}"
    );
    assert!(
        domain_read.contains("forall dx_0, all_f s dx_0 = true -> 0 <= dx_0 <= 1"),
        "{domain_read}"
    );
    assert!(
        domain_read.contains("| UseSub a_a1 => SubsetOf (zr 0 1) a_a1"),
        "{domain_read}"
    );
    let cover_sub = lemmas.get("Cover_UseSub.v").unwrap();
    assert!(cover_sub.contains("subset_of_ext"), "{cover_sub}");
    assert!(cover_sub.contains("events_ok_UseSub"), "{cover_sub}");

    let (check_rs, _) = emit_check_rs(
        "mixed_core",
        &ok_spec,
        &shape,
        &domains,
        &expected_reads,
        DEFAULT_ARM_BUDGET,
    )
    .unwrap();
    assert!(check_rs.contains("raw_cases_UseSub"), "{check_rs}");
    assert!(check_rs.contains("(mem ra_0)"), "{check_rs}");
    assert!(check_rs.contains("Cases_UseSub_{k}"), "{check_rs}");
    assert!(check_rs.contains("intern_plain_rows"), "{check_rs}");
    assert!(
        !check_rs.contains("fn write_plain_cases_arm("),
        "{check_rs}"
    );
    assert!(!check_rs.contains("fn fmt_event("), "{check_rs}");
    assert!(!check_rs.contains("(e_a1).bits()"), "{check_rs}");

    let rewrite_line = "repeat match goal with H : ?f s = ?f t |- _ => rewrite H end.";
    for arm in ["UseSub", "UseAll"] {
        let step_reads = lemmas.get(&format!("Step_reads_{arm}.v")).unwrap();
        assert!(step_reads.contains(rewrite_line), "{step_reads}");
    }
}
