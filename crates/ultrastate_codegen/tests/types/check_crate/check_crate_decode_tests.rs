// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The inverse of α the Synod check crate prints for each kind of type, and the root with the
//! helpers the types call.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ultrastate_codegen::{CheckCrate, CrateWriter, Generator, Provenance};

use crate::utils_tests::{bodies, scratch, synod_model};

/// The bodies of the Synod check crate's files, formatted by the crate writer.
fn written() -> &'static [(PathBuf, String)] {
    static FILES: OnceLock<Vec<(PathBuf, String)>> = OnceLock::new();
    FILES.get_or_init(|| {
        let generated = Generator::new(synod_model(), true).generate().unwrap();
        let check = CheckCrate::new(&generated, synod_model(), "paxos_single", "c.cfg").unwrap();
        let dir = scratch("check_crate_decode_written");
        let provenance = Provenance::new("t", "S.tla", "c", true, "N = 3", "gen");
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

/// `text` holds each of `parts`.
fn holds(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part} in\n{text}");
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
fn decodes_a_union_by_its_tag_and_the_fields_of_the_variant() {
    holds(
        decode("event"),
        &[
            "use super::{record, tag};",
            "match tag(value, \"Event\")? {",
            "\"SendLastVote\" => send_last_vote_variant(value),",
            "\"NextBallot\" => next_ballot_variant(value),",
            "_ => Err(DecodeError::new(\"Event\", value, \"a tag the type lacks\")),",
            "fn send_last_vote_variant(value: &Value) -> Result<Event, DecodeError> {\n    \
             let [_] = record(value, \"Event\", [\"tag\"])?;\n    Ok(Event::SendLastVote)",
            "    let [_, x0, x1] = record(value, \"Event\", [\"tag\", \"to\", \"b\"])?;\n    \
             Ok(Event::NextBallot {\n        to: Decode::decode(&x0)?,\n        b: Decode::decode(&x1)?,",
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
            // `Int` is `i8` at Synod's bounds.
            "impl Decode for Int {",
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
