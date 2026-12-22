// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Arm, Set, Term};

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
            | Self::Card(_)
            | Self::Majority(_) => self.map_sets(f),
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
            Self::Eq(ty.clone(), boxed(a, f), boxed(b, f))
        } else if let Self::Implies(a, b) = self {
            Self::Implies(boxed(a, f), boxed(b, f))
        } else if let Self::Index(a, b) = self {
            Self::Index(boxed(a, f), boxed(b, f))
        } else if let Self::Concat(a, b) = self {
            Self::Concat(boxed(a, f), boxed(b, f))
        } else if let Self::At(ty, a, b) = self {
            Self::At(ty.clone(), boxed(a, f), boxed(b, f))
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
        } else if let Self::Card(a) = self {
            Self::Card(set(a, f))
        } else if let Self::Majority(a) = self {
            Self::Majority(set(a, f))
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

    /// Whether `name` is used or bound as a variable in this term.
    pub(crate) fn names(&self, name: &str) -> bool {
        self.any(&|inner| inner.binds(name) || matches!(inner, Self::Name(x) if x == name))
    }

    /// Whether this is a use of the definition `name`.
    pub(crate) fn is_use_of(&self, name: &str) -> bool {
        if let Self::Call(used, _) | Self::OfState(used, _) | Self::Name(used) = self {
            used == name
        } else {
            false
        }
    }

    /// Whether this quantifier, function, `match` or `let` binds `name`.
    fn binds(&self, name: &str) -> bool {
        if let Self::Lambda(x, _)
        | Self::Let(x, _, _)
        | Self::All(x, _, _)
        | Self::Exists(x, _, _)
        | Self::Choose(x, _, _)
        | Self::SequenceOf(x, _, _) = self
        {
            return x == name;
        }
        if let Self::AllOf(_, xs, _, _) | Self::ExistsOf(_, xs, _, _) = self {
            return xs.iter().any(|x| x == name);
        }
        let Self::Match(_, arms, _) = self else {
            return false;
        };
        arms.iter().any(|arm| arm.binders.iter().any(|x| x == name))
    }

    /// This term with `value` for the variable `name`, which no binder in it binds again.
    pub(crate) fn replace(&self, name: &str, value: &Term) -> Term {
        if matches!(self, Self::Name(found) if found == name) {
            return value.clone();
        }
        self.map(&mut |term| term.replace(name, value))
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
            Self::Values(values, ty) => Self::Values(all(values, f), ty.clone()),
            Self::Union(a, b) => Self::Union(set(a, f), set(b, f)),
            Self::Intersection(a, b) => Self::Intersection(set(a, f), set(b, f)),
            Self::Minus(a, b) => Self::Minus(set(a, f), set(b, f)),
            Self::Functions(a, b) => Self::Functions(set(a, f), set(b, f)),
            Self::Filter(x, a, body) => Self::Filter(x.clone(), set(a, f), boxed(body, f)),
            Self::Image(bounds, body, ty) => {
                let bounds = bounds.iter().map(|(x, a)| (x.clone(), a.map(&mut *f)));
                Self::Image(bounds.collect(), boxed(body, f), ty.clone())
            }
            Self::Data(term, base) => Self::Data(boxed(term, f), set(base, f)),
            Self::State(term, ty) => Self::State(boxed(term, f), ty.clone()),
            Self::Subsets(a) => Self::Subsets(set(a, f)),
            Self::Product(sets) => Self::Product(sets.iter().map(|a| a.map(&mut *f)).collect()),
            Self::Sequences(a, k) => Self::Sequences(set(a, f), boxed(k, f)),
            Self::Elements(term, ty) => Self::Elements(boxed(term, f), ty.clone()),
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
            Self::Defined(term, ty) => Self::Defined(boxed(term, f), ty.clone()),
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
