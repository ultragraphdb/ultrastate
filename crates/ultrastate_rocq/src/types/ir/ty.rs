// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Set;

/// Which of the two unions of records told apart by `tag`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnionTy {
    Message,
    Event,
}

/// The type of a term.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ty {
    Int,
    Bool,
    /// A string not yet known to be of an enumeration.
    Str,
    /// A set of strings, by its Rocq name.
    Enum(String),
    /// A set of records, by its Rocq name.
    Record(String),
    Union(UnionTy),
    /// `[node |-> ..., out |-> ...]`.
    Out,
    /// A function on a set of integers.
    Fun(Box<Set>, Box<Ty>),
    /// A subset of a set of integers, as a field or an argument holds one.
    Subset(Box<Set>),
    /// A set that a state variable holds.
    SetOf(Box<Ty>),
    Seq(Box<Ty>),
    /// A function or a subset, of the type given, as a message holds it: the list of its values.
    Table(Box<Ty>),
    /// `<<>>`, a sequence of any type.
    Empty,
    Tuple(Vec<Ty>),
}

impl Ty {
    /// Whether both are one type. Functions on two sets are of two types, though Rocq, which
    /// knows no domains, has one for them.
    pub(crate) fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Fun(s, a), Self::Fun(t, b)) => s.alike(t) && a.same(b),
            (Self::SetOf(a), Self::SetOf(b)) => a.same(b),
            (Self::Subset(a), Self::Subset(b)) => a.alike(b),
            (Self::Empty, Self::Seq(_) | Self::Empty) | (Self::Seq(_), Self::Empty) => true,
            (Self::Seq(a), Self::Seq(b)) | (Self::Table(a), Self::Table(b)) => a.same(b),
            (Self::Tuple(a), Self::Tuple(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.same(y))
            }
            (a, b) => a == b,
        }
    }

    /// Whether a value of one may be an element of a set of the other: their domains aside,
    /// and a subset of integers or of tuples aside a set of them.
    pub(crate) fn fits(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Fun(_, a), Self::Fun(_, b))
            | (Self::SetOf(a), Self::SetOf(b))
            | (Self::Seq(a), Self::Seq(b)) => a.fits(b),
            (Self::Subset(_), Self::Subset(_) | Self::SetOf(_))
            | (Self::SetOf(_), Self::Subset(_))
            | (Self::Empty, Self::Seq(_) | Self::Empty)
            | (Self::Seq(_), Self::Empty) => true,
            (Self::Tuple(a), Self::Tuple(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.fits(y))
            }
            (a, b) => a == b,
        }
    }

    /// Whether a value holds a function, so that Rocq's `=` tells apart what TLA+ does not.
    /// `of` gives the types of a record's fields.
    pub(crate) fn has_function(&self, of: &impl Fn(&str) -> Vec<Ty>) -> bool {
        match self {
            Self::Fun(..) | Self::Subset(_) => true,
            Self::Record(name) => of(name).iter().any(|ty| ty.has_function(of)),
            Self::Seq(item) | Self::SetOf(item) => item.has_function(of),
            Self::Tuple(items) => items.iter().any(|ty| ty.has_function(of)),
            Self::Int
            | Self::Bool
            | Self::Str
            | Self::Enum(_)
            | Self::Union(_)
            | Self::Out
            | Self::Table(_)
            | Self::Empty => false,
        }
    }
}
