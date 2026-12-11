// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `Core` program `counter`, printed by `lake exe emit counter`: generated, not edited.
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

/// From `Core` domain `Node`: the integers from 0 to 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Node(u8);

impl Node {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(2);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 3] = [Self(0), Self(1), Self(2)];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 2 {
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

/// The length of a `Core` sequence of capacity 2: the integers from 0 to 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Len2(u8);

impl Len2 {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(2);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 3] = [Self(0), Self(1), Self(2)];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 2 {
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct S {
    n: Small,
    votes: [bool; 3],
    log: Seq2Small,
    lo: Small,
    hi: Small,
}

impl S {
    /// A value of `S` of its fields; `None` if they do not satisfy its relation.
    pub fn new(n: Small, votes: [bool; 3], log: Seq2Small, lo: Small, hi: Small) -> Option<Self> {
        if i128::from(lo.get()) <= i128::from(hi.get()) {
            Some(Self {
                n,
                votes,
                log,
                lo,
                hi,
            })
        } else {
            None
        }
    }

    /// Field `n`.
    pub fn n(self) -> Small {
        self.n
    }

    /// Field `votes`.
    pub fn votes(self) -> [bool; 3] {
        self.votes
    }

    /// Field `log`.
    pub fn log(self) -> Seq2Small {
        self.log
    }

    /// Field `lo`.
    pub fn lo(self) -> Small {
        self.lo
    }

    /// Field `hi`.
    pub fn hi(self) -> Small {
        self.hi
    }
}

/// From `Core` enumeration `Ev`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ev {
    /// Variant `Tick`.
    Tick,
    /// Variant `Vote`.
    Vote {
        /// Field `who`.
        who: Node,
    },
    /// Variant `Add`.
    Add {
        /// Field `v`.
        v: Small,
    },
}

/// From `Core` enumeration `Out`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Out {
    /// Variant `Quorum`.
    Quorum,
    /// Variant `Done`.
    Done {
        /// Field `n`.
        n: Small,
    },
}

impl Out {
    const DEFAULT: Self = Self::Quorum;
}

/// `Core`'s `Seq Small 2`: at most 2 values of `Small`, the slots at or past
/// its length holding `Small::MIN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq2Small {
    items: [Small; 2],
    len: Len2,
}

impl Seq2Small {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [Small::MIN; 2],
        len: Len2::MIN,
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
            s.len = Len2(s.len.get().wrapping_add(1));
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
            s.len = Len2(u8::try_from(k).unwrap_or(u8::MAX));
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
        s.len = Len2(u8::try_from(n.wrapping_sub(k)).unwrap_or(u8::MAX));
        s
    }

    /// The sequence with the values of `t` after its own; the same sequence if they do not fit.
    pub fn append(self, t: Self) -> Self {
        let mut s = self;
        let n = usize::from(s.len.get());
        let m = usize::from(t.len.get());
        if n.saturating_add(m) <= 2 {
            for (slot, v) in s.items.iter_mut().skip(n).zip(t.items.iter().take(m)) {
                *slot = *v;
            }
            s.len = Len2(s.len.get().wrapping_add(t.len.get()));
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
    /// From `Core` function `count`.
    pub fn count(self) -> u8 {
        let mut c: u8 = 0u8;
        for i in Node::VALUES {
            if self
                .votes
                .get(usize::from(i.get()))
                .copied()
                .unwrap_or(false)
            {
                c = c.wrapping_add(1u8);
            }
        }
        c
    }

    /// From `Core` action `tick`.
    pub fn tick(&mut self) {
        self.n = Small(self.n.get().wrapping_add(1u8));
    }

    /// From `Core` action `vote`.
    pub fn vote(&mut self, outbox: &mut Outbox, who: Node) {
        {
            let (v_, i0_) = (true, usize::from(who.get()));
            if let Some(slot0_) = self.votes.get_mut(i0_) {
                *slot0_ = v_;
            }
        }
        if self.count() >= 2u8 {
            *outbox = outbox.push(Out::Quorum);
        }
    }

    /// From `Core` action `add`.
    pub fn add(&mut self, v: Small) {
        self.log = self.log.push(v);
    }

    /// From `Core` action `raise`.
    pub fn raise(&mut self) {
        self.lo = Small(5u8);
        self.hi = Small(7u8);
    }

    /// From `Core` action `raiseLo`.
    pub fn raise_lo(&mut self) {
        self.lo = Small(5u8);
    }

    /// From `Core` function `firstIsOne`.
    pub fn first_is_one(self) -> bool {
        self.log.length() > 0u8 && self.log.get(0).unwrap_or(Small::MIN).get() == 1u8
    }

    /// From `Core` action `handle`.
    pub fn handle(&mut self, event: Ev, outbox: &mut Outbox) {
        match event {
            Ev::Tick => {
                self.tick();
            }
            Ev::Vote { who } => {
                self.vote(outbox, who);
            }
            Ev::Add { v } => {
                self.add(v);
            }
        }
    }
}
