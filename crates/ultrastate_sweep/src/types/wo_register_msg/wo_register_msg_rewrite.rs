// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A write-once register message with its identifiers rewritten.

use crate::{Rewrite, RewritePlan, WORegisterMsg};

impl<R, RequestId, Value, InternalMsg> Rewrite<R> for WORegisterMsg<RequestId, Value, InternalMsg>
where
    InternalMsg: Rewrite<R>,
    RequestId: Clone,
    Value: Rewrite<R>,
{
    /// The message with its internal message and value rewritten; request
    /// identifiers name no actor and are kept.
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        match self {
            WORegisterMsg::Internal(msg) => WORegisterMsg::Internal(msg.rewrite(plan)),
            WORegisterMsg::Put(rid, v) => WORegisterMsg::Put(rid.clone(), v.rewrite(plan)),
            WORegisterMsg::Get(rid) => WORegisterMsg::Get(rid.clone()),
            WORegisterMsg::PutOk(rid) => WORegisterMsg::PutOk(rid.clone()),
            WORegisterMsg::PutFail(rid) => WORegisterMsg::PutFail(rid.clone()),
            WORegisterMsg::GetOk(rid, v) => WORegisterMsg::GetOk(rid.clone(), v.rewrite(plan)),
        }
    }
}
