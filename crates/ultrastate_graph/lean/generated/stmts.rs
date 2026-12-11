// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `Core` program `stmts`, printed by `lake exe emit stmts`: generated, not edited.
//!
//! A domain is a newtype of the narrowest Rust integer that holds it, a record a struct of
//! private fields without its ghost fields, an enumeration an enum with named fields, and
//! each `Seq T N` a struct of `[T; N]` and a length. Every operation is printed in a form
//! that cannot panic, and equals `Core.eval`'s operation whenever the program's obligations
//! (G3) hold.

#![forbid(unsafe_code)]

/// From `Core` domain `Small`: the integers from 0 to 9.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Small(u8);

impl Small {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(9);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 10] = [
        Self(0),
        Self(1),
        Self(2),
        Self(3),
        Self(4),
        Self(5),
        Self(6),
        Self(7),
        Self(8),
        Self(9),
    ];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 9 {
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

/// The length of a `Core` sequence of capacity 4: the integers from 0 to 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Len4(u8);

impl Len4 {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(4);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 5] = [Self(0), Self(1), Self(2), Self(3), Self(4)];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 4 {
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

/// The length of a `Core` sequence of capacity 10: the integers from 0 to 10.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Len10(u8);

impl Len10 {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(10);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 11] = [
        Self(0),
        Self(1),
        Self(2),
        Self(3),
        Self(4),
        Self(5),
        Self(6),
        Self(7),
        Self(8),
        Self(9),
        Self(10),
    ];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 10 {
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

/// From `Core` record `P`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct P {
    a: Small,
    b: Small,
}

impl P {
    /// A value of `P` of its fields; `None` if they do not satisfy its relation.
    pub fn new(a: Small, b: Small) -> Option<Self> {
        Some(Self { a, b })
    }

    /// Field `a`.
    pub fn a(self) -> Small {
        self.a
    }

    /// Field `b`.
    pub fn b(self) -> Small {
        self.b
    }
}

/// From `Core` record `S`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct S {
    n: Small,
    flags: [bool; 3],
    log: Seq4Small,
    p: P,
}

impl S {
    /// A value of `S` of its fields; `None` if they do not satisfy its relation.
    pub fn new(n: Small, flags: [bool; 3], log: Seq4Small, p: P) -> Option<Self> {
        Some(Self { n, flags, log, p })
    }

    /// Field `n`.
    pub fn n(self) -> Small {
        self.n
    }

    /// Field `flags`.
    pub fn flags(self) -> [bool; 3] {
        self.flags
    }

    /// Field `log`.
    pub fn log(self) -> Seq4Small {
        self.log
    }

    /// Field `p`.
    pub fn p(self) -> P {
        self.p
    }
}

/// From `Core` enumeration `Ev`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ev {
    /// Variant `Tick`.
    Tick,
    /// Variant `Put`.
    Put {
        /// Field `v`.
        v: Small,
        /// Field `w`.
        w: Small,
    },
}

/// From `Core` enumeration `Out`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Out {
    /// Variant `Done`.
    Done {
        /// Field `n`.
        n: Small,
    },
}

impl Out {
    const DEFAULT: Self = Self::Done { n: Small::MIN };
}

/// `Core`'s `Seq Small 4`: at most 4 values of `Small`, the slots at or past
/// its length holding `Small::MIN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq4Small {
    items: [Small; 4],
    len: Len4,
}

impl Seq4Small {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [Small::MIN; 4],
        len: Len4::MIN,
    };

    /// How many values it holds.
    pub const fn length(self) -> u8 {
        self.len.get()
    }

    /// The value at `i`; `None` at or past its length.
    pub fn get(self, i: usize) -> Option<Small> {
        if i < usize::from(self.len.get()) {
            self.items.get(i).copied()
        } else {
            None
        }
    }

    /// The last value; `None` if it is empty.
    pub fn last(self) -> Option<Small> {
        self.get(usize::from(self.len.get()).wrapping_sub(1))
    }

    /// The sequence with `v` after its values; the same sequence if it is full.
    pub fn push(self, v: Small) -> Self {
        let mut s = self;
        if let Some(slot) = s.items.get_mut(usize::from(s.len.get())) {
            *slot = v;
            s.len = Len4(s.len.get().wrapping_add(1));
        }
        s
    }

    /// The sequence of its first `k` values; the same sequence if `k` is past its length.
    pub fn take(self, k: usize) -> Self {
        let mut s = self;
        if k <= usize::from(s.len.get()) {
            for slot in s.items.iter_mut().skip(k) {
                *slot = Small::MIN;
            }
            s.len = Len4(u8::try_from(k).unwrap_or(u8::MAX));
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
        s.len = Len4(u8::try_from(n.wrapping_sub(k)).unwrap_or(u8::MAX));
        s
    }

    /// The sequence with the values of `t` after its own; the same sequence if they do not fit.
    pub fn append(self, t: Self) -> Self {
        let mut s = self;
        let n = usize::from(s.len.get());
        let m = usize::from(t.len.get());
        if n.saturating_add(m) <= 4 {
            for (slot, v) in s.items.iter_mut().skip(n).zip(t.items.iter().take(m)) {
                *slot = *v;
            }
            s.len = Len4(s.len.get().wrapping_add(t.len.get()));
        }
        s
    }

    /// The sequence with the value at `i` replaced by `v`; the same sequence at or past its length.
    pub fn set(self, i: usize, v: Small) -> Self {
        let mut s = self;
        if i < usize::from(s.len.get()) {
            if let Some(slot) = s.items.get_mut(i) {
                *slot = v;
            }
        }
        s
    }
}

/// `Core`'s `Seq Out 10`: at most 10 values of `Out`, the slots at or past
/// its length holding `Out::DEFAULT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq10Out {
    items: [Out; 10],
    len: Len10,
}

impl Seq10Out {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [Out::DEFAULT; 10],
        len: Len10::MIN,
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
            s.len = Len10(s.len.get().wrapping_add(1));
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
            s.len = Len10(u8::try_from(k).unwrap_or(u8::MAX));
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
        s.len = Len10(u8::try_from(n.wrapping_sub(k)).unwrap_or(u8::MAX));
        s
    }

    /// The sequence with the values of `t` after its own; the same sequence if they do not fit.
    pub fn append(self, t: Self) -> Self {
        let mut s = self;
        let n = usize::from(s.len.get());
        let m = usize::from(t.len.get());
        if n.saturating_add(m) <= 10 {
            for (slot, v) in s.items.iter_mut().skip(n).zip(t.items.iter().take(m)) {
                *slot = *v;
            }
            s.len = Len10(s.len.get().wrapping_add(t.len.get()));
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

/// The outbox: the outputs one step emits, at most 10.
pub type Outbox = Seq10Out;

impl S {
    /// From `Core` action `bump`.
    pub fn bump(&mut self) {
        self.n = Small(self.n.get().wrapping_add(1u8));
    }

    /// From `Core` action `locals`.
    pub fn locals(&mut self, k: Small) {
        let a: u8 = 1u8;
        let mut _b: u8 = 2u8;
        _b = a;
        self.n = k;
        self.p.a = k;
        self.p.b = k;
        self.flags[0] = true;
        self.log.items[0] = k;
    }

    /// From `Core` action `branches`.
    pub fn branches(&mut self) {
        if self.n.get() == 0u8 {
            self.bump();
        }
        if self.n.get() == 1u8 {
            self.bump();
        } else {
            self.bump();
            self.bump();
        }
        if self.n.get() == 2u8 {
            self.bump();
        } else if self.n.get() == 3u8 {
            self.bump();
            self.bump();
        }
    }

    /// From `Core` action `loop`.
    pub fn r#loop(&mut self, outbox: &mut Outbox) {
        for i in Small::VALUES {
            *outbox = outbox.push(Out::Done { n: i });
        }
    }

    /// From `Core` action `cases`.
    ///
    /// Reference: Raft §5.3.
    pub fn cases(&mut self, event: Ev) {
        match event {
            Ev::Tick => {
                self.bump();
                self.bump();
            }
            Ev::Put { v, .. } => {
                self.n = v;
            }
        }
    }

    /// From `Core` function `withBody`.
    pub fn with_body(self) -> u8 {
        let x: u8 = 1u8;
        x
    }
}
