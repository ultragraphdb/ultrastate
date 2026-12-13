// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A process of its own, holding the model `TypingCases.cfg`: one definition per typing case.

#[cfg(test)]
mod cases {
    use std::path::PathBuf;
    use std::sync::OnceLock;

    use ultrastate_tla::{ClusterTypes, NodeTypes, Refusal, TlaModel, TlaType};

    fn model() -> &'static TlaModel {
        static MODEL: OnceLock<TlaModel> = OnceLock::new();
        let config =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/TypingCases.cfg");
        MODEL.get_or_init(|| TlaModel::load(&config).unwrap())
    }

    /// The refusal typing the definition `name` gives.
    fn refusal(name: &str) -> Refusal {
        model().type_of(name).unwrap_err().refusal().clone()
    }

    fn unsupported(name: &str) -> String {
        let Refusal::UnsupportedType(what) = refusal(name) else {
            panic!("{name}")
        };
        what
    }

    #[test]
    fn boolean_is_both_booleans() {
        assert_eq!(
            model().type_of("Flags").unwrap(),
            TlaType::Bool(vec![false, true])
        );
    }

    #[test]
    fn a_function_definition_or_parameters_have_no_set_type() {
        assert_eq!(unsupported("Fun"), "the function definition Fun");
        assert_eq!(unsupported("Param"), "Param, which takes parameters");
        assert_eq!(
            refusal("Absent"),
            Refusal::MissingDefinition("Absent".to_owned())
        );
    }

    #[test]
    fn unbounded_domains_are_refused() {
        assert_eq!(
            refusal("Strings"),
            Refusal::UnboundedDomain("STRING".to_owned())
        );
        assert_eq!(
            refusal("Naturals"),
            Refusal::UnboundedDomain("Nat".to_owned())
        );
    }

    #[test]
    fn mixed_unions_are_refused() {
        assert_eq!(
            unsupported("Mixed"),
            "Mixed, which mixes tagged records with other values"
        );
        assert_eq!(
            unsupported("RecordBeside"),
            "RecordBeside, a record set beside other values"
        );
        assert_eq!(
            unsupported("BadTag"),
            "a tag field that is not a set of strings"
        );
    }

    #[test]
    fn a_set_that_evaluates_to_neither_is_refused() {
        assert_eq!(
            unsupported("Words"),
            "Words: neither integers, strings, records nor booleans"
        );
        assert!(unsupported("Broken").starts_with("Broken: "));
    }

    #[test]
    fn a_node_that_is_not_a_record_set_is_refused() {
        let error = NodeTypes::read(model()).unwrap_err();
        assert_eq!(
            error.refusal(),
            &Refusal::UnsupportedType("Node, which is not a set of records".to_owned())
        );
        assert_eq!(error.location().map(|location| location.line()), Some(16));
    }

    #[test]
    fn a_variable_without_a_type_is_refused() {
        let error = ClusterTypes::read(model()).unwrap_err();
        assert_eq!(error.refusal(), &Refusal::UntypedVariable("y".to_owned()));
        assert_eq!(error.location().map(|location| location.line()), Some(4));
    }
}
