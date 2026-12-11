// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A write-once register's operational semantics: the first write sets the
//! value, a later write succeeds only with the same value, a read returns
//! the value if any.

use crate::{SequentialSpec, WORegister, WORegisterOp, WORegisterRet};
use std::fmt::Debug;

impl<T: Clone + Debug + PartialEq> SequentialSpec for WORegister<T> {
    type Op = WORegisterOp<T>;
    type Ret = WORegisterRet<T>;

    fn invoke(&mut self, op: &Self::Op) -> Self::Ret {
        match (op, &self.0) {
            (WORegisterOp::Write(v), None) => {
                self.0 = Some(v.clone());
                WORegisterRet::WriteOk
            }
            (WORegisterOp::Write(v), Some(held)) if v == held => WORegisterRet::WriteOk,
            (WORegisterOp::Write(_), Some(_)) => WORegisterRet::WriteFail,
            (WORegisterOp::Read, _) => WORegisterRet::ReadOk(self.0.clone()),
        }
    }

    fn is_valid_step(&mut self, op: &Self::Op, ret: &Self::Ret) -> bool {
        match (op, ret, &self.0) {
            (WORegisterOp::Write(v), WORegisterRet::WriteOk, None) => {
                self.0 = Some(v.clone());
                true
            }
            (WORegisterOp::Write(v), WORegisterRet::WriteOk, Some(held)) => v == held,
            (WORegisterOp::Write(v), WORegisterRet::WriteFail, Some(held)) => v != held,
            (WORegisterOp::Read, WORegisterRet::ReadOk(v), _) => &self.0 == v,
            (WORegisterOp::Write(_), WORegisterRet::WriteFail, None)
            | (WORegisterOp::Write(_), WORegisterRet::ReadOk(_), _)
            | (WORegisterOp::Read, WORegisterRet::WriteOk | WORegisterRet::WriteFail, _) => false,
        }
    }
}
