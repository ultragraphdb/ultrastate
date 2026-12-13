// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{ClusterTypes, IntDomain, Refusal, TlaType};

use crate::process::{in_own_process, load};

#[test]
fn a_variable_typed_twice_takes_the_intersection() {
    let name = "a_variable_typed_twice_takes_the_intersection";
    in_own_process(module_path!(), name, || {
        let types = ClusterTypes::read(&load("types_cases/TypesCases.cfg")).unwrap();
        let ty = |variable: &str| types.variable(variable).unwrap().ty().clone();
        assert_eq!(
            ty("x"),
            TlaType::Int(IntDomain::new(None, vec![0, 1, 2], None))
        );
        assert_eq!(
            ty("y"),
            TlaType::Int(IntDomain::new(Some("Big"), vec![0, 1], None))
        );
        let b = TlaType::Int(IntDomain::new(Some("B"), vec![0, 1, 2], None));
        assert_eq!(ty("z"), TlaType::Subset(Box::new(b)));
    });
}

#[test]
fn two_types_without_an_intersection_are_refused() {
    let name = "two_types_without_an_intersection_are_refused";
    in_own_process(module_path!(), name, || {
        let error = ClusterTypes::read(&load("types_cases/ClusterConflict.cfg")).unwrap_err();
        assert_eq!(
            error.refusal(),
            &Refusal::UnsupportedType(
                "x, which TypeOK types twice without an intersection".to_owned()
            )
        );
        let location = error.location().unwrap();
        assert_eq!((location.line(), location.column()), (5, 25));
    });
}

#[test]
fn a_variable_without_a_type_is_refused() {
    let name = "a_variable_without_a_type_is_refused";
    in_own_process(module_path!(), name, || {
        let error = ClusterTypes::read(&load("TypingCases.cfg")).unwrap_err();
        assert_eq!(error.refusal(), &Refusal::UntypedVariable("y".to_owned()));
        assert_eq!(error.location().map(|location| location.line()), Some(5));
    });
}
