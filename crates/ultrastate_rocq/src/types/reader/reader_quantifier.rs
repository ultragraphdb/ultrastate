// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_ast::Quantifier;
use tla_tools_resolve::{Bound, Expr, ExprKind, Local, Pattern};

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Set, Term, Ty};

/// Which quantifier is written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    All,
    Exists,
}

impl Kind {
    /// The conjunction or the disjunction of `items`.
    fn join(self, items: Vec<Term>) -> Term {
        if self == Self::All {
            Term::and(items)
        } else {
            Term::or(items)
        }
    }

    /// `body` for the elements that satisfy `condition`.
    fn restrict(self, condition: Term, body: Term) -> Term {
        if self == Self::All {
            Term::implies(condition, body)
        } else {
            Term::and(vec![condition, body])
        }
    }
}

impl Reader<'_> {
    /// `\A` or `\E` over sets.
    pub(crate) fn quantified(
        &mut self,
        quantifier: Quantifier,
        bounds: &[Bound],
        body: &Expr,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let kind = match quantifier {
            Quantifier::Forall => Kind::All,
            Quantifier::Exists => Kind::Exists,
            Quantifier::TemporalForall | Quantifier::TemporalExists => {
                return Err(self.refuse(frame, expr, "a temporal quantifier"));
            }
        };
        let mut slots = Vec::new();
        for bound in bounds {
            let set = self.set(&bound.set, frame)?;
            let Pattern::Names(names) = &bound.pattern else {
                return Err(self.refuse(frame, expr, "a quantifier over the parts of a tuple"));
            };
            slots.extend(names.iter().map(|slot| (*slot, set.clone())));
        }
        let term = self.nested(kind, &slots, body, frame)?;
        Ok(Value::Term(term, Ty::Bool))
    }

    fn nested(
        &mut self,
        kind: Kind,
        slots: &[(usize, Set)],
        body: &Expr,
        frame: &Frame,
    ) -> Read<Term> {
        let Some(((slot, set), rest)) = slots.split_first() else {
            return self.boolean(body, frame);
        };
        self.check_elements(set, body, frame)?;
        let written = self.written(*slot, body, frame);
        if let Some(constructors) = self.schema.constructors_in(set) {
            let mut items = Vec::new();
            for constructor in constructors {
                let around = self.names.snapshot();
                let start = self.lets.open();
                let (binders, value) = self.taken_apart(&constructor, &written);
                let term = self.nested(kind, rest, body, &frame.with(*slot, value))?;
                self.lets.close(start);
                self.names.resume(around);
                items.push(of_constructor(
                    kind,
                    constructor.name,
                    binders,
                    set.clone(),
                    term,
                ));
            }
            return Ok(kind.join(items));
        }
        if let Ty::Tuple(types) = set.element() {
            let binders: Vec<String> = (1..=types.len())
                .map(|n| self.names.local(&format!("{written}_{n}")))
                .collect();
            let tuple = Term::Tuple(binders.iter().map(|name| Term::name(name)).collect());
            let term = self.nested(
                kind,
                rest,
                body,
                &frame.with(*slot, Value::Term(tuple, set.element())),
            )?;
            return Ok(of_constructor(
                kind,
                String::new(),
                binders,
                set.clone(),
                term,
            ));
        }
        let name = self.names.bound(&written, set);
        let start = self.lets.open();
        let value = Value::of(Term::name(&name), set.element());
        let term = self.nested(kind, rest, body, &frame.with(*slot, value))?;
        let term = self.lets.bind(start, &name, term);
        Ok(over(kind, &name, set.clone(), term))
    }

    /// Whether `set` has no element.
    pub(crate) fn is_empty(&mut self, set: Set) -> Term {
        let name = self.names.local("x");
        over(Kind::All, &name, set, Term::Bool(false))
    }

    /// `CHOOSE x \in set : body`.
    pub(crate) fn choose(
        &mut self,
        pattern: &Pattern,
        set: Option<&Expr>,
        body: &Expr,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let (Pattern::Names(slots), Some(set)) = (pattern, set) else {
            return Err(self.refuse(frame, expr, "a CHOOSE without a set"));
        };
        let set = self.set(set, frame)?;
        let ([slot], Set::Members(..) | Set::Range(..)) = (slots.as_slice(), &set) else {
            return Err(self.refuse(frame, expr, "a CHOOSE from another set than a range"));
        };
        let written = self.written(*slot, body, frame);
        let name = self.names.bound(&written, &set);
        let start = self.lets.open();
        let inner = frame.with(*slot, Value::Term(Term::name(&name), Ty::Int));
        let body = self.boolean(body, &inner)?;
        let body = self.lets.bind(start, &name, body);
        Ok(Value::Term(
            Term::Choose(name, Box::new(set), Box::new(body)),
            Ty::Int,
        ))
    }

    /// The name that the text gives the variable in `slot`, whose uses are in `body`.
    pub(crate) fn written(&self, slot: usize, body: &Expr, frame: &Frame) -> String {
        let spans = self.module.spec().def(frame.def()).module;
        let found = use_of(slot, 0, body).and_then(|found| self.module.text_of(spans, found));
        let found = found.filter(|text| is_identifier(text));
        found.unwrap_or("x").to_owned()
    }
}

/// A use in `expr` of the variable in `slot` of the current frame.
fn use_of(slot: usize, hops: usize, expr: &Expr) -> Option<&Expr> {
    if expr.kind == ExprKind::Local(Local { hops, slot }) {
        return Some(expr);
    }
    ultrastate_tla::children(expr)
        .into_iter()
        .find_map(|child| use_of(slot, hops, child))
}

/// Whether `text` is a name. The use of a variable in a definition that an `INSTANCE` changed can
/// stand in another module than the definition.
fn is_identifier(text: &str) -> bool {
    text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && text.contains(|c: char| c.is_ascii_alphabetic())
}

fn of_constructor(
    kind: Kind,
    constructor: String,
    binders: Vec<String>,
    set: Set,
    body: Term,
) -> Term {
    let nothing = Term::Bool(kind == Kind::All);
    if body == nothing {
        return nothing;
    }
    let (set, body) = (Box::new(set), Box::new(body));
    if kind == Kind::All {
        Term::AllOf(constructor, binders, set, body)
    } else {
        Term::ExistsOf(constructor, binders, set, body)
    }
}

/// `body` for all or for some `x` in `set`, the parts of the set written as conditions.
fn over(kind: Kind, x: &str, set: Set, body: Term) -> Term {
    let variable = Term::name(x);
    if let Set::Union(a, b) = set {
        return kind.join(vec![
            over(kind, x, *a, body.clone()),
            over(kind, x, *b, body),
        ]);
    }
    if let Set::Filter(y, base, condition) = set {
        return over(
            kind,
            x,
            *base,
            kind.restrict(condition.replace(&y, &variable), body),
        );
    }
    if let Set::Intersection(a, b) = set {
        return over(kind, x, *a, kind.restrict(Term::is_in(variable, *b), body));
    }
    if let Set::Minus(a, b) = set {
        return over(
            kind,
            x,
            *a,
            kind.restrict(Term::not(Term::is_in(variable, *b)), body),
        );
    }
    if let Set::Data(function, base) = set {
        return over(
            kind,
            x,
            *base,
            kind.restrict(Term::index(*function, variable), body),
        );
    }
    if let Set::Values(values, _) = set {
        return kind.join(values.iter().map(|value| body.replace(x, value)).collect());
    }
    if let Set::Image(bounds, image, _) = set {
        let mut term = body.replace(x, &image);
        for (name, domain) in bounds.into_iter().rev() {
            term = over(kind, &name, domain, term);
        }
        return term;
    }
    if kind == Kind::All {
        Term::All(x.to_owned(), Box::new(set), Box::new(body))
    } else {
        Term::Exists(x.to_owned(), Box::new(set), Box::new(body))
    }
}
