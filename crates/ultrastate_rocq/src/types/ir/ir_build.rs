// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Arith, Set, Term, Ty};

impl Term {
    pub(crate) fn name(name: &str) -> Self {
        Self::Name(name.to_owned())
    }

    /// The conjunction of `items`, without those that are `TRUE`, the parts of one among them in
    /// its place.
    pub(crate) fn and(items: Vec<Term>) -> Self {
        let mut kept: Vec<Term> = Vec::new();
        for item in items {
            if item == Self::Bool(false) {
                return item;
            }
            if let Self::And(parts) = item {
                kept.extend(parts);
            } else if item != Self::Bool(true) {
                kept.push(item);
            }
        }
        match kept.len() {
            0 => Self::Bool(true),
            1 => kept.remove(0),
            _ => Self::And(kept),
        }
    }

    /// The disjunction of `items`, without those that are `FALSE`, the parts of one among them in
    /// its place.
    pub(crate) fn or(items: Vec<Term>) -> Self {
        let mut kept: Vec<Term> = Vec::new();
        for item in items {
            if item == Self::Bool(true) {
                return item;
            }
            if let Self::Or(parts) = item {
                kept.extend(parts);
            } else if item != Self::Bool(false) {
                kept.push(item);
            }
        }
        match kept.len() {
            0 => Self::Bool(false),
            1 => kept.remove(0),
            _ => Self::Or(kept),
        }
    }

    pub(crate) fn not(item: Term) -> Self {
        if let Self::Bool(value) = item {
            Self::Bool(!value)
        } else if let Self::Not(inner) = item {
            *inner
        } else {
            Self::Not(Box::new(item))
        }
    }

    pub(crate) fn implies(a: Term, b: Term) -> Self {
        if a == Self::Bool(true) || b == Self::Bool(true) {
            return b;
        }
        if a == Self::Bool(false) {
            return Self::Bool(true);
        }
        Self::Implies(Box::new(a), Box::new(b))
    }

    pub(crate) fn if_(condition: Term, a: Term, b: Term) -> Self {
        if let Self::Bool(value) = condition {
            return if value { a } else { b };
        }
        Self::If(Box::new(condition), Box::new(a), Box::new(b))
    }

    /// `a = b`, decided where both are strings or one is a known truth value.
    pub(crate) fn eq(ty: Ty, a: Term, b: Term) -> Self {
        if let (Self::Str(x), Self::Str(y)) = (&a, &b) {
            return Self::Bool(x == y);
        }
        Self::Eq(ty, Box::new(a), Box::new(b))
    }

    /// The field at `place` of `record`, whose projection is `field`.
    pub(crate) fn field(field: &str, place: usize, record: Term) -> Self {
        if let Self::Make(_, values) = &record
            && let Some(value) = values.get(place)
        {
            return value.clone();
        }
        Self::Field(field.to_owned(), Box::new(record))
    }

    pub(crate) fn component(place: usize, width: usize, tuple: Term) -> Self {
        if let Self::Tuple(items) = &tuple
            && let Some(item) = items.get(place)
        {
            return item.clone();
        }
        Self::Component(place, width, Box::new(tuple))
    }

    pub(crate) fn index(function: Term, at: Term) -> Self {
        if let Self::Lambda(x, body) = &function {
            return body.replace(x, &at);
        }
        Self::Index(Box::new(function), Box::new(at))
    }

    /// `x \in set`, decided where the form of the set decides it.
    pub(crate) fn is_in(x: Term, set: Set) -> Self {
        if let Set::Data(function, _) = set {
            return Self::index(*function, x);
        }
        if let Set::Values(values, ty) = &set {
            let equal = values
                .iter()
                .map(|value| Self::eq(ty.clone(), x.clone(), value.clone()));
            return Self::or(equal.collect());
        }
        if matches!(set, Set::Int) {
            return Self::Bool(true);
        }
        Self::In(Box::new(x), Box::new(set))
    }

    /// The integer this term is, if it is written as one.
    pub(crate) fn integer(&self) -> Option<i64> {
        if let Self::Int(value) = self {
            return Some(*value);
        }
        if let Self::Neg(inner) = self {
            return inner.integer().map(|value| -value);
        }
        None
    }
}

impl Set {
    /// `low..high`.
    pub(crate) fn range(low: Term, high: Term) -> Self {
        if low == Term::Int(0)
            && let Term::Arith(Arith::Sub, k, one) = &high
            && **one == Term::Int(1)
            && matches!(**k, Term::Name(_))
        {
            return Self::Members(None, k.clone());
        }
        Self::Range(Box::new(low), Box::new(high))
    }

    /// `a \cup b`, without an empty side.
    pub(crate) fn union(a: Set, b: Set) -> Self {
        if a.is_empty() {
            return b;
        }
        if b.is_empty() {
            return a;
        }
        Self::Union(Box::new(a), Box::new(b))
    }

    pub(crate) fn if_(condition: Term, a: Set, b: Set) -> Self {
        if let Term::Bool(value) = condition {
            return if value { a } else { b };
        }
        Self::If(Box::new(condition), Box::new(a), Box::new(b))
    }
}
