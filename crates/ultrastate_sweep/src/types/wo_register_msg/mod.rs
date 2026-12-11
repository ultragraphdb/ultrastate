// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The messages of a write-once register service, and their record in a
//! history.

mod wo_register_msg_rewrite;

use crate::{ConsistencyTester, Envelope, Id, WORegister, WORegisterOp, WORegisterRet};
use std::fmt::Debug;

/// A message of a write-once-register-like service: a client's request, a
/// server's reply, or a message among servers.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum WORegisterMsg<RequestId, Value, InternalMsg> {
    /// A message among servers.
    Internal(InternalMsg),
    /// A client asks to write the value.
    Put(RequestId, Value),
    /// A client asks to read.
    Get(RequestId),
    /// The write of the request succeeded.
    PutOk(RequestId),
    /// The write of the request failed: another value was written.
    PutFail(RequestId),
    /// The read of the request returned the value.
    GetOk(RequestId, Value),
}

impl<RequestId, Value, InternalMsg> WORegisterMsg<RequestId, Value, InternalMsg> {
    /// For [`ActorModel::record_msg_out`](crate::ActorModel::record_msg_out):
    /// records a [`WORegisterOp::Read`] invoked by the sender of a `Get` and
    /// a [`WORegisterOp::Write`] invoked by the sender of a `Put`.
    pub fn record_invocations<C, H>(_cfg: &C, history: &H, env: Envelope<&Self>) -> Option<H>
    where
        H: Clone + ConsistencyTester<Id, WORegister<Value>>,
        Value: Clone + Debug + PartialEq,
    {
        let op = match env.msg() {
            WORegisterMsg::Get(_) => WORegisterOp::Read,
            WORegisterMsg::Put(_, value) => WORegisterOp::Write(value.clone()),
            WORegisterMsg::Internal(_)
            | WORegisterMsg::PutOk(_)
            | WORegisterMsg::PutFail(_)
            | WORegisterMsg::GetOk(_, _) => return None,
        };
        let mut history = history.clone();
        // An invalid history fails the tester's consistency.
        drop(history.on_invoke(env.src(), op));
        Some(history)
    }

    /// For [`ActorModel::record_msg_in`](crate::ActorModel::record_msg_in):
    /// records the return of a read to the recipient of a `GetOk`, and of a
    /// write to the recipient of a `PutOk` or `PutFail`.
    pub fn record_returns<C, H>(_cfg: &C, history: &H, env: Envelope<&Self>) -> Option<H>
    where
        H: Clone + ConsistencyTester<Id, WORegister<Value>>,
        Value: Clone + Debug + PartialEq,
    {
        let ret = match env.msg() {
            WORegisterMsg::GetOk(_, value) => WORegisterRet::ReadOk(Some(value.clone())),
            WORegisterMsg::PutOk(_) => WORegisterRet::WriteOk,
            WORegisterMsg::PutFail(_) => WORegisterRet::WriteFail,
            WORegisterMsg::Internal(_) | WORegisterMsg::Put(_, _) | WORegisterMsg::Get(_) => {
                return None;
            }
        };
        let mut history = history.clone();
        // An invalid history fails the tester's consistency.
        drop(history.on_return(env.dst(), ret));
        Some(history)
    }
}
