// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `Core` program `wide`, printed by `lake exe emit wide`: generated, not edited.
//!
//! A domain is a newtype of the narrowest Rust integer that holds it, a record a struct of
//! private fields without its ghost fields, an enumeration an enum with named fields, and
//! each `Seq T N` a struct of `[T; N]` and a length. Every operation is printed in a form
//! that cannot panic, and equals `Core.eval`'s operation whenever the program's obligations
//! (G3) hold.

#![forbid(unsafe_code)]

/// From `Core` domain `Ticket`: the integers from 0 to 100000 for which `x % 7 != 3`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Ticket(u32);

impl Ticket {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(100000);

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u32) -> Option<Self> {
        if x <= 100000 && i128::from(x) % 7 != 3 {
            Some(Self(x))
        } else {
            None
        }
    }

    /// The value, as its representation.
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// From `Core` domain `Offset`: the integers from -3000000000 to 3000000000.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Offset(i64);

impl Offset {
    /// The least value of the domain.
    pub const MIN: Self = Self(-3000000000);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(3000000000);

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: i64) -> Option<Self> {
        if (-3000000000..=3000000000).contains(&x) {
            Some(Self(x))
        } else {
            None
        }
    }

    /// The value, as its representation.
    pub const fn get(self) -> i64 {
        self.0
    }
}

/// From `Core` domain `Count`: the integers from 1 to 4000000000.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Count(u32);

impl Count {
    /// The least value of the domain.
    pub const MIN: Self = Self(1);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(4000000000);

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u32) -> Option<Self> {
        if (1..=4000000000).contains(&x) {
            Some(Self(x))
        } else {
            None
        }
    }

    /// The value, as its representation.
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// The length of a `Core` sequence of capacity 1: the integers from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Len1(u8);

impl Len1 {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(1);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 2] = [Self(0), Self(1)];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 1 {
            Some(Self(x))
        } else {
            None
        }
    }

    /// The value, as its representation.
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// From `Core` record `S`: its fields satisfy `lo <= hi`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct S {
    t: Ticket,
    lo: Offset,
    hi: Offset,
    c: Count,
}

impl S {
    /// A value of `S` of its fields; `None` if they do not satisfy its relation.
    pub fn new(t: Ticket, lo: Offset, hi: Offset, c: Count) -> Option<Self> {
        if i128::from(lo.get()) <= i128::from(hi.get()) {
            Some(Self { t, lo, hi, c })
        } else {
            None
        }
    }

    /// Field `t`.
    pub fn t(self) -> Ticket {
        self.t
    }

    /// Field `lo`.
    pub fn lo(self) -> Offset {
        self.lo
    }

    /// Field `hi`.
    pub fn hi(self) -> Offset {
        self.hi
    }

    /// Field `c`.
    pub fn c(self) -> Count {
        self.c
    }
}

/// From `Core` enumeration `Ev`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ev {
    /// Variant `Tick`.
    Tick,
    /// Variant `Take`.
    Take {
        /// Field `t`.
        t: Ticket,
    },
}

/// From `Core` enumeration `Out`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Out {
    /// Variant `Taken`.
    Taken {
        /// Field `t`.
        t: Ticket,
    },
}

impl Out {
    const DEFAULT: Self = Self::Taken { t: Ticket::MIN };
}

/// `Core`'s `Seq Out 1`: at most 1 value of `Out`, the slots at or past
/// its length holding `Out::DEFAULT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq1Out {
    items: [Out; 1],
    len: Len1,
}

impl Seq1Out {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [Out::DEFAULT; 1],
        len: Len1::MIN,
    };

    /// How many values it holds.
    pub const fn length(self) -> u8 {
        self.len.get()
    }

    /// The value at `i`; `None` at or past its length.
    pub fn get(self, i: usize) -> Option<Out> {
        if i < usize::from(self.len.get()) {
            self.items.get(i).copied()
        } else {
            None
        }
    }

    /// The last value; `None` if it is empty.
    pub fn last(self) -> Option<Out> {
        self.get(usize::from(self.len.get()).wrapping_sub(1))
    }

    /// The sequence with `v` after its values; the same sequence if it is full.
    pub fn push(self, v: Out) -> Self {
        let mut s = self;
        if let Some(slot) = s.items.get_mut(usize::from(s.len.get())) {
            *slot = v;
            s.len = Len1(s.len.get().wrapping_add(1));
        }
        s
    }

    /// The sequence of its first `k` values; the same sequence if `k` is past its length.
    pub fn take(self, k: usize) -> Self {
        let mut s = self;
        if k <= usize::from(s.len.get()) {
            for slot in s.items.iter_mut().skip(k) {
                *slot = Out::DEFAULT;
            }
            s.len = Len1(u8::try_from(k).unwrap_or(u8::MAX));
        }
        s
    }

    /// The sequence without its first `k` values; the same sequence if `k` is past its length.
    pub fn skip(self, k: usize) -> Self {
        let n = usize::from(self.len.get());
        if k > n {
            return self;
        }
        let mut s = Self::EMPTY;
        for (slot, v) in s.items.iter_mut().zip(self.items.iter().take(n).skip(k)) {
            *slot = *v;
        }
        s.len = Len1(u8::try_from(n.wrapping_sub(k)).unwrap_or(u8::MAX));
        s
    }

    /// The sequence with the values of `t` after its own; the same sequence if they do not fit.
    pub fn append(self, t: Self) -> Self {
        let mut s = self;
        let n = usize::from(s.len.get());
        let m = usize::from(t.len.get());
        if n.saturating_add(m) <= 1 {
            for (slot, v) in s.items.iter_mut().skip(n).zip(t.items.iter().take(m)) {
                *slot = *v;
            }
            s.len = Len1(s.len.get().wrapping_add(t.len.get()));
        }
        s
    }

    /// The sequence with the value at `i` replaced by `v`; the same sequence at or past its length.
    pub fn set(self, i: usize, v: Out) -> Self {
        let mut s = self;
        if i < usize::from(s.len.get()) {
            if let Some(slot) = s.items.get_mut(i) {
                *slot = v;
            }
        }
        s
    }
}

/// The outbox: the outputs one step emits, at most 1.
pub type Outbox = Seq1Out;

impl S {
    /// From `Core` function `gap`.
    pub fn gap(self) -> i64 {
        self.hi.get().wrapping_sub(self.lo.get())
    }

    /// From `Core` function `share`.
    pub fn share(self, k: Count) -> u32 {
        self.c.get() / core::num::NonZeroU32::new(k.get()).unwrap_or(core::num::NonZeroU32::MIN)
            % core::num::NonZeroU32::new(k.get()).unwrap_or(core::num::NonZeroU32::MIN)
    }

    /// From `Core` function `total`.
    pub fn total(self) -> u64 {
        u64::from(self.c.get()).wrapping_add(u64::from(self.t.get()))
    }

    /// From `Core` function `ticketOf`.
    pub fn ticket_of(self, x: u32) -> Option<Ticket> {
        Ticket::new(x)
    }

    /// From `Core` function `below`.
    pub fn below(self, x: i64) -> bool {
        x < self.lo.get() || x >= self.hi.get()
    }

    /// From `Core` action `shrink`.
    pub fn shrink(&mut self) {
        self.hi = self.lo;
    }

    /// From `Core` action `take`.
    pub fn take(&mut self, event: Ev, outbox: &mut Outbox) {
        match event {
            Ev::Take { t } => {
                self.t = t;
                *outbox = outbox.push(Out::Taken { t });
            }
            Ev::Tick => {
                *outbox = outbox.push(Out::Taken { t: self.t });
            }
        }
    }
}
