// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Arm, Term, Ty, UnionTy};

/// A set, as the domain of a type or a quantifier, or as the value of a state variable.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Set {
    /// `0..(k - 1)`, with the name of the definition that gives it, if one does.
    Members(Option<String>, Box<Term>),
    Range(Box<Term>, Box<Term>),
    Nat,
    Int,
    Booleans,
    /// The strings of an enumeration.
    Enum(String),
    Values(Vec<Term>, Ty),
    Union(Box<Set>, Box<Set>),
    Intersection(Box<Set>, Box<Set>),
    Minus(Box<Set>, Box<Set>),
    Filter(String, Box<Set>, Box<Term>),
    /// `{body : x \in S, ...}`.
    Image(Vec<(String, Set)>, Box<Term>, Ty),
    /// A subset held in a value, and the set it is a subset of.
    Data(Box<Term>, Box<Set>),
    /// The set a state variable holds, or a function that one holds yields.
    State(Box<Term>, Ty),
    Subsets(Box<Set>),
    Product(Vec<Set>),
    /// The values of a record type, by its Rocq name.
    Record(String),
    /// The messages or events of some constructors.
    Cases(UnionTy, Vec<String>),
    Functions(Box<Set>, Box<Set>),
    Sequences(Box<Set>, Box<Term>),
    /// `Range(sq)`: the elements of a sequence.
    Elements(Box<Term>, Ty),
    If(Box<Term>, Box<Set>, Box<Set>),
    Match(Box<Term>, Vec<Arm<Set>>, Option<Box<Set>>),
    /// A set the cluster defines over its state: the use of the definition.
    Defined(Box<Term>, Ty),
}

impl Set {
    /// The type of the set's elements.
    pub(crate) fn element(&self) -> Ty {
        match self {
            Self::Members(..) | Self::Range(..) | Self::Nat | Self::Int | Self::Data(..) => Ty::Int,
            Self::Booleans => Ty::Bool,
            Self::Enum(name) => Ty::Enum(name.clone()),
            Self::Values(_, ty)
            | Self::Image(_, _, ty)
            | Self::State(_, ty)
            | Self::Elements(_, ty)
            | Self::Defined(_, ty) => ty.clone(),
            Self::Union(a, b) if a.is_empty() => b.element(),
            Self::Union(a, _)
            | Self::Intersection(a, _)
            | Self::Minus(a, _)
            | Self::Filter(_, a, _)
            | Self::If(_, a, _) => a.element(),
            Self::Subsets(base) => Ty::Subset(base.clone()),
            Self::Product(sets) => Ty::Tuple(sets.iter().map(Self::element).collect()),
            Self::Record(name) => Ty::Record(name.clone()),
            Self::Cases(union, _) => Ty::Union(*union),
            Self::Functions(domain, to) => Ty::Fun(domain.clone(), Box::new(to.element())),
            Self::Sequences(items, _) => Ty::Seq(Box::new(items.element())),
            Self::Match(_, arms, other) => {
                let first = arms.first().map(|arm| &arm.body).or(other.as_deref());
                first.map_or(Ty::Empty, Self::element)
            }
        }
    }

    /// Whether this is `{}`.
    pub(crate) fn is_empty(&self) -> bool {
        matches!(self, Self::Values(values, _) if values.is_empty())
    }

    /// The set of integers that this one, a field's value or built from fields' values, is a
    /// subset of, if its form tells.
    pub(crate) fn base(&self) -> Option<Set> {
        match self {
            Self::Members(..) | Self::Range(..) => Some(self.clone()),
            Self::Data(_, base) => Some((**base).clone()),
            Self::Filter(_, set, _) | Self::Minus(set, _) => set.base(),
            Self::Union(a, b) | Self::Intersection(a, b) | Self::If(_, a, b) => {
                a.base().or_else(|| b.base())
            }
            Self::Nat
            | Self::Int
            | Self::Booleans
            | Self::Enum(_)
            | Self::Values(..)
            | Self::Image(..)
            | Self::State(..)
            | Self::Subsets(_)
            | Self::Product(_)
            | Self::Record(_)
            | Self::Cases(..)
            | Self::Functions(..)
            | Self::Sequences(..)
            | Self::Elements(..)
            | Self::Match(..)
            | Self::Defined(..) => None,
        }
    }
}
