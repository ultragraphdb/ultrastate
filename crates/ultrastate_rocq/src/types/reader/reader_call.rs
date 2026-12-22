// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Bound, Builtin, DefBody, DefId, Expr, ExprKind, Local, Pattern, Scope};

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Set, Term, Ty};

impl Reader<'_> {
    /// The definition `def` applied to `args`.
    pub(crate) fn call(
        &mut self,
        def: DefId,
        scope: &Scope,
        args: &[Expr],
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let def = self.resolve(def);
        if let Some(value) = self.known.get(&def) {
            return Ok(value.clone());
        }
        if self.module.is_standard(def) {
            return self.operator(def, args, expr, frame);
        }
        if let [items, longest] = args
            && self.module.definition_name(def) == "BSeq"
        {
            if !self.is_bounded_sequences(def) {
                return Err(self.refuse(frame, expr, "a BSeq other than BoundedSeq's"));
            }
            let items = self.set(items, frame)?;
            let longest = self.integer(longest, frame)?;
            return Ok(Value::Set(Set::Sequences(
                Box::new(items),
                Box::new(longest),
            )));
        }
        if let [sequence] = args
            && self.is_range(def)
        {
            let (term, element) = self.sequence(sequence, frame)?;
            return Ok(Value::Set(Set::Elements(Box::new(term), element)));
        }
        let info = self.module.spec().def(def);
        if info.params.iter().any(|arity| *arity > 0) {
            return Err(self.refuse(frame, expr, "an operator that takes an operator"));
        }
        if self.path.contains(&def) {
            return Err(self.refuse(frame, expr, "a recursive definition"));
        }
        if info.depth > 0 || *scope != Scope::Global {
            self.local(def, scope, args, frame, want)
        } else if info.params.is_empty() {
            self.without_parameters(def)
        } else {
            self.with_parameters(def, args, frame, want)
        }
    }

    /// What the body of `def`, a definition of a module or a `LET`, denotes in its own `frame`.
    pub(crate) fn body_value(
        &mut self,
        def: DefId,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let body = self.body(def)?;
        self.path.push(def);
        let value = self.value(body, frame, want);
        let _done = self.path.pop();
        value
    }

    /// A definition of a `LET`, or of an instance with parameters.
    fn local(
        &mut self,
        def: DefId,
        scope: &Scope,
        args: &[Expr],
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let values: Read<Vec<Value>> = args
            .iter()
            .map(|arg| self.value(arg, frame, None))
            .collect();
        let parent = self.captured(def, scope, frame)?;
        let size = self.module.spec().def(def).frame_size;
        let inner = Frame::new(def, size, values?, parent);
        let body = self.body(def)?;
        let value = self.body_value(def, &inner, want)?;
        if args.is_empty() {
            self.shared(def, value, body, &inner)
        } else {
            Ok(value)
        }
    }

    /// The frame that `scope` captures for `def`.
    fn captured(&mut self, def: DefId, scope: &Scope, frame: &Frame) -> Read<Option<Frame>> {
        match scope {
            Scope::Global => Ok(None),
            Scope::Up(hops) => Ok(frame.up(*hops)),
            Scope::Instance { parent, args } => {
                let values: Read<Vec<Value>> = args
                    .iter()
                    .map(|arg| self.value(arg, frame, None))
                    .collect();
                let around = self.captured(def, parent, frame)?;
                Ok(Some(Frame::new(def, args.len(), values?, around)))
            }
        }
    }

    /// The value of a `LET` definition without parameters as one that its uses share, unless it
    /// is as short as a name or speaks of a set that the state holds.
    fn shared(&mut self, def: DefId, value: Value, body: &Expr, frame: &Frame) -> Read<Value> {
        if value.any(&|term| self.is_state_set(term)) {
            return Ok(value);
        }
        let (term, ty) = match value {
            Value::Term(term, ty) if is_short(&term) => return Ok(Value::Term(term, ty)),
            Value::Term(term, ty) => (term, ty),
            Value::Set(set)
                if self.base(&set).is_none()
                    || matches!(set, Set::Members(..) | Set::Range(..)) =>
            {
                return Ok(Value::Set(set));
            }
            Value::Set(set) => self.held(set, None, body, frame)?,
        };
        let name = self.module.definition_name(def).to_owned();
        let names = &mut self.names;
        let shared = self.lets.share(&name, term, |name| names.local(name));
        Ok(Value::of(shared, ty))
    }

    /// Whether `term` is a state variable that holds a set, or a definition over the state.
    fn is_state_set(&self, term: &Term) -> bool {
        if let Term::Var(name) = term {
            let found = self.variables.iter().find(|(variable, _)| variable == name);
            return found.is_some_and(|(_, ty)| holds_set(ty));
        }
        matches!(term, Term::OfState(..))
    }

    /// Whether `def` is `BSeq(S, n) == UNION {[1..k -> S] : k \in 0..n}`, but for its spaces.
    fn is_bounded_sequences(&self, def: DefId) -> bool {
        let module = self.module.spec().def(def).module;
        let body = self.body(def).ok();
        let text = body.and_then(|body| self.module.text_of(module, body));
        let signs = text.unwrap_or_default().split_whitespace();
        signs.collect::<String>() == "UNION{[1..k->S]:k\\in0..n}"
    }

    /// Whether `def` is `Range(sq) == {sq[i] : i \in DOMAIN sq}`.
    fn is_range(&self, def: DefId) -> bool {
        let info = self.module.spec().def(def);
        let DefBody::Expr(Expr {
            kind: ExprKind::SetMap { body, bounds },
            ..
        }) = &info.body
        else {
            return false;
        };
        let [
            Bound {
                pattern: Pattern::Names(slots),
                set,
            },
        ] = bounds.as_slice()
        else {
            return false;
        };
        let parameter = |expr: &Expr| expr.kind == ExprKind::Local(Local { hops: 0, slot: 0 });
        let index = |expr: &Expr| matches!((&expr.kind, slots.as_slice()), (ExprKind::Local(local), [slot]) if local.slot == *slot);
        let over_domain = matches!(&set.kind,
            ExprKind::Builtin { op: Builtin::Domain, args } if args.iter().all(parameter));
        let element = matches!(&body.kind,
            ExprKind::FuncApp { func, args } if parameter(func) && args.iter().all(index));
        info.params == [0] && over_domain && element
    }
}

fn holds_set(ty: &Ty) -> bool {
    if let Ty::Fun(_, to) = ty {
        return holds_set(to);
    }
    matches!(ty, Ty::SetOf(_))
}

/// Whether `term` is a name, a number, or a field of one.
pub(crate) fn is_short(term: &Term) -> bool {
    if let Term::Field(_, inner) = term {
        return is_short(inner);
    }
    if let Term::Index(function, at) = term {
        return is_short(function) && is_short(at);
    }
    matches!(
        term,
        Term::Name(_)
            | Term::Int(_)
            | Term::Bool(_)
            | Term::Str(_)
            | Term::LetRef(_)
            | Term::Var(_)
    )
}
