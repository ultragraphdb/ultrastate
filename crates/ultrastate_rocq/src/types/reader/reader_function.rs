// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Bound, Expr, Pattern};

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Set, Term, Ty};

impl Reader<'_> {
    /// `[x \in S |-> body]`: a sequence where the place holds one, or where `S` begins at 1, else
    /// a function.
    pub(crate) fn function(
        &mut self,
        bounds: &[Bound],
        body: &Expr,
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let (name, set, inner) = self.bound(bounds, body, expr, frame)?;
        let end = if let Set::Range(low, high) = &set
            && **low == Term::Int(1)
        {
            Some((**high).clone())
        } else {
            None
        };
        if let Some(end) = end
            && !matches!(want, Some(Ty::Fun(..)))
        {
            let element = if let Some(Ty::Seq(element)) = want {
                Some((**element).clone())
            } else {
                None
            };
            let (term, ty) = self.term(body, &inner, element.as_ref())?;
            let term = Term::SequenceOf(name, Box::new(end), Box::new(term));
            return Ok(Value::Term(term, Ty::Seq(Box::new(ty))));
        }
        let to = if let Some(Ty::Fun(_, to)) = want {
            Some((**to).clone())
        } else {
            None
        };
        let (term, ty) = self.term(body, &inner, to.as_ref())?;
        let ty = Ty::Fun(Box::new(set), Box::new(ty));
        Ok(Value::Term(Term::Lambda(name, Box::new(term)), ty))
    }

    /// The one variable of `bounds` with its set, and `frame` with it, for `body`.
    fn bound(
        &mut self,
        bounds: &[Bound],
        body: &Expr,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<(String, Set, Frame)> {
        let [
            Bound {
                pattern: Pattern::Names(slots),
                set,
            },
        ] = bounds
        else {
            return Err(self.refuse(frame, expr, "a function of more than one argument"));
        };
        let [slot] = slots.as_slice() else {
            return Err(self.refuse(frame, expr, "a function of more than one argument"));
        };
        let set = self.set(set, frame)?;
        let written = self.written(*slot, body, frame);
        let name = self.names.local(&written);
        let value = Value::of(Term::name(&name), set.element());
        Ok((name, set, frame.with(*slot, value)))
    }

    /// `func[arg]`.
    pub(crate) fn applied(
        &mut self,
        func: &Expr,
        args: &[Expr],
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let [arg] = args else {
            return Err(self.refuse(frame, expr, "a function of more than one argument"));
        };
        let (function, ty) = self.term(func, frame, None)?;
        if let Ty::Fun(_, to) = ty {
            let at = self.integer(arg, frame)?;
            return Ok(Value::of(Term::index(function, at), *to));
        }
        if let Ty::Seq(element) = ty {
            let at = self.integer(arg, frame)?;
            let term = Term::At((*element).clone(), Box::new(function), Box::new(at));
            return Ok(Value::of(term, *element));
        }
        if let Ty::Tuple(types) = ty {
            let at = self.integer(arg, frame)?;
            let index = at.integer().and_then(|at| usize::try_from(at - 1).ok());
            let found = index.and_then(|index| Some((index, types.get(index)?.clone())));
            let (place, element) = found.ok_or_else(|| {
                self.refuse(frame, arg, "a tuple at another index than a number in it")
            })?;
            return Ok(Value::of(
                Term::component(place, types.len(), function),
                element,
            ));
        }
        Err(self.refuse(
            frame,
            expr,
            "an index of what is no function, sequence or tuple",
        ))
    }

    /// `<<a, b, ...>>`: a sequence where the place holds one, or with at most one element, else a
    /// tuple.
    pub(crate) fn tuple(
        &mut self,
        items: &[Expr],
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        if items.is_empty() {
            return Ok(Value::Term(Term::Sequence(Vec::new()), Ty::Empty));
        }
        if let Some(Ty::Tuple(types)) = want {
            if types.len() != items.len() {
                return Err(self.refuse(frame, expr, "a tuple of another length than its place"));
            }
            let mut terms = Vec::new();
            for (item, ty) in items.iter().zip(types) {
                terms.push(self.typed(item, frame, ty)?);
            }
            return Ok(Value::Term(Term::Tuple(terms), Ty::Tuple(types.clone())));
        }
        let element = if let Some(Ty::Seq(element)) = want {
            Some((**element).clone())
        } else {
            None
        };
        let mut terms = Vec::new();
        let mut types = Vec::new();
        for item in items {
            let (term, ty) = self.term(item, frame, element.as_ref())?;
            terms.push(term);
            types.push(ty);
        }
        if element.is_none() && items.len() > 1 {
            return Ok(Value::Term(Term::Tuple(terms), Ty::Tuple(types)));
        }
        let mut ty = types.remove(0);
        for other in &types {
            ty = self.common(&ty, other, expr, frame)?;
        }
        Ok(Value::Term(Term::Sequence(terms), Ty::Seq(Box::new(ty))))
    }

    /// `{a, b, ...}`.
    pub(crate) fn enumerated(
        &mut self,
        items: &[Expr],
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let mut ty = match want {
            Some(Ty::Subset(_)) => Ty::Int,
            Some(Ty::SetOf(element)) => (**element).clone(),
            _ => Ty::Empty,
        };
        let mut terms = Vec::new();
        for item in items {
            let wanted = if ty == Ty::Empty {
                None
            } else {
                Some(ty.clone())
            };
            let (term, found) = self.term(item, frame, wanted.as_ref())?;
            if ty != Ty::Empty && !ty.same(&found) {
                return Err(self.refuse(frame, expr, "a set of values of two types"));
            }
            if ty == Ty::Empty {
                ty = found;
            }
            terms.push(term);
        }
        Ok(Value::Set(Set::Values(terms, ty)))
    }

    /// `{x \in S : body}`.
    pub(crate) fn filtered(
        &mut self,
        bound: &Bound,
        body: &Expr,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let (name, set, inner) = self.bound(std::slice::from_ref(bound), body, expr, frame)?;
        let body = self.boolean(body, &inner)?;
        Ok(Value::Set(Set::Filter(name, Box::new(set), Box::new(body))))
    }

    /// `{body : x \in S, ...}`.
    pub(crate) fn image(
        &mut self,
        body: &Expr,
        bounds: &[Bound],
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let mut inner = frame.clone();
        let mut read = Vec::new();
        for bound in bounds {
            let Pattern::Names(slots) = &bound.pattern else {
                return Err(self.refuse(frame, expr, "a set over the parts of a tuple"));
            };
            let set = self.set(&bound.set, frame)?;
            for slot in slots {
                let written = self.written(*slot, body, frame);
                let name = self.names.local(&written);
                inner = inner.with(*slot, Value::of(Term::name(&name), set.element()));
                read.push((name, set.clone()));
            }
        }
        let (term, ty) = self.term(body, &inner, None)?;
        Ok(Value::Set(Set::Image(read, Box::new(term), ty)))
    }
}
