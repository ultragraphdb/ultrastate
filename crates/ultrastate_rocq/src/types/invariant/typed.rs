// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::{Set, Term, Ty};
use crate::types::names::Names;

/// `term` with what it says of a function or a set of the state, `v \in S` or `v \subseteq S`,
/// said of the elements, a tuple by its components. The variables are new ones of `names`.
pub(super) fn term(term: &Term, names: &mut Names) -> Term {
    let read = if let Term::All(x, set, body) = term {
        Some(Term::All(
            x.clone(),
            set.clone(),
            Box::new(self::term(body, names)),
        ))
    } else if let Term::In(held, set) = term
        && of_state(held)
    {
        typed(held, set, names)
    } else if let Term::Subset(a, b) = term {
        Some(elements(a, b, names))
    } else {
        None
    };
    read.unwrap_or_else(|| term.clone())
}

/// Whether `term` is a state variable or what one gives at indices.
fn of_state(term: &Term) -> bool {
    if let Term::Index(function, _) = term {
        of_state(function)
    } else {
        matches!(term, Term::Var(_))
    }
}

/// `held \in set` for a function or a set of the state.
fn typed(held: &Term, set: &Set, names: &mut Names) -> Option<Term> {
    if let Set::Functions(domain, to) = set {
        let x = names.local("q");
        let at = Term::index(held.clone(), Term::name(&x));
        let inner = term(&Term::is_in(at, (**to).clone()), names);
        return Some(Term::All(x, domain.clone(), Box::new(inner)));
    }
    if let Set::Subsets(base) = set {
        let own = Set::State(Box::new(held.clone()), base.element());
        return Some(elements(&own, base, names));
    }
    None
}

/// Each element of `a` is one of `b`.
fn elements(a: &Set, b: &Set, names: &mut Names) -> Term {
    if let Ty::Tuple(types) = a.element() {
        let letters = ('a'..='z').take(types.len());
        let binders: Vec<String> = letters
            .map(|letter| names.local(&letter.to_string()))
            .collect();
        let tuple = Term::Tuple(binders.iter().map(|name| Term::name(name)).collect());
        let inner = Term::is_in(tuple, b.clone());
        return Term::AllOf(String::new(), binders, Box::new(a.clone()), Box::new(inner));
    }
    let x = names.local("x");
    let inner = Term::is_in(Term::name(&x), b.clone());
    Term::All(x, Box::new(a.clone()), Box::new(inner))
}
