// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{IntDomain, NodeTypes, Refusal, TlaType};

use crate::process::{in_own_process, load};

fn int(name: &str, values: &[i64]) -> TlaType {
    TlaType::Int(IntDomain::new(Some(name), values.to_vec(), None))
}

#[test]
fn each_field_takes_its_domain_once_and_by_its_name() {
    let name = "each_field_takes_its_domain_once_and_by_its_name";
    in_own_process(module_path!(), name, || {
        let types = NodeTypes::read(&load("types_cases/TypesCases.cfg")).unwrap();
        let node = types.node();
        let field = |field: &str| node.field(field).unwrap().ty().clone();
        assert_eq!(field("v"), int("Big", &[0, 1]));
        assert_eq!(field("w"), int("Alias", &[0, 1, 2]));
        assert_eq!(field("b"), int("B", &[0, 1, 2]));
        assert_eq!(field("l"), int("D", &[0, 1, 2]));
        let domains: Vec<Option<&str>> = types.domains().iter().map(IntDomain::name).collect();
        assert_eq!(domains, [Some("Big"), Some("B"), Some("Alias"), Some("D")]);
        assert_eq!(types.domain("Alias").map(IntDomain::upper), Some(Some(2)));
    });
}

#[test]
fn a_node_that_is_not_a_record_set_is_refused() {
    let name = "a_node_that_is_not_a_record_set_is_refused";
    in_own_process(module_path!(), name, || {
        let error = NodeTypes::read(&load("TypingCases.cfg")).unwrap_err();
        assert_eq!(
            error.refusal(),
            &Refusal::UnsupportedType("Node, which is not a set of records".to_owned())
        );
        assert_eq!(error.location().map(|location| location.line()), Some(16));
    });
}

#[test]
fn node_out_declares_the_outbox_capacity() {
    let name = "node_out_declares_the_outbox_capacity";
    in_own_process(module_path!(), name, || {
        let types = NodeTypes::read(&load("SeqNode.cfg")).unwrap();
        // NodeOut == [node : Node, out : BSeq(Message, Cap + 1)] with Cap == 2.
        assert_eq!(types.capacity(), 3);
        let result = types.step_result().unwrap();
        assert_eq!(result.name(), Some("NodeOut"));
        let TlaType::Seq(out) = result.field("out").unwrap().ty() else {
            panic!("out is not a sequence type")
        };
        assert_eq!(out.element(), &TlaType::Union(types.message().clone()));
        let TlaType::Seq(q) = types.node().field("q").unwrap().ty() else {
            panic!("q is not a sequence type")
        };
        assert_eq!(q.capacity(), 2);
    });
}

#[test]
fn a_node_out_other_than_node_and_a_bseq_of_messages_is_refused() {
    let name = "a_node_out_other_than_node_and_a_bseq_of_messages_is_refused";
    in_own_process(module_path!(), name, || {
        let error = NodeTypes::read(&load("SeqBadResult.cfg")).unwrap_err();
        let what = "NodeOut, which is not a [node : Node, out : BSeq(Message, n)]";
        assert_eq!(error.refusal(), &Refusal::UnsupportedType(what.to_owned()));
        assert_eq!(error.location().map(|location| location.line()), Some(8));
    });
}

#[test]
fn a_bseq_other_than_bounded_seqs_has_no_type() {
    let name = "a_bseq_other_than_bounded_seqs_has_no_type";
    in_own_process(module_path!(), name, || {
        let error = NodeTypes::read(&load("SeqRedefined.cfg")).unwrap_err();
        assert_eq!(error.refusal(), &Refusal::RedefinedBSeq);
        assert_eq!(error.location().map(|location| location.line()), Some(5));
    });
}
