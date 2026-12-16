// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The inverse of α the Synod check crate prints for each kind of type, and the root with the
//! helpers the types call; and the committed check crate's inverse, which refuses each value
//! that is α of no value of its type.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use paxos_single::{Event, Int, Message, NodeOut, Set};
use paxos_single_check::Decode;
use ultrastate_codegen::{CheckCrate, CrateWriter, Generator, Provenance};
use ultrastate_tla::{Oracle, Value};

use crate::utils_tests::{assert_code_contains, bodies, scratch, synod_model};

/// The bodies of the Synod check crate's files, formatted by the crate writer.
fn written() -> &'static [(PathBuf, String)] {
    static FILES: OnceLock<Vec<(PathBuf, String)>> = OnceLock::new();
    FILES.get_or_init(|| {
        let generated = Generator::new(synod_model(), true).generate().unwrap();
        let check = CheckCrate::new(&generated, synod_model(), "paxos_single", "c.cfg").unwrap();
        let dir = scratch("check_crate_decode_written");
        let provenance = Provenance::new("t", "S.tla", "c", "N = 3", "gen");
        let _report = CrateWriter::new(&dir)
            .write(&check.files(), &provenance)
            .unwrap();
        bodies(&dir)
    })
}

/// The body of the generated file `src/decode/<name>.rs`.
fn decode(name: &str) -> &'static str {
    let path = Path::new("src/decode").join(format!("{name}.rs"));
    written()
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, body)| body.as_str())
        .unwrap_or_else(|| panic!("no file {}", path.display()))
}

/// `text` holds each of `parts`, whitespace aside.
fn holds(text: &str, parts: &[&str]) {
    for part in parts {
        assert_code_contains(text, part);
    }
}

#[test]
fn decodes_a_struct_through_its_checked_constructor_an_integer_as_i32() {
    holds(
        decode("node"),
        &[
            "use paxos_single::Node;",
            "use super::record;",
            "] = record(\n            value,\n            \"Node\",\n            [\n                \"me\",",
            "        Node::try_new(\n            i32::decode(&x0)?,",
            "            Decode::decode(&x6)?,\n            Decode::decode(&x7)?,",
            ".ok_or_else(|| DecodeError::new(\"Node\", value, \"a field outside its set\"))",
        ],
    );
}

#[test]
fn decodes_an_enum_by_its_string() {
    holds(
        decode("status"),
        &[
            "use super::string;",
            "match string(value, \"Status\")? {",
            "\"idle\" => Ok(Status::Idle),",
            "\"polling\" => Ok(Status::Polling),",
            "_ => Err(DecodeError::new(\"Status\", value, \"a string the type lacks\")),",
        ],
    );
}

#[test]
fn decodes_a_union_by_its_tag_through_the_checked_constructor_of_the_variant() {
    holds(
        decode("event"),
        &[
            "use super::{record, tag};",
            "match tag(value, \"Event\")? {",
            "\"SendLastVote\" => send_last_vote_variant(value),",
            "\"NextBallot\" => next_ballot_variant(value),",
            "_ => Err(DecodeError::new(\"Event\", value, \"a tag the type lacks\")),",
            "fn send_last_vote_variant(value: &Value) -> Result<Event, DecodeError> {\n    \
             let [_] = record(value, \"Event\", [\"tag\"])?;\n    Ok(Event::send_last_vote())",
            "    let [_, x0, x1] = record(value, \"Event\", [\"tag\", \"to\", \"b\"])?;\n    \
             Event::next_ballot(i32::decode(&x0)?, i32::decode(&x1)?)\n        .ok_or_else(|| \
             DecodeError::new(\"Event\", value, \"a field outside its set\"))",
        ],
    );
}

#[test]
fn decodes_a_bitset_struct_from_its_elements_through_its_checked_constructor() {
    holds(
        decode("ballot_decree_set"),
        &[
            "use super::{elements, tuple};",
            "let [x0, x1] = tuple(x, \"BallotDecreeSet\")?;",
            "Ok((i32::decode(&x0)?, i32::decode(&x1)?))",
            "BallotDecreeSet::try_from_elements(elements)",
        ],
    );
    holds(
        decode("message_set"),
        &[
            "use paxos_single::{Message, MessageSet};",
            ".map(<Message as Decode>::decode)",
            "MessageSet::try_from_elements(elements)",
        ],
    );
}

#[test]
fn the_root_decodes_the_values_the_types_hold_and_holds_the_helpers_they_call() {
    let root = decode("mod");
    holds(
        root,
        &[
            "mod ballot_decree_set;\nmod event;",
            "impl Decode for bool {",
            "impl Decode for i32 {",
            "impl Decode for Set {",
            "impl<T: Decode, const N: usize> Decode for [T; N] {",
            "impl<T: Decode> Decode for Option<T> {",
            // `Int` is `i8` at Synod's bounds, its values -1..=2.
            "impl Decode for Int {",
            "        if !(-1..=2).contains(&n) {\n            return Err(DecodeError::new(",
            "/// the values a set holds, 0..=2.",
            "                .filter(|bit| (0..=2).contains(bit))",
        ],
    );
    for helper in ["record", "tag", "string", "items", "tuple", "elements"] {
        assert_eq!(
            root.matches(&format!("\nfn {helper}")).count(),
            1,
            "{helper}"
        );
    }
}

/// The oracle of the Synod model, which builds the values the decoders are handed.
fn oracle() -> &'static Oracle {
    static ORACLE: OnceLock<Oracle> = OnceLock::new();
    ORACLE.get_or_init(|| Oracle::new(synod_model()).unwrap())
}

/// The record of `fields`, tagged `tag`.
fn tagged(tag: &str, fields: Vec<(&'static str, Value)>) -> Value {
    let mut all = vec![("tag", Value::str(tag))];
    all.extend(fields);
    oracle().record(all)
}

/// `value`'s decoding to `T` is refused as `why`.
fn refused<T: Decode + std::fmt::Debug>(value: &Value, ty: &str, why: &str) {
    let error = T::decode(value).unwrap_err();
    assert_eq!((error.ty(), error.why()), (ty, why), "{value}");
}

#[test]
fn the_committed_decoders_refuse_a_value_that_is_alpha_of_no_value_of_the_type() {
    let next_ballot = tagged(
        "NextBallot",
        vec![("to", Value::Int(7)), ("b", Value::Int(-1))],
    );
    refused::<Message>(&next_ballot, "Message", "a field outside its set");
    let seven = oracle().set(vec![Value::Int(7)]).unwrap();
    let start_polling = tagged(
        "StartPolling",
        vec![("q", seven.clone()), ("d", Value::Int(9))],
    );
    refused::<Event>(&start_polling, "Set", "an element outside its values");
    let success = tagged(
        "Success",
        vec![("to", Value::Int(100)), ("d", Value::Int(100))],
    );
    let node = oracle().init_node(&Value::Int(0)).unwrap();
    let node_out = oracle().record(vec![("node", node), ("out", Value::tuple(vec![success]))]);
    refused::<NodeOut>(&node_out, "Message", "a field outside its set");
    refused::<Set>(&seven, "Set", "an element outside its values");
    refused::<Int>(&Value::Int(3), "Int", "outside the model's integers");
    let polled = tagged(
        "StartPolling",
        vec![
            (
                "q",
                oracle().set(vec![Value::Int(1), Value::Int(2)]).unwrap(),
            ),
            ("d", Value::Int(1)),
        ],
    );
    assert_eq!(
        Event::decode(&polled).unwrap(),
        Event::start_polling(0b110, 1).unwrap()
    );
    assert_eq!(Int::decode(&Value::Int(-1)).unwrap(), -1);
}
