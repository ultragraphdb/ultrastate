// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A vector as a reference object: a stack.

use crate::{SequentialSpec, VecOp, VecRet};

impl<T: Clone + PartialEq> SequentialSpec for Vec<T> {
    type Op = VecOp<T>;
    type Ret = VecRet<T>;

    fn invoke(&mut self, op: &Self::Op) -> Self::Ret {
        match op {
            VecOp::Push(v) => {
                self.push(v.clone());
                VecRet::PushOk
            }
            VecOp::Pop => VecRet::PopOk(self.pop()),
            VecOp::Len => VecRet::LenOk(self.len()),
        }
    }

    fn is_valid_step(&mut self, op: &Self::Op, ret: &Self::Ret) -> bool {
        match (op, ret) {
            (VecOp::Push(v), VecRet::PushOk) => {
                self.push(v.clone());
                true
            }
            (VecOp::Pop, VecRet::PopOk(v)) => &self.pop() == v,
            (VecOp::Len, VecRet::LenOk(l)) => &self.len() == l,
            (VecOp::Push(_), VecRet::PopOk(_) | VecRet::LenOk(_))
            | (VecOp::Pop, VecRet::PushOk | VecRet::LenOk(_))
            | (VecOp::Len, VecRet::PushOk | VecRet::PopOk(_)) => false,
        }
    }
}
