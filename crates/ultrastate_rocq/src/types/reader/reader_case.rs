// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, Expr, ExprKind, Local};

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Arm, Set, Term, Ty, UnionTy};
use crate::types::schema::Constructor;

/// The values of the arms read, each with its constructor and variables, and that of `OTHER`.
type Arms = (Vec<Arm<Value>>, Option<Value>);

impl Reader<'_> {
    /// `CASE`: a `match` where every guard tests the tag of one message or event, else a chain
    /// of `if` whose last arm needs no guard.
    ///
    /// `read` gives what an arm's text denotes in a frame.
    pub(crate) fn case(
        &mut self,
        arms: &[(Expr, Expr)],
        other: Option<&Expr>,
        expr: &Expr,
        frame: &Frame,
        read: &impl Fn(&mut Self, &Expr, &Frame) -> Read<Value>,
    ) -> Read<Value> {
        if let Some((local, tags)) = tested(arms)
            && let Some(Value::Term(on, Ty::Union(union))) = frame.get(local)
            && !matches!(on, Term::Tagged(..))
        {
            let bodies: Vec<(Vec<&str>, &Expr)> = tags
                .into_iter()
                .zip(arms.iter().map(|(_, body)| body))
                .collect();
            let found = self.arms((local, &on, union), &bodies, other, frame, read)?;
            let covered = found.0.len() == self.schema.of(union).count();
            if other.is_none() && !covered {
                return Err(self.refuse(frame, expr, "a CASE on a tag without an arm for each"));
            }
            return self.matched(on, found, covered, expr, frame);
        }
        let mut chain: Vec<(Term, Value)> = Vec::new();
        for (guard, body) in arms {
            let guard = self.boolean(guard, frame)?;
            if guard == Term::Bool(false) {
                continue;
            }
            let is_last = guard == Term::Bool(true);
            chain.push((guard, read(self, body, frame)?));
            if is_last {
                return self.chained(chain, expr, frame);
            }
        }
        let Some(other) = other else {
            let what = "a CASE without OTHER, whose value is unknown where no guard holds";
            return Err(self.refuse(frame, expr, what));
        };
        chain.push((Term::Bool(true), read(self, other, frame)?));
        self.chained(chain, expr, frame)
    }

    fn chained(
        &mut self,
        mut chain: Vec<(Term, Value)>,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let last = chain
            .pop()
            .ok_or_else(|| self.refuse(frame, expr, "a CASE without an arm that can hold"))?;
        let mut value = last.1;
        for (guard, body) in chain.into_iter().rev() {
            value = self.branches(guard, body, value, expr, frame)?;
        }
        Ok(value)
    }

    /// The arms of a `match` on the variable `on`, whose value is a term of a union. The first
    /// arm of a tag holds.
    fn arms(
        &mut self,
        on: (Local, &Term, UnionTy),
        bodies: &[(Vec<&str>, &Expr)],
        other: Option<&Expr>,
        frame: &Frame,
        value_of: &impl Fn(&mut Self, &Expr, &Frame) -> Read<Value>,
    ) -> Read<Arms> {
        let (local, on, union) = on;
        let owner = if let Term::Name(name) = on {
            name.clone()
        } else {
            "e".to_owned()
        };
        let mut read: Vec<Arm<Value>> = Vec::new();
        for (tags, body) in bodies {
            for tag in tags {
                let found = self.schema.of(union).find(|item| item.tag == *tag).cloned();
                let constructor = found
                    .ok_or_else(|| self.refuse(frame, body, &format!("the unknown tag {tag:?}")))?;
                if read.iter().any(|arm| arm.constructor == constructor.name) {
                    continue;
                }
                let around = self.names.snapshot();
                let start = self.lets.open();
                let (binders, value) = self.taken_apart(&constructor, &owner);
                let inner = rebind(frame, local, value);
                let body = value_of(self, body, &inner)?;
                self.lets.close(start);
                self.names.resume(around);
                read.push(Arm {
                    constructor: constructor.name,
                    binders,
                    body,
                });
            }
        }
        let other = other
            .map(|other| value_of(self, other, frame))
            .transpose()?;
        Ok((read, other))
    }

    /// Variables for the fields of `constructor`, and the message or event of them.
    pub(crate) fn taken_apart(
        &mut self,
        constructor: &Constructor,
        owner: &str,
    ) -> (Vec<String>, Value) {
        let names = constructor
            .fields
            .iter()
            .map(|(name, set)| self.names.bound(&format!("{owner}_{name}"), set));
        let binders: Vec<String> = names.collect();
        let fields = binders.iter().map(|name| Term::name(name)).collect();
        let term = Term::Tagged(constructor.name.clone(), fields);
        (binders, Value::Term(term, Ty::Union(constructor.union)))
    }

    /// The `match` on `on` of the arms read.
    fn matched(
        &mut self,
        on: Term,
        read: Arms,
        covered: bool,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let (arms, other) = read;
        let other = other.filter(|_| !covered);
        let mut sets = Vec::new();
        let mut terms = Vec::new();
        let mut ty: Option<Ty> = None;
        for arm in arms {
            let (constructor, binders) = (arm.constructor, arm.binders);
            match arm.body {
                Value::Set(body) => sets.push(Arm {
                    constructor,
                    binders,
                    body,
                }),
                Value::Term(body, found) => {
                    ty = Some(self.joined(ty, found, expr, frame)?);
                    terms.push(Arm {
                        constructor,
                        binders,
                        body,
                    });
                }
            }
        }
        let on = Box::new(on);
        match other {
            Some(Value::Set(other)) if terms.is_empty() => {
                Ok(Value::Set(Set::Match(on, sets, Some(Box::new(other)))))
            }
            Some(Value::Term(other, found)) if sets.is_empty() => {
                let ty = self.joined(ty, found, expr, frame)?;
                Ok(Value::Term(
                    Term::Match(on, terms, Some(Box::new(other))),
                    ty,
                ))
            }
            None if terms.is_empty() => Ok(Value::Set(Set::Match(on, sets, None))),
            None if sets.is_empty() => Ok(Value::Term(
                Term::Match(on, terms, None),
                ty.unwrap_or(Ty::Empty),
            )),
            Some(_) | None => Err(self.refuse(frame, expr, "a CASE between sets and values")),
        }
    }

    fn joined(&self, ty: Option<Ty>, found: Ty, expr: &Expr, frame: &Frame) -> Read<Ty> {
        match ty {
            Some(ty) => self.common(&ty, &found, expr, frame),
            None => Ok(found),
        }
    }
}

/// `frame` with `value` for the variable `local` of the frame or of one around it.
fn rebind(frame: &Frame, local: Local, value: Value) -> Frame {
    frame.with_up(local.hops, local.slot, value)
}

/// The variable whose tag each guard tests, and the tags of each arm.
fn tested(arms: &[(Expr, Expr)]) -> Option<(Local, Vec<Vec<&str>>)> {
    let mut on: Option<Local> = None;
    let mut tags = Vec::new();
    for (guard, _) in arms {
        let (local, found) = tag_test(guard)?;
        if on.is_some_and(|known| known != local) {
            return None;
        }
        on = Some(local);
        tags.push(found);
    }
    Some((on?, tags))
}

/// The variable and the tags of `x.tag = "T"` or `x.tag \in {"T", ...}`.
fn tag_test(guard: &Expr) -> Option<(Local, Vec<&str>)> {
    let ExprKind::Builtin {
        op: op @ (Builtin::Eq | Builtin::In),
        args,
    } = &guard.kind
    else {
        return None;
    };
    let [
        Expr {
            kind: ExprKind::Dot { record, field },
            ..
        },
        tags,
    ] = args.as_slice()
    else {
        return None;
    };
    let ExprKind::Local(local) = &record.kind else {
        return None;
    };
    let texts = if *op == Builtin::Eq {
        vec![tags]
    } else if let ExprKind::SetEnum(items) = &tags.kind {
        items.iter().collect()
    } else {
        return None;
    };
    let texts: Option<Vec<&str>> = texts
        .into_iter()
        .map(|item| {
            if let ExprKind::Str(text) = &item.kind {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect();
    (field.as_str() == "tag").then_some((*local, texts?))
}
