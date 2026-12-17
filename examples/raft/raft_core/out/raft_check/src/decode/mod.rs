// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 95840f9b6d116c01197e01e43db62183949e09ee535a023c2a2ee56be44e98ad

//! The inverse of α: each type of `raft` from its `tla-rs` value, one module per type, and the
//! integers, Booleans, sets of integers, functions and sequences the types hold. A value that is α
//! of no value of its type is an error.

mod entry;
mod entry_seq1;
mod entry_seq2;
mod event;
mod index_term_term_value_set;
mod index_term_value_set;
mod local_event;
mod message;
mod message_seq2;
mod message_set;
mod node;
mod node_out;
mod role;
mod term_index_term_value_set;
mod term_server_set;

use raft::{Int, Set};
use ultrastate_tla::Value;

use crate::{Decode, DecodeError};

/// A Boolean from itself.
impl Decode for bool {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        if let Value::Bool(b) = value {
            Ok(*b)
        } else {
            Err(DecodeError::new("bool", value, "not a Boolean"))
        }
    }
}

/// An integer as computed from itself.
impl Decode for i32 {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        if let Value::Int(n) = value {
            Ok(*n)
        } else {
            Err(DecodeError::new("i32", value, "not an integer"))
        }
    }
}

/// An array of `N` elements from the function from each index in `0..N` to its element.
impl<T: Decode, const N: usize> Decode for [T; N] {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let wrong = |why: &str| DecodeError::new("an array", value, why);
        let over_indexes = |keys: &[Value]| {
            keys.len() == N
                && (0_i32..)
                    .zip(keys)
                    .all(|(i, key)| matches!(key, Value::Int(k) if *k == i))
        };
        let images: &[Value] = if let Value::Func(function) = value {
            if !over_indexes(&function.keys) {
                return Err(wrong("not a function over 0..N"));
            }
            &function.values
        } else if matches!(value, Value::Tuple(items) if N == 0 && items.is_empty()) {
            &[]
        } else {
            return Err(wrong("not a function over 0..N"));
        };
        let elements = images
            .iter()
            .map(T::decode)
            .collect::<Result<Vec<_>, _>>()?;
        <[T; N]>::try_from(elements).map_err(|_| wrong("not N elements"))
    }
}

/// An `Option` from a sequence of at most one item.
impl<T: Decode> Decode for Option<T> {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match items(value, "an Option")?.as_slice() {
            [] => Ok(None),
            [x] => Ok(Some(T::decode(x)?)),
            _ => Err(DecodeError::new("an Option", value, "more than one item")),
        }
    }
}

/// A set of integers from the set of the positions of its bits; an element is refused outside
/// the values a set holds, 0..=2.
impl Decode for Set {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let mut set: Set = 0;
        for x in elements(value, "Set")? {
            let bit = i32::decode(&x)
                .ok()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|bit| (0..=2).contains(bit))
                .ok_or_else(|| DecodeError::new("Set", value, "an element outside its values"))?;
            let one: Set = 1;
            set |= one << bit;
        }
        Ok(set)
    }
}

/// An integer as stored from itself; refused outside -1..=3, the model's integers.
impl Decode for Int {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let n = i32::decode(value)?;
        if !(-1..=3).contains(&n) {
            return Err(DecodeError::new(
                "Int",
                value,
                "outside the model's integers",
            ));
        }
        Int::try_from(n).map_err(|_| DecodeError::new("Int", value, "outside the stored integers"))
    }
}

/// The values of the fields `names` of `value`, a record of `ty` of exactly those fields.
fn record<const K: usize>(
    value: &Value,
    ty: &str,
    names: [&str; K],
) -> Result<[Value; K], DecodeError> {
    let Value::Func(record) = value else {
        return Err(DecodeError::new(ty, value, "not a record"));
    };
    if record.keys.len() != K {
        return Err(DecodeError::new(ty, value, "a record of other fields"));
    }
    let fields = names
        .iter()
        .map(|name| {
            record
                .keys
                .iter()
                .position(|key| matches!(key, Value::Str(key) if key.as_str() == *name))
                .and_then(|at| record.values.get(at).cloned())
                .ok_or_else(|| DecodeError::new(ty, value, &format!("no field {name}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    <[Value; K]>::try_from(fields)
        .map_err(|_| DecodeError::new(ty, value, "a record of other fields"))
}

/// The tag of `value`, a record of the union `ty`.
fn tag(value: &Value, ty: &str) -> Result<&'static str, DecodeError> {
    let Value::Func(record) = value else {
        return Err(DecodeError::new(ty, value, "not a record"));
    };
    record
        .keys
        .iter()
        .position(|key| matches!(key, Value::Str(key) if key.as_str() == "tag"))
        .and_then(|at| record.values.get(at))
        .and_then(|tag| {
            if let Value::Str(tag) = tag {
                Some(tag.as_str())
            } else {
                None
            }
        })
        .ok_or_else(|| DecodeError::new(ty, value, "no tag"))
}

/// The string `value`, of the enum `ty`.
fn string(value: &Value, ty: &str) -> Result<&'static str, DecodeError> {
    if let Value::Str(text) = value {
        Ok(text.as_str())
    } else {
        Err(DecodeError::new(ty, value, "not a string"))
    }
}

/// The items of `value`, a sequence of `ty`.
fn items(value: &Value, ty: &str) -> Result<Vec<Value>, DecodeError> {
    if let Value::Tuple(items) = value {
        Ok(items.to_vec())
    } else {
        Err(DecodeError::new(ty, value, "not a sequence"))
    }
}

/// The `K` items of `value`, a tuple of an element of `ty`.
fn tuple<const K: usize>(value: &Value, ty: &str) -> Result<[Value; K], DecodeError> {
    let items = items(value, ty)?;
    <[Value; K]>::try_from(items)
        .map_err(|_| DecodeError::new(ty, value, "a tuple of another length"))
}

/// The elements of `value`, a set of `ty`.
fn elements(value: &Value, ty: &str) -> Result<Vec<Value>, DecodeError> {
    if !value.is_set() {
        return Err(DecodeError::new(ty, value, "not a set"));
    }
    value
        .elements()
        .map(|elements| elements.to_vec())
        .map_err(|error| DecodeError::new(ty, value, &error.0))
}
