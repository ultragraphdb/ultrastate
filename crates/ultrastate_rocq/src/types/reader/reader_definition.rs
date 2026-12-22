// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, Expr};

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Set, Term, Ty};
use crate::types::schema::{Body, Definition};

impl Reader<'_> {
    /// The Rocq name of `def` for parameters of the types `types`.
    pub(crate) fn require(&mut self, def: DefId, types: &[Ty]) -> Read<String> {
        let values = types
            .iter()
            .map(|ty| Value::Term(Term::name("_"), ty.clone()))
            .collect();
        let _read = self.folded(def, values)?;
        let found = self
            .read
            .get(&def)
            .and_then(|place| self.schema.definitions.get(*place));
        let name = found.map(|definition| definition.name.clone());
        name.ok_or_else(|| self.refuse_def(def, "a set where a value belongs"))
    }

    /// The set that `def` is.
    pub(crate) fn domain(&mut self, def: DefId) -> Read<Set> {
        let body = self.body(def)?;
        let frame = Frame::new(
            def,
            self.module.spec().def(def).frame_size,
            Vec::new(),
            None,
        );
        match self.without_parameters(def, body, &frame)? {
            Value::Set(set) => Ok(set),
            Value::Term(..) => Err(self.refuse_def(def, "a value where a set belongs")),
        }
    }

    /// The truth value of `def`, which takes no parameters, with its `LET`s in place.
    pub(crate) fn closed(&mut self, def: DefId) -> Read<Term> {
        let _outer = self.names.begin();
        let read = self.whole(|reader| {
            let size = reader.module.spec().def(def).frame_size;
            let body = reader.body(def)?;
            let term = reader.boolean(body, &Frame::new(def, size, Vec::new(), None))?;
            Ok(Value::Term(term, Ty::Bool))
        })?;
        match read {
            Value::Term(term, _) => Ok(term),
            Value::Set(_) => Err(self.refuse_def(def, "a set where a truth value belongs")),
        }
    }

    /// What `read` reads, with the `LET`s it uses in place.
    pub(crate) fn whole(&mut self, read: impl FnOnce(&mut Self) -> Read<Value>) -> Read<Value> {
        let around = std::mem::take(&mut self.lets);
        let value = read(self);
        let lets = std::mem::replace(&mut self.lets, around);
        Ok(match value? {
            Value::Term(term, ty) => Value::Term(lets.place(term), ty),
            Value::Set(set) => Value::Set(set.map(&mut |term| lets.inline(term))),
        })
    }

    /// A definition of a module without parameters: a set that is a type or a domain, or a value.
    pub(crate) fn without_parameters(
        &mut self,
        def: DefId,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        if let Some(set) = self.sets.get(&def) {
            return Ok(Value::Set(set.clone()));
        }
        if !self.read.contains_key(&def) {
            let body = self.body(def)?;
            if let Some(set) = self.declared(def, body)? {
                let _none = self.sets.insert(def, set.clone());
                return Ok(Value::Set(set));
            }
        }
        if let Some(value) = self.folded(def, Vec::new())? {
            return Ok(value);
        }
        let value = self.unfolded(def, Vec::new(), None)?;
        let Value::Set(Set::Members(None, k)) = value else {
            return Ok(value);
        };
        let is_constant = |(name, _): &(String, Ty)| *k == Term::name(name);
        if !self.schema.constants.iter().any(is_constant) {
            return Ok(Value::Set(Set::Members(None, k)));
        }
        let name = self.module.definition_name(def).to_owned();
        let name = self.names.global(&name, &format!("{name}_set"));
        self.schema.members.push((name.clone(), (*k).clone()));
        let set = Set::Members(Some(name), k);
        let _none = self.sets.insert(def, set.clone());
        Ok(Value::Set(set))
    }

    /// A definition of a module applied to `args`: a use of its translation, or its body where
    /// an argument is a set.
    pub(crate) fn with_parameters(
        &mut self,
        def: DefId,
        args: &[Expr],
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let known = self
            .read
            .get(&def)
            .and_then(|place| self.schema.definitions.get(*place));
        let types: Vec<Option<Ty>> = match known {
            Some(known) => known
                .parameters
                .iter()
                .map(|(_, ty)| Some(ty.clone()))
                .collect(),
            None => vec![None; args.len()],
        };
        let mut values = Vec::new();
        for (arg, ty) in args.iter().zip(&types) {
            values.push(self.value(arg, frame, ty.as_ref())?);
        }
        let is_plain = values
            .iter()
            .zip(&types)
            .all(|(value, ty)| match (value, ty) {
                (Value::Set(_), _) => false,
                (Value::Term(_, found), Some(ty)) => found.same(ty),
                (Value::Term(_, found), None) => !matches!(found, Ty::Str | Ty::Empty),
            });
        if is_plain && let Some(value) = self.folded(def, values.clone())? {
            return Ok(value);
        }
        self.unfolded(def, values, want)
    }

    /// The body of `def` on `values`.
    pub(crate) fn unfolded(
        &mut self,
        def: DefId,
        values: Vec<Value>,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let size = self.module.spec().def(def).frame_size;
        let frame = Frame::new(def, size, values, None);
        self.body_value(def, &frame, want)
    }

    /// A use of the translation of `def`, which is read first if it was not, or nothing if it
    /// gives a set that no function to truth values holds, or speaks of the state in the action,
    /// which stands before the definitions over the state.
    fn folded(&mut self, def: DefId, values: Vec<Value>) -> Read<Option<Value>> {
        let mut terms = Vec::new();
        let mut types = Vec::new();
        for value in values {
            let Value::Term(term, ty) = value else {
                return Ok(None);
            };
            terms.push(term);
            types.push(ty);
        }
        if !self.read.contains_key(&def) {
            let Some(definition) = self.define(def, &types)? else {
                return Ok(None);
            };
            let _none = self.read.insert(def, self.schema.definitions.len());
            self.schema.definitions.push(definition);
        }
        let place = self.read.get(&def).copied().unwrap_or_default();
        let Some(definition) = self.schema.definitions.get(place) else {
            return Ok(None);
        };
        let (name, ty) = (definition.name.clone(), definition.result.clone());
        if definition.of_state && self.is_in_action {
            return Ok(None);
        }
        if !definition.of_state {
            let use_ = if terms.is_empty() {
                Term::Name(name)
            } else {
                Term::Call(name, terms)
            };
            return Ok(Some(Value::of(use_, ty)));
        }
        self.state_reads += 1;
        Ok(Some(if let Ty::SetOf(element) = ty {
            Value::Set(Set::Defined(Box::new(Term::OfState(name, terms)), *element))
        } else {
            Value::of(Term::OfState(name, terms), ty)
        }))
    }

    /// The translation of `def` for parameters of the types `types`.
    fn define(&mut self, def: DefId, types: &[Ty]) -> Read<Option<Definition>> {
        let spec = self.module.spec();
        let around = (self.names.begin(), std::mem::take(&mut self.lets));
        let reads = self.state_reads;
        let written = spec.param_names.get(&def).cloned().unwrap_or_default();
        let mut parameters = Vec::new();
        for (index, ty) in types.iter().enumerate() {
            let name = written.get(index).map_or("a", |name| name.as_str());
            parameters.push((self.names.local(name), ty.clone()));
        }
        let values = parameters
            .iter()
            .map(|(name, ty)| Value::of(Term::name(name), ty.clone()));
        let body = self.body(def)?;
        let frame = Frame::new(def, spec.def(def).frame_size, values.collect(), None);
        let value = self.body_value(def, &frame, None)?;
        let of_state = self.state_reads > reads;
        let read = match value {
            Value::Term(term, ty) => Some((Body::Term(self.lets.place(term)), ty)),
            Value::Set(set) if of_state && set.element() == Ty::Int => {
                let set = set.map(&mut |term| self.lets.inline(term));
                let element = self.names.local("x");
                Some((Body::Set(element, set), Ty::SetOf(Box::new(Ty::Int))))
            }
            Value::Set(set) if is_domain(&set) || self.base(&set).is_none() => None,
            Value::Set(set) => {
                let (term, ty) = self.held(set, None, body, &frame)?;
                Some((Body::Term(self.lets.place(term)), ty))
            }
        };
        self.names.resume(around.0);
        self.lets = around.1;
        let info = spec.def(def);
        let wanted = info
            .name
            .as_str()
            .rsplit('!')
            .next()
            .unwrap_or_default()
            .to_owned();
        let module = self.module.definition_location(def).module().to_owned();
        Ok(read.map(|(text, result)| Definition {
            name: self.names.global(&wanted, &format!("{wanted}_def")),
            module,
            parameters,
            result,
            body: text,
            of_state,
        }))
    }
}

/// Whether `set` is a range, which a definition names for the domains of variables.
fn is_domain(set: &Set) -> bool {
    match set {
        Set::Members(..) | Set::Range(..) => true,
        Set::Union(a, b) => is_domain(a) || is_domain(b),
        Set::Nat
        | Set::Int
        | Set::Booleans
        | Set::Enum(_)
        | Set::Values(..)
        | Set::Intersection(..)
        | Set::Minus(..)
        | Set::Filter(..)
        | Set::Image(..)
        | Set::Data(..)
        | Set::State(..)
        | Set::Subsets(_)
        | Set::Product(_)
        | Set::Record(_)
        | Set::Cases(..)
        | Set::Functions(..)
        | Set::Sequences(..)
        | Set::Elements(..)
        | Set::If(..)
        | Set::Match(..)
        | Set::Defined(..) => false,
    }
}
