// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The panic hook, run with the arena off.

use super::arena_region::off;
use std::panic::{set_hook, take_hook};
use std::sync::Once;

/// Whether the panic hook has been wrapped.
static WRAPPED: Once = Once::new();

/// Wrap the panic hook set now, once in the binary's life, so that it runs
/// with the panicking thread's arena off: what it allocates and keeps,
/// such as the buffer a test harness captures output in, is the wrapped
/// allocator's, and no later world overwrites it. A hook set after this
/// replaces the wrapper and runs with the arena as it is. Nothing is done
/// on a panicking thread, where the hook cannot be set.
pub(crate) fn wrap_panic_hook() {
    if std::thread::panicking() {
        return;
    }
    WRAPPED.call_once(|| {
        let hook = take_hook();
        set_hook(Box::new(move |info| off(|| hook(info))));
    });
}
