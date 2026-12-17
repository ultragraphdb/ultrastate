// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The guarded `EXCEPT`s the obligations evaluate: a key outside the domain of the function or
//! sequence an update changes fails the arm, where `tla-rs` leaves the value unchanged.

use ultrastate_tla::{ObligationSettings, ObligationSubject, Obligations, Violation};

use crate::utils_tests::process::{failure, fixture_model, in_own_process};

/// The arm `tag` of `ExceptDomain` fails to evaluate on a node and event that `want` accepts.
fn fails(o: &Obligations<'_>, tag: &str, want: impl Fn(&str, &str) -> bool) {
    let failed = failure(o.check_arm(tag));
    assert_eq!(failed.subject(), &ObligationSubject::Arm(tag.to_owned()));
    let Violation::Evaluation(message) = failed.violation() else {
        panic!("{failed}")
    };
    assert!(!message.is_empty());
    assert!(want(failed.state(), failed.event().unwrap()), "{failed}");
}

#[test]
pub fn an_except_outside_the_domain_fails_the_arm() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_except_outside_the_domain_fails_the_arm",
        || {
            let model = fixture_model("ExceptDomain");
            let o = Obligations::new(&model, ObligationSettings::new()).unwrap();
            fails(&o, "SeqOut", |_, event| event.contains("i |-> 0"));
            fails(&o, "FunOut", |_, event| event.contains("i |-> 2"));
            fails(&o, "Again", |state, _| state.contains("w |-> <<<<0>>>>"));
            for tag in ["SeqIn", "Refill", "Fields", "Deep", "ViaOp", "Note"] {
                let _report = o.check_arm(tag).unwrap();
            }
        },
    );
}

#[test]
fn an_abstracted_operator_is_checked_with_its_excepts_guarded() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_abstracted_operator_is_checked_with_its_excepts_guarded",
        || {
            let model = fixture_model("ExceptDomain");
            let settings = ObligationSettings::new().with_abstraction_limit(0);
            let o = Obligations::new(&model, settings).unwrap();
            let arm = o.arms().iter().find(|arm| arm.tag() == "ViaOp").unwrap();
            assert_eq!(arm.operators(), ["First".to_owned()]);
            // First fails on its own where q is empty; the arm never calls it there, so the
            // joint check finds the failure spurious.
            let report = o.check_arm("ViaOp").unwrap();
            let spurious = report.spurious().unwrap();
            let subject = ObligationSubject::Operator {
                operator: "First".to_owned(),
                arm: "ViaOp".to_owned(),
            };
            assert_eq!(spurious.subject(), &subject);
            assert!(spurious.state().contains("q |-> <<>>"), "{spurious}");
            assert!(matches!(spurious.violation(), Violation::Evaluation(_)));
        },
    );
}
