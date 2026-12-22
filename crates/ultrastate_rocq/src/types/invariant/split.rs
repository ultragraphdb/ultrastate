// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Conjunct;
use crate::RocqError;
use crate::types::ir::{Set, Term};
use crate::types::schema::{Body, Schema};

/// What stands around a part of a conjunct.
#[derive(Clone)]
enum Around {
    All(String, Set),
    AllOf(String, Vec<String>, Set),
    Given(Term),
}

/// The definition whose conjuncts give the variables their types.
const TYPING: &str = "TypeOK";

/// The conjuncts of the definition `whole` of `schema`: it is split at `/\`, through the
/// definitions it names, through `\A` and on the right of `=>`.
pub(super) fn conjuncts(schema: &Schema, whole: &str) -> Result<Vec<Conjunct>, RocqError> {
    let mut splitter = Splitter {
        schema,
        found: Vec::new(),
        around: Vec::new(),
    };
    splitter.definition(whole);
    let mut kept: Vec<Conjunct> = Vec::new();
    for conjunct in splitter.found {
        if !kept.iter().any(|known| known.term == conjunct.term) {
            kept.push(conjunct);
        }
    }
    if kept.iter().any(|conjunct| conjunct.is_typing) {
        Ok(kept)
    } else {
        let what = format!("the invariant {whole}, of which {TYPING} is no conjunct");
        Err(RocqError::new(&what, None))
    }
}

struct Splitter<'s> {
    schema: &'s Schema,
    found: Vec<Conjunct>,
    around: Vec<Around>,
}

impl Splitter<'_> {
    /// Splits the definition `name`, whose parts are numbered from 1; a single part is `_all`.
    fn definition(&mut self, name: &str) {
        let Some(body) = self.body(name) else {
            return;
        };
        let (first, mut place) = (self.found.len(), 0);
        self.part(name, &mut place, &body);
        if place == 1
            && let Some(only) = self.found.get_mut(first)
            && only.name == format!("{name}_1")
        {
            only.name = format!("{name}_all");
        }
    }

    /// The body of the definition `name`, if it is a truth value without parameters.
    fn body(&self, name: &str) -> Option<Term> {
        let mut all = self.schema.definitions.iter();
        let found = all.find(|definition| definition.name == name)?;
        match &found.body {
            Body::Term(term) if found.parameters.is_empty() => Some(term.clone()),
            Body::Term(_) | Body::Set(..) => None,
        }
    }

    /// Splits `term`, which stands in the definition `owner` after `place` parts.
    fn part(&mut self, owner: &str, place: &mut usize, term: &Term) {
        if let Term::And(items) = term {
            for item in items {
                self.part(owner, place, item);
            }
        } else if let Term::All(x, set, body) = term {
            self.within(Around::All(x.clone(), (**set).clone()), owner, place, body);
        } else if let Term::AllOf(constructor, xs, set, body) = term {
            let around = Around::AllOf(constructor.clone(), xs.clone(), (**set).clone());
            self.within(around, owner, place, body);
        } else if let Term::Implies(given, body) = term {
            self.within(Around::Given((**given).clone()), owner, place, body);
        } else if let Term::OfState(name, args) = term
            && args.is_empty()
            && self.body(name).is_some()
        {
            *place += 1;
            self.definition(name);
        } else {
            *place += 1;
            self.leaf(owner, *place, term);
        }
    }

    fn within(&mut self, around: Around, owner: &str, place: &mut usize, body: &Term) {
        self.around.push(around);
        self.part(owner, place, body);
        let _done = self.around.pop();
    }

    fn leaf(&mut self, owner: &str, place: usize, term: &Term) {
        let is_typing = owner == TYPING;
        let name = match variable(term) {
            Some(variable) if is_typing => format!("{owner}_{variable}"),
            _ => format!("{owner}_{place}"),
        };
        let mut whole = term.clone();
        for around in self.around.iter().rev() {
            whole = match around.clone() {
                Around::All(x, set) => Term::All(x, Box::new(set), Box::new(whole)),
                Around::AllOf(constructor, xs, set) => {
                    Term::AllOf(constructor, xs, Box::new(set), Box::new(whole))
                }
                Around::Given(given) => Term::implies(given, whole),
            };
        }
        self.found.push(Conjunct {
            name,
            term: whole,
            is_typing,
        });
    }
}

/// The state variable `v` of `v \in S` or `v \subseteq S`.
fn variable(term: &Term) -> Option<&str> {
    let held = if let Term::In(held, _) = term {
        held
    } else if let Term::Subset(set, _) = term
        && let Set::State(held, _) = &**set
    {
        held
    } else {
        return None;
    };
    if let Term::Var(name) = &**held {
        Some(name)
    } else {
        None
    }
}
