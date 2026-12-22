// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Arm, Set, Term, Ty};

fn boxed(term: &Term, f: &mut impl FnMut(&Term) -> Term) -> Box<Term> {
    Box::new(f(term))
}

fn all(terms: &[Term], f: &mut impl FnMut(&Term) -> Term) -> Vec<Term> {
    terms.iter().map(f).collect()
}

fn set(of: &Set, f: &mut impl FnMut(&Term) -> Term) -> Box<Set> {
    Box::new(of.map(f))
}

impl Term {
    /// This term with `f` applied to each term directly in it, those in its sets included.
    pub(crate) fn map(&self, f: &mut impl FnMut(&Term) -> Term) -> Term {
        match self {
            Self::Int(_)
            | Self::Bool(_)
            | Self::Str(_)
            | Self::Name(_)
            | Self::LetRef(_)
            | Self::Var(_) => self.clone(),
            Self::Neg(_)
            | Self::Not(_)
            | Self::Field(..)
            | Self::OfMessage(_)
            | Self::Lambda(..)
            | Self::Len(_)
            | Self::Component(..) => self.map_one(f),
            Self::Call(name, args) => Self::Call(name.clone(), all(args, f)),
            Self::OfState(name, args) => Self::OfState(name.clone(), all(args, f)),
            Self::Make(name, args) => Self::Make(name.clone(), all(args, f)),
            Self::Tagged(name, args) => Self::Tagged(name.clone(), all(args, f)),
            Self::And(items) => Self::And(all(items, f)),
            Self::Or(items) => Self::Or(all(items, f)),
            Self::Sequence(items) => Self::Sequence(all(items, f)),
            Self::Tuple(items) => Self::Tuple(all(items, f)),
            Self::If(c, a, b) => Self::If(boxed(c, f), boxed(a, f), boxed(b, f)),
            Self::Update(g, k, v) => Self::Update(boxed(g, f), boxed(k, f), boxed(v, f)),
            Self::Match(on, arms, other) => {
                let on = boxed(on, f);
                let arms = arms.iter().map(|arm| arm.map(&mut *f)).collect();
                Self::Match(on, arms, other.as_ref().map(|other| boxed(other, f)))
            }
            Self::Let(..)
            | Self::Arith(..)
            | Self::Lt(..)
            | Self::Le(..)
            | Self::Eq(..)
            | Self::Implies(..)
            | Self::Index(..)
            | Self::Concat(..)
            | Self::At(..)
            | Self::SequenceOf(..) => self.map_two(f),
            Self::Characteristic(_)
            | Self::In(..)
            | Self::Subset(..)
            | Self::All(..)
            | Self::Exists(..)
            | Self::AllOf(..)
            | Self::ExistsOf(..)
            | Self::Choose(..)
            | Self::Card(..)
            | Self::Majority(..) => self.map_sets(f),
        }
    }

    fn map_one(&self, f: &mut impl FnMut(&Term) -> Term) -> Term {
        if let Self::Neg(a) = self {
            Self::Neg(boxed(a, f))
        } else if let Self::Not(a) = self {
            Self::Not(boxed(a, f))
        } else if let Self::Field(name, a) = self {
            Self::Field(name.clone(), boxed(a, f))
        } else if let Self::OfMessage(a) = self {
            Self::OfMessage(boxed(a, f))
        } else if let Self::Lambda(x, a) = self {
            Self::Lambda(x.clone(), boxed(a, f))
        } else if let Self::Len(a) = self {
            Self::Len(boxed(a, f))
        } else if let Self::Component(i, width, a) = self {
            Self::Component(*i, *width, boxed(a, f))
        } else {
            self.clone()
        }
    }

    fn map_two(&self, f: &mut impl FnMut(&Term) -> Term) -> Term {
        if let Self::Let(x, a, b) = self {
            Self::Let(x.clone(), boxed(a, f), boxed(b, f))
        } else if let Self::Arith(op, a, b) = self {
            Self::Arith(*op, boxed(a, f), boxed(b, f))
        } else if let Self::Lt(a, b) = self {
            Self::Lt(boxed(a, f), boxed(b, f))
        } else if let Self::Le(a, b) = self {
            Self::Le(boxed(a, f), boxed(b, f))
        } else if let Self::Eq(ty, a, b) = self {
            Self::Eq(ty.map(f), boxed(a, f), boxed(b, f))
        } else if let Self::Implies(a, b) = self {
            Self::Implies(boxed(a, f), boxed(b, f))
        } else if let Self::Index(a, b) = self {
            Self::Index(boxed(a, f), boxed(b, f))
        } else if let Self::Concat(a, b) = self {
            Self::Concat(boxed(a, f), boxed(b, f))
        } else if let Self::At(ty, a, b) = self {
            Self::At(ty.map(f), boxed(a, f), boxed(b, f))
        } else if let Self::SequenceOf(x, a, b) = self {
            Self::SequenceOf(x.clone(), boxed(a, f), boxed(b, f))
        } else {
            self.clone()
        }
    }

    fn map_sets(&self, f: &mut impl FnMut(&Term) -> Term) -> Term {
        if let Self::Characteristic(a) = self {
            Self::Characteristic(set(a, f))
        } else if let Self::In(x, a) = self {
            Self::In(boxed(x, f), set(a, f))
        } else if let Self::Subset(a, b) = self {
            Self::Subset(set(a, f), set(b, f))
        } else if let Self::All(x, a, body) = self {
            Self::All(x.clone(), set(a, f), boxed(body, f))
        } else if let Self::Exists(x, a, body) = self {
            Self::Exists(x.clone(), set(a, f), boxed(body, f))
        } else if let Self::AllOf(name, xs, a, body) = self {
            Self::AllOf(name.clone(), xs.clone(), set(a, f), boxed(body, f))
        } else if let Self::ExistsOf(name, xs, a, body) = self {
            Self::ExistsOf(name.clone(), xs.clone(), set(a, f), boxed(body, f))
        } else if let Self::Choose(x, a, body) = self {
            Self::Choose(x.clone(), set(a, f), boxed(body, f))
        } else if let Self::Card(k, a) = self {
            Self::Card(boxed(k, f), set(a, f))
        } else if let Self::Majority(k, a) = self {
            Self::Majority(boxed(k, f), set(a, f))
        } else {
            self.clone()
        }
    }

    /// Calls `f` on each term directly in this one.
    pub(crate) fn each(&self, f: &mut impl FnMut(&Term)) {
        let _same = self.map(&mut |term| {
            f(term);
            Term::Bool(true)
        });
    }

    /// Whether `test` holds of this term or of one in it.
    pub(crate) fn any(&self, test: &impl Fn(&Term) -> bool) -> bool {
        if test(self) {
            return true;
        }
        let mut found = false;
        self.each(&mut |term| found = found || term.any(test));
        found
    }

    /// Whether this is a use of the definition `name`.
    pub(crate) fn is_use_of(&self, name: &str) -> bool {
        if let Self::Call(used, _) | Self::OfState(used, _) | Self::Name(used) = self {
            used == name
        } else {
            false
        }
    }
}

impl Ty {
    /// This type with `f` applied to each term in its sets.
    fn map(&self, f: &mut impl FnMut(&Term) -> Term) -> Ty {
        match self {
            Self::Fun(domain, to) => Self::Fun(set(domain, f), Box::new(to.map(f))),
            Self::Subset(base) => Self::Subset(set(base, f)),
            Self::SetOf(inner) => Self::SetOf(Box::new(inner.map(f))),
            Self::Seq(inner) => Self::Seq(Box::new(inner.map(f))),
            Self::Table(inner) => Self::Table(Box::new(inner.map(f))),
            Self::Tuple(items) => Self::Tuple(items.iter().map(|item| item.map(&mut *f)).collect()),
            Self::Int
            | Self::Bool
            | Self::Str
            | Self::Enum(_)
            | Self::Record(_)
            | Self::Union(_)
            | Self::Out
            | Self::Empty => self.clone(),
        }
    }
}

impl Arm<Term> {
    fn map(&self, f: &mut impl FnMut(&Term) -> Term) -> Self {
        Self {
            constructor: self.constructor.clone(),
            binders: self.binders.clone(),
            body: f(&self.body),
        }
    }
}

impl Set {
    /// This set with `f` applied to each term directly in it.
    pub(crate) fn map(&self, f: &mut impl FnMut(&Term) -> Term) -> Set {
        match self {
            Self::Nat
            | Self::Int
            | Self::Booleans
            | Self::Enum(_)
            | Self::Record(_)
            | Self::Cases(..) => self.clone(),
            Self::Members(name, k) => Self::Members(name.clone(), boxed(k, f)),
            Self::Range(a, b) => Self::Range(boxed(a, f), boxed(b, f)),
            Self::Values(values, ty) => Self::Values(all(values, f), ty.map(f)),
            Self::Union(a, b) => Self::Union(set(a, f), set(b, f)),
            Self::Intersection(a, b) => Self::Intersection(set(a, f), set(b, f)),
            Self::Minus(a, b) => Self::Minus(set(a, f), set(b, f)),
            Self::Functions(a, b) => Self::Functions(set(a, f), set(b, f)),
            Self::Filter(x, a, body) => Self::Filter(x.clone(), set(a, f), boxed(body, f)),
            Self::Image(bounds, body, ty) => {
                let bounds = bounds.iter().map(|(x, a)| (x.clone(), a.map(&mut *f)));
                Self::Image(bounds.collect(), boxed(body, f), ty.map(f))
            }
            Self::Data(term, base) => Self::Data(boxed(term, f), set(base, f)),
            Self::State(term, ty) => Self::State(boxed(term, f), ty.map(f)),
            Self::Subsets(a) => Self::Subsets(set(a, f)),
            Self::Tables(a) => Self::Tables(set(a, f)),
            Self::Product(sets) => Self::Product(sets.iter().map(|a| a.map(&mut *f)).collect()),
            Self::Sequences(a, k) => Self::Sequences(set(a, f), boxed(k, f)),
            Self::Elements(term, ty) => Self::Elements(boxed(term, f), ty.map(f)),
            Self::If(c, a, b) => Self::If(boxed(c, f), set(a, f), set(b, f)),
            Self::Match(on, arms, other) => {
                let on = boxed(on, f);
                let arms = arms.iter().map(|arm| Arm {
                    constructor: arm.constructor.clone(),
                    binders: arm.binders.clone(),
                    body: arm.body.map(&mut *f),
                });
                Self::Match(
                    on,
                    arms.collect(),
                    other.as_ref().map(|other| set(other, f)),
                )
            }
            Self::Defined(term, ty) => Self::Defined(boxed(term, f), ty.map(f)),
        }
    }

    /// Calls `f` on each term directly in this set.
    pub(crate) fn each(&self, f: &mut impl FnMut(&Term)) {
        let _same = self.map(&mut |term| {
            f(term);
            Term::Bool(true)
        });
    }

    /// Whether `test` holds of a term in this set.
    pub(crate) fn any(&self, test: &impl Fn(&Term) -> bool) -> bool {
        let mut found = false;
        self.each(&mut |term| found = found || term.any(test));
        found
    }
}
