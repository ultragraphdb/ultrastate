// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The messages of a register service, and their record in a history.

use crate::{ConsistencyTester, Envelope, Id, Register, RegisterOp, RegisterRet};
use std::fmt::Debug;

/// A message of a register-like service: a client's request, a server's
/// reply, or a message among servers.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RegisterMsg<RequestId, Value, InternalMsg> {
    /// A message among servers.
    Internal(InternalMsg),
    /// A client asks to write the value.
    Put(RequestId, Value),
    /// A client asks to read.
    Get(RequestId),
    /// The write of the request completed.
    PutOk(RequestId),
    /// The read of the request returned the value.
    GetOk(RequestId, Value),
}

impl<RequestId, Value, InternalMsg> RegisterMsg<RequestId, Value, InternalMsg> {
    /// For [`ActorModel::record_msg_out`](crate::ActorModel::record_msg_out):
    /// records a [`RegisterOp::Read`] invoked by the sender of a `Get` and a
    /// [`RegisterOp::Write`] invoked by the sender of a `Put`.
    pub fn record_invocations<C, H>(_cfg: &C, history: &H, env: Envelope<&Self>) -> Option<H>
    where
        H: Clone + ConsistencyTester<Id, Register<Value>>,
        Value: Clone + Debug + PartialEq,
    {
        let op = match env.msg() {
            RegisterMsg::Get(_) => RegisterOp::Read,
            RegisterMsg::Put(_, value) => RegisterOp::Write(value.clone()),
            RegisterMsg::Internal(_) | RegisterMsg::PutOk(_) | RegisterMsg::GetOk(_, _) => {
                return None;
            }
        };
        let mut history = history.clone();
        // An invalid history fails the tester's consistency.
        drop(history.on_invoke(env.src(), op));
        Some(history)
    }

    /// For [`ActorModel::record_msg_in`](crate::ActorModel::record_msg_in):
    /// records the return of a read to the recipient of a `GetOk` and of a
    /// write to the recipient of a `PutOk`.
    pub fn record_returns<C, H>(_cfg: &C, history: &H, env: Envelope<&Self>) -> Option<H>
    where
        H: Clone + ConsistencyTester<Id, Register<Value>>,
        Value: Clone + Debug + PartialEq,
    {
        let ret = match env.msg() {
            RegisterMsg::GetOk(_, value) => RegisterRet::ReadOk(value.clone()),
            RegisterMsg::PutOk(_) => RegisterRet::WriteOk,
            RegisterMsg::Internal(_) | RegisterMsg::Put(_, _) | RegisterMsg::Get(_) => {
                return None;
            }
        };
        let mut history = history.clone();
        // An invalid history fails the tester's consistency.
        drop(history.on_return(env.dst(), ret));
        Some(history)
    }
}
