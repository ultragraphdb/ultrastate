// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The history recorded as the threads invoke and return.

use crate::types::call::Call;
use crate::{ConsistencyTester, LinearizabilityTester, SequentialSpec};
use std::fmt::Debug;

impl<T, RefObj> ConsistencyTester<T, RefObj> for LinearizabilityTester<T, RefObj>
where
    T: Copy + Debug + Ord,
    RefObj: Clone + SequentialSpec,
    RefObj::Op: Clone + Debug,
    RefObj::Ret: Clone + Debug + PartialEq,
{
    fn on_invoke(&mut self, thread_id: T, op: RefObj::Op) -> Result<&mut Self, String> {
        self.still_valid()?;
        if let Some(&index) = self.in_flight.get(&thread_id) {
            self.valid = false;
            let pending = &self.calls[index].op;
            return Err(format!(
                "the thread {thread_id:?} invoked {op:?} while {pending:?} was in flight"
            ));
        }
        let _: Option<usize> = self.in_flight.insert(thread_id, self.calls.len());
        let invoked = self.tick();
        self.calls.push(Call {
            thread: thread_id,
            op,
            invoked,
            returned: None,
        });
        Ok(self)
    }

    fn on_return(&mut self, thread_id: T, ret: RefObj::Ret) -> Result<&mut Self, String> {
        self.still_valid()?;
        let Some(index) = self.in_flight.remove(&thread_id) else {
            self.valid = false;
            return Err(format!(
                "the thread {thread_id:?} returned {ret:?} without an invocation"
            ));
        };
        let returned = self.tick();
        if let Some(call) = self.calls.get_mut(index) {
            call.returned = Some((returned, ret));
        }
        Ok(self)
    }

    fn is_consistent(&self) -> bool {
        self.serialized_history().is_some()
    }
}

impl<T, RefObj: SequentialSpec> LinearizabilityTester<T, RefObj> {
    /// An error if the history is invalid.
    fn still_valid(&self) -> Result<(), String> {
        if self.valid {
            Ok(())
        } else {
            Err("the history became invalid before".to_owned())
        }
    }

    /// The clock's next tick.
    fn tick(&mut self) -> usize {
        let now = self.clock;
        self.clock += 1;
        now
    }
}
