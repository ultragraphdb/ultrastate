// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Symbols of string literals, found without `tla-rs`'s interner after the first time.

use std::cell::RefCell;

use tla_tools_value::Symbol;

/// The literals a thread keeps; a literal past its place's first replaces it.
const PLACES: usize = 1024;

/// A literal by its address and length, with its symbol.
type Place = Option<(usize, usize, Symbol)>;

/// The symbol of the literal `text`. Each thread keeps the symbols of the literals it asked for
/// by address, which no other text takes while the process runs, so that threads do not meet in
/// the interner's locks.
pub(crate) fn symbol(text: &'static str) -> Symbol {
    thread_local! {
        static SYMBOLS: RefCell<Vec<Place>> = RefCell::new(vec![None; PLACES]);
    }
    let (address, length) = (text.as_ptr().addr(), text.len());
    let place = (address ^ (address >> 10) ^ (length << 5)) % PLACES;
    SYMBOLS.with_borrow_mut(|symbols| match symbols.get_mut(place) {
        Some(Some((a, l, known))) if (*a, *l) == (address, length) => *known,
        Some(slot) => {
            let interned = Symbol::intern(text);
            *slot = Some((address, length, interned));
            interned
        }
        None => Symbol::intern(text),
    })
}
