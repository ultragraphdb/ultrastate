// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Set, Ty};

/// An operator on two integers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Arith {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

/// An arm of a `match` on a message or an event: the constructor, the variables it binds and the
/// value.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Arm<T> {
    pub(crate) constructor: String,
    pub(crate) binders: Vec<String>,
    pub(crate) body: T,
}

/// A value: an integer, a truth value, a record, a message, a function or a sequence.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Term {
    Int(i64),
    Bool(bool),
    /// A string no enumeration is known for yet.
    Str(String),
    /// A constant, a definition without parameters, an element of an enumeration, a variable.
    Name(String),
    /// A use of a `LET` definition, by its place among those of the definition being read.
    LetRef(usize),
    Let(String, Box<Term>, Box<Term>),
    /// A definition applied to values.
    Call(String, Vec<Term>),
    /// A definition of the cluster applied to the state and to values.
    OfState(String, Vec<Term>),
    /// A state variable.
    Var(String),
    Arith(Arith, Box<Term>, Box<Term>),
    Neg(Box<Term>),
    Lt(Box<Term>, Box<Term>),
    Le(Box<Term>, Box<Term>),
    Eq(Ty, Box<Term>, Box<Term>),
    Not(Box<Term>),
    And(Vec<Term>),
    Or(Vec<Term>),
    Implies(Box<Term>, Box<Term>),
    If(Box<Term>, Box<Term>, Box<Term>),
    Match(Box<Term>, Vec<Arm<Term>>, Option<Box<Term>>),
    Field(String, Box<Term>),
    /// The constructor of a record on the values of its fields, in order.
    Make(String, Vec<Term>),
    /// A message or an event of known tag: its constructor and the values of its fields.
    Tagged(String, Vec<Term>),
    /// A message as the event of its arrival.
    OfMessage(Box<Term>),
    Index(Box<Term>, Box<Term>),
    Lambda(String, Box<Term>),
    Update(Box<Term>, Box<Term>, Box<Term>),
    /// A subset as a function to truth values.
    Characteristic(Box<Set>),
    In(Box<Term>, Box<Set>),
    Subset(Box<Set>, Box<Set>),
    All(String, Box<Set>, Box<Term>),
    Exists(String, Box<Set>, Box<Term>),
    /// As `All` and `Exists` over the messages of one constructor.
    AllOf(String, Vec<String>, Box<Set>, Box<Term>),
    ExistsOf(String, Vec<String>, Box<Set>, Box<Term>),
    Choose(String, Box<Set>, Box<Term>),
    /// The number of elements of a subset of `0..(k - 1)`: `k` and the subset.
    Card(Box<Term>, Box<Set>),
    /// Whether a subset of `0..(k - 1)` holds more than half of it.
    Majority(Box<Term>, Box<Set>),
    Sequence(Vec<Term>),
    Len(Box<Term>),
    Concat(Box<Term>, Box<Term>),
    /// The element at an index from 1, and the sequence's element type.
    At(Ty, Box<Term>, Box<Term>),
    /// `[x \in 1..k |-> body]`.
    SequenceOf(String, Box<Term>, Box<Term>),
    Tuple(Vec<Term>),
    /// The component at an index from 0 of a tuple of the given width.
    Component(usize, usize, Box<Term>),
}
