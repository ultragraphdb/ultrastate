// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Validates `of_message : Message -> Event` and maps message constructors to arrival events.

use std::collections::{BTreeMap, BTreeSet};

use super::validate::{is_proof_ident, peel_fun, PROOF_PREFIX};
use crate::{Arg, AstTerm, MatchBranch, PrintedInductive, RustGenError};

pub(super) fn parse_of_message(
    body: &AstTerm,
    ty: &AstTerm,
    message: &PrintedInductive,
    event: &PrintedInductive,
) -> Result<BTreeMap<String, String>, RustGenError> {
    let AstTerm::Forall {
        binders: ty_binders,
        body: ty_ret,
    } = ty
    else {
        return Err(RustGenError::at(
            "of_message",
            "`of_message` must have type `Message -> Event`",
        ));
    };
    if ty_binders.len() != 1
        || !is_proof_ident(ty_binders[0].ty(), "Message")
        || !is_proof_ident(ty_ret, "Event")
    {
        return Err(RustGenError::at(
            "of_message",
            "`of_message` must have type `Message -> Event`",
        ));
    }
    let (binders, inner) = peel_fun(body);
    if binders.len() != 1 || !is_proof_ident(binders[0].ty(), "Message") {
        return Err(RustGenError::at(
            "of_message",
            "`of_message` must take only a `Message` parameter",
        ));
    }
    let AstTerm::Match { branches, .. } = inner else {
        return Err(RustGenError::at(
            "of_message",
            "`of_message` must be a `match` on `Message`",
        ));
    };
    let mut map = BTreeMap::new();
    let mut used_events = BTreeSet::new();
    for branch in branches {
        let (msg_ctor, ev_ctor) = check_of_message_branch(branch, message, event)?;
        if map.insert(msg_ctor.clone(), ev_ctor.clone()).is_some() {
            return Err(RustGenError::at(
                "of_message",
                format!("duplicate branch for message constructor `{msg_ctor}`"),
            ));
        }
        if !used_events.insert(ev_ctor.clone()) {
            return Err(RustGenError::at(
                "of_message",
                format!("event constructor `{ev_ctor}` is mapped by two message constructors"),
            ));
        }
    }
    for variant in message.variants() {
        if !map.contains_key(variant.name()) {
            return Err(RustGenError::at(
                "of_message",
                format!(
                    "`of_message` omits message constructor `{}`",
                    variant.name()
                ),
            ));
        }
    }
    Ok(map)
}

fn check_of_message_branch(
    branch: &MatchBranch,
    message: &PrintedInductive,
    event: &PrintedInductive,
) -> Result<(String, String), RustGenError> {
    let Some(msg_ctor) = branch.constructor().strip_prefix(PROOF_PREFIX) else {
        return Err(RustGenError::at(
            "of_message",
            format!(
                "unexpected branch `{}` in `of_message`",
                branch.constructor()
            ),
        ));
    };
    let Some(msg_var) = message.variants().iter().find(|v| v.name() == msg_ctor) else {
        return Err(RustGenError::at(
            "of_message",
            format!("unknown `Message` constructor `{msg_ctor}`"),
        ));
    };
    let (ev_qname, call_args) = extract_event_ctor(msg_ctor, branch.body())?;
    let Some(ev_ctor) = ev_qname.strip_prefix(PROOF_PREFIX) else {
        return Err(RustGenError::at(
            "of_message",
            format!("arm `{msg_ctor}` does not build an `Event` constructor"),
        ));
    };
    let Some(ev_var) = event.variants().iter().find(|v| v.name() == ev_ctor) else {
        return Err(RustGenError::at(
            "of_message",
            format!("unknown `Event` constructor `{ev_ctor}`"),
        ));
    };
    let same_arity = branch.binders().len() == msg_var.params().len()
        && call_args.len() == ev_var.params().len()
        && call_args.len() == branch.binders().len();
    let same_order = branch
        .binders()
        .iter()
        .zip(call_args)
        .all(|(binder, arg)| matches!(arg.term(), AstTerm::Ident(name) if name == binder));
    if !same_arity || !same_order {
        return Err(RustGenError::at(
            "of_message",
            format!("arm `{msg_ctor}` must forward all arguments in order to `{ev_ctor}`"),
        ));
    }
    Ok((msg_ctor.to_owned(), ev_ctor.to_owned()))
}

fn extract_event_ctor<'a>(
    msg_ctor: &str,
    body: &'a AstTerm,
) -> Result<(&'a str, &'a [Arg]), RustGenError> {
    let err = || {
        RustGenError::at(
            "of_message",
            format!("arm `{msg_ctor}` does not build an `Event` constructor"),
        )
    };
    match body {
        AstTerm::Ident(name) => Ok((name.as_str(), &[])),
        AstTerm::App { head, args, .. } => match head.as_ref() {
            AstTerm::Ident(name) => Ok((name.as_str(), args.as_slice())),
            AstTerm::Int(_)
            | AstTerm::BigInt(_)
            | AstTerm::Bool(_)
            | AstTerm::App { .. }
            | AstTerm::Fun { .. }
            | AstTerm::Forall { .. }
            | AstTerm::Let { .. }
            | AstTerm::Match { .. }
            | AstTerm::Fix { .. }
            | AstTerm::Sort(_) => Err(err()),
        },
        AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => Err(err()),
    }
}
