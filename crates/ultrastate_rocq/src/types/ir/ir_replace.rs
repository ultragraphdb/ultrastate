// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use super::{Arm, Set, Term};

/// The variables that a part of a term binds, and that part.
type Scopes<'t, T> = Vec<(Vec<&'t mut String>, &'t mut T)>;

impl Term {
    /// This term with `value` for the free uses of the variable `name`. A variable bound in it
    /// that `value` uses gets another name.
    pub(crate) fn replace(&self, name: &str, value: &Term) -> Term {
        if matches!(self, Self::Name(found) if found == name) {
            return value.clone();
        }
        let is_used = |term: &Term| matches!(term, Self::Name(found) if found == name);
        if !self.any(&is_used) {
            return self.clone();
        }
        let mut known = self.names();
        known.extend(value.names());
        let mut apart = self.clone();
        for (binders, body) in apart.scopes() {
            rename(binders, name, value, &mut known, |x, new| {
                *body = body.replace(x, new);
            });
        }
        for set in apart.sets_mut() {
            set.separate(name, value, &mut known);
        }
        apart.map(&mut |term| term.replace(name, value))
    }

    /// Every name in this term: of variables, bound ones too, and of what it applies.
    pub(crate) fn names(&self) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        self.collect(&mut found);
        found
    }

    fn collect(&self, found: &mut BTreeSet<String>) {
        if let Self::Name(name)
        | Self::Var(name)
        | Self::Call(name, _)
        | Self::OfState(name, _)
        | Self::Make(name, _)
        | Self::Tagged(name, _)
        | Self::Field(name, _) = self
        {
            let _is_new = found.insert(name.clone());
        }
        let mut copy = self.clone();
        for (binders, _) in copy.scopes() {
            found.extend(binders.into_iter().map(|x| x.clone()));
        }
        for set in copy.sets_mut() {
            set.collect_bound(found);
        }
        self.each(&mut |term| term.collect(found));
    }

    /// The parts of this term in which it binds variables.
    fn scopes(&mut self) -> Scopes<'_, Term> {
        if let Self::Let(x, _, body)
        | Self::Lambda(x, body)
        | Self::All(x, _, body)
        | Self::Exists(x, _, body)
        | Self::Choose(x, _, body)
        | Self::SequenceOf(x, _, body) = self
        {
            return vec![(vec![x], body)];
        }
        if let Self::AllOf(_, xs, _, body) | Self::ExistsOf(_, xs, _, body) = self {
            return vec![(xs.iter_mut().collect(), body)];
        }
        if let Self::Match(_, arms, _) = self {
            return arms.iter_mut().map(Arm::scope).collect();
        }
        Vec::new()
    }

    /// The sets directly in this term.
    fn sets_mut(&mut self) -> Vec<&mut Set> {
        if let Self::Characteristic(a)
        | Self::In(_, a)
        | Self::All(_, a, _)
        | Self::Exists(_, a, _)
        | Self::AllOf(_, _, a, _)
        | Self::ExistsOf(_, _, a, _)
        | Self::Choose(_, a, _)
        | Self::Card(_, a)
        | Self::Majority(_, a) = self
        {
            return vec![a];
        }
        if let Self::Subset(a, b) = self {
            return vec![a, b];
        }
        Vec::new()
    }
}

impl<T> Arm<T> {
    fn scope(&mut self) -> (Vec<&mut String>, &mut T) {
        (self.binders.iter_mut().collect(), &mut self.body)
    }
}

impl Set {
    /// This set with `value` for the free uses of the variable `name`, as [`Term::replace`].
    pub(crate) fn replace(&self, name: &str, value: &Term) -> Set {
        let mut known = self.names();
        known.extend(value.names());
        let mut apart = self.clone();
        apart.separate(name, value, &mut known);
        apart.map(&mut |term| term.replace(name, value))
    }

    /// Every name in this set, as [`Term::names`].
    pub(crate) fn names(&self) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        self.clone().collect_bound(&mut found);
        self.each(&mut |term| term.collect(&mut found));
        found
    }

    /// Gives the variables this set binds that are `name` or that `value` uses other names, none
    /// of them in `known`.
    fn separate(&mut self, name: &str, value: &Term, known: &mut BTreeSet<String>) {
        for (binders, body) in self.scopes() {
            rename(binders, name, value, known, |x, new| {
                *body = body.replace(x, new);
            });
        }
        if let Self::Match(_, arms, _) = self {
            for (binders, body) in arms.iter_mut().map(Arm::scope) {
                rename(binders, name, value, known, |x, new| {
                    *body = body.replace(x, new);
                });
            }
        }
        for set in self.sets_mut() {
            set.separate(name, value, known);
        }
    }

    /// Adds to `found` the variables this set binds and the names of sets in it.
    fn collect_bound(&mut self, found: &mut BTreeSet<String>) {
        if let Self::Members(Some(name), _) = self {
            let _is_new = found.insert(name.clone());
        }
        for (binders, _) in self.scopes() {
            found.extend(binders.into_iter().map(|x| x.clone()));
        }
        if let Self::Match(_, arms, _) = self {
            found.extend(arms.iter().flat_map(|arm| arm.binders.clone()));
        }
        for set in self.sets_mut() {
            set.collect_bound(found);
        }
    }

    fn scopes(&mut self) -> Scopes<'_, Term> {
        if let Self::Filter(x, _, body) = self {
            return vec![(vec![x], body)];
        }
        if let Self::Image(bounds, body, _) = self {
            return vec![(bounds.iter_mut().map(|(x, _)| x).collect(), body)];
        }
        Vec::new()
    }

    /// The sets directly in this one.
    fn sets_mut(&mut self) -> Vec<&mut Set> {
        match self {
            Self::Union(a, b)
            | Self::Intersection(a, b)
            | Self::Minus(a, b)
            | Self::Functions(a, b)
            | Self::If(_, a, b) => vec![a, b],
            Self::Filter(_, a, _)
            | Self::Data(_, a)
            | Self::Subsets(a)
            | Self::Sequences(a, _)
            | Self::Tables(a) => vec![a],
            Self::Image(bounds, _, _) => bounds.iter_mut().map(|(_, a)| a).collect(),
            Self::Product(sets) => sets.iter_mut().collect(),
            Self::Match(_, arms, other) => {
                let arms = arms.iter_mut().map(|arm| &mut arm.body);
                arms.chain(other.iter_mut().map(|other| &mut **other))
                    .collect()
            }
            Self::Members(..)
            | Self::Range(..)
            | Self::Nat
            | Self::Int
            | Self::Booleans
            | Self::Enum(_)
            | Self::Values(..)
            | Self::State(..)
            | Self::Record(_)
            | Self::Cases(..)
            | Self::Elements(..)
            | Self::Defined(..) => Vec::new(),
        }
    }
}

/// Gives each of `binders` that is `name` or that `value` uses a name that is not in `known`,
/// and has `replace` put it in the place of the old one.
fn rename(
    binders: Vec<&mut String>,
    name: &str,
    value: &Term,
    known: &mut BTreeSet<String>,
    mut replace: impl FnMut(&str, &Term),
) {
    let used = value.names();
    for binder in binders {
        if binder != name && !used.contains(binder) {
            continue;
        }
        let new = fresh(binder, known);
        let _is_new = known.insert(new.clone());
        replace(binder, &Term::name(&new));
        *binder = new;
    }
}

/// `wanted`, or that with a number where `known` has it.
pub(crate) fn fresh(wanted: &str, known: &BTreeSet<String>) -> String {
    let numbered = (0..).map(|n: usize| format!("{wanted}{n}"));
    let mut candidates = std::iter::once(wanted.to_owned()).chain(numbered);
    candidates
        .find(|name| !known.contains(name))
        .unwrap_or_default()
}
