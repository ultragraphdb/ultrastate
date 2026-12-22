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
    /// The tables of the functions or the subsets of a set.
    Tables(Box<Set>),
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
            Self::Union(a, b) | Self::If(_, a, b) if a.is_empty() => b.element(),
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
            Self::Tables(set) => Ty::Table(Box::new(set.element())),
            Self::Match(_, arms, other) => {
                let mut sets = arms.iter().map(|arm| &arm.body).chain(other.as_deref());
                let first = sets.find(|set| !set.is_empty());
                first.map_or(Ty::Empty, Self::element)
            }
        }
    }

    /// Whether this is `{}`.
    pub(crate) fn is_empty(&self) -> bool {
        matches!(self, Self::Values(values, _) if values.is_empty())
    }

    /// Whether both are written as the same set. The name a definition gives one does not count.
    pub(crate) fn alike(&self, other: &Self) -> bool {
        if let (Self::Members(_, a), Self::Members(_, b)) = (self, other) {
            return a == b;
        }
        self == other
    }

    /// A set of integers that this one is a subset of, if its form tells one. `is_within` tells
    /// whether a value is an element of a set.
    pub(crate) fn base(&self, is_within: &impl Fn(&Term, &Set) -> bool) -> Option<Set> {
        match self {
            Self::Members(..) | Self::Range(..) => Some(self.clone()),
            Self::Data(_, base) => Some((**base).clone()),
            Self::Filter(_, set, _) | Self::Minus(set, _) => set.base(is_within),
            Self::Intersection(a, b) => a.base(is_within).or_else(|| b.base(is_within)),
            Self::Union(a, b) | Self::If(_, a, b) => {
                let base = a.base(is_within).or_else(|| b.base(is_within));
                base.filter(|base| a.is_part_of(base, is_within) && b.is_part_of(base, is_within))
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
            | Self::Tables(_)
            | Self::Elements(..)
            | Self::Match(..)
            | Self::Defined(..) => None,
        }
    }

    /// Whether the form of this set tells that `base` holds its elements.
    fn is_part_of(&self, base: &Set, is_within: &impl Fn(&Term, &Set) -> bool) -> bool {
        if let Self::Values(values, _) = self {
            return values.iter().all(|value| is_within(value, base));
        }
        if let Self::Union(a, b) | Self::If(_, a, b) = self {
            return a.is_part_of(base, is_within) && b.is_part_of(base, is_within);
        }
        self.base(is_within).is_some_and(|own| own.alike(base))
    }
}
