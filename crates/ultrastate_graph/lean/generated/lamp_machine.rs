// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `Core` program `lamp_machine`, printed by `lake exe emit lamp_machine`: generated, not edited.
//!
//! A domain is a newtype of the narrowest Rust integer that holds it, a record a struct of
//! private fields without its ghost fields, an enumeration an enum with named fields, and
//! each `Seq T N` a struct of `[T; N]` and a length. Every operation is printed in a form
//! that cannot panic, and equals `Core.eval`'s operation whenever the program's obligations
//! (G3) hold.
//!
//! Then chart `Light`: its `GRAPH`, as `ultrastate_graph` builds it, its `COVER`,
//! its leaves, and its configuration, whose `dispatch` is the chart's flat dispatch (G4)
//! as one `match` on the leaf and the event.

#![forbid(unsafe_code)]

/// From `Core` domain `Code`: the integers from 0 to 7.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Code(u8);

impl Code {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(7);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 8] = [
        Self(0),
        Self(1),
        Self(2),
        Self(3),
        Self(4),
        Self(5),
        Self(6),
        Self(7),
    ];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 7 {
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

/// From `Core` record `S`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct S {
    log: Seq4Code,
}

impl S {
    /// A value of `S` of its fields; `None` if they do not satisfy its relation.
    pub fn new(log: Seq4Code) -> Option<Self> {
        Some(Self { log })
    }

    /// Field `log`.
    pub fn log(self) -> Seq4Code {
        self.log
    }
}

/// From `Core` enumeration `Ev`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ev {
    /// Variant `Switch`.
    Switch,
    /// Variant `Turn`.
    Turn,
    /// Variant `Tap`.
    Tap,
}

/// From `Core` enumeration `Out`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Out {
    /// Variant `Dark`.
    Dark,
}

impl Out {
    const DEFAULT: Self = Self::Dark;
}

/// `Core`'s `Seq Code 4`: at most 4 values of `Code`, the slots at or past
/// its length holding `Code::MIN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq4Code {
    items: [Code; 4],
    len: Len4,
}

impl Seq4Code {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [Code::MIN; 4],
        len: Len4::MIN,
    };

    /// How many values it holds.
    pub const fn length(self) -> u8 {
        self.len.get()
    }

    /// The value at `i`; `None` at or past its length.
    pub fn get(self, i: usize) -> Option<Code> {
        if i < usize::from(self.len.get()) {
            self.items.get(i).copied()
        } else {
            None
        }
    }

    /// The last value; `None` if it is empty.
    pub fn last(self) -> Option<Code> {
        self.get(usize::from(self.len.get()).wrapping_sub(1))
    }

    /// The sequence with `v` after its values; the same sequence if it is full.
    pub fn push(self, v: Code) -> Self {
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
                *slot = Code::MIN;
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
    pub fn set(self, i: usize, v: Code) -> Self {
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
    /// From `Core` action `lit`.
    pub fn lit(&mut self) {
        self.log = self.log.push(Code(1u8));
    }

    /// From `Core` action `dark`.
    pub fn dark(&mut self, outbox: &mut Outbox) {
        self.log = self.log.push(Code(2u8));
        *outbox = outbox.push(Out::Dark);
    }

    /// From `Core` action `dimmed`.
    pub fn dimmed(&mut self) {
        self.log = self.log.push(Code(3u8));
    }

    /// From `Core` action `full`.
    pub fn full(&mut self) {
        self.log = self.log.push(Code(4u8));
    }
}

/// The rows of the chart's graph.
pub const ROWS: usize = 15;

/// The chart's states.
pub const STATES: usize = 4;

/// The chart's signals: the variants of the event.
pub const SIGNALS: usize = 3;

/// The names of the signals, by index.
const SIGNAL_NAMES: [&str; SIGNALS] = ["Switch", "Turn", "Tap"];

/// The name of the signal of index `index`, or empty.
fn signal_name(index: usize) -> &'static str {
    SIGNAL_NAMES.get(index).copied().unwrap_or("")
}

/// Chart `Light` as data: its rows in the order `statechart!` builds them, every
/// name resolved, the notation's rules kept. A `Tran` is the index of its row.
pub const GRAPH: ultrastate_graph::Graph<ROWS> = ultrastate_graph::Graph::new()
    .top("off", "")
    .place("off", "")
    .on(&["Switch"], ultrastate_graph::Outcome::History, "on", "")
    .place("on", "")
    .edge(ultrastate_graph::Kind::Entry, "lit")
    .edge(ultrastate_graph::Kind::Exit, "dark")
    .begin("dim", "")
    .recall(ultrastate_graph::Memory::Shallow, "bright")
    .on(&["Switch"], ultrastate_graph::Outcome::Target, "off", "")
    .place("dim", "on")
    .edge(ultrastate_graph::Kind::Entry, "dimmed")
    .on(&["Turn"], ultrastate_graph::Outcome::Target, "bright", "")
    .place("bright", "on")
    .edge(ultrastate_graph::Kind::Entry, "full")
    .on(
        &["Turn", "Tap"],
        ultrastate_graph::Outcome::Target,
        "dim",
        "",
    )
    .checked();

/// What a run took of the chart: every state entered, every outcome taken, every
/// signal no state handled. Counted only with `ultrastate_graph`'s feature `cover`,
/// and not under `--cfg ultrastate_explore`.
pub static COVER: ultrastate_graph::Cover<ROWS, { STATES * SIGNALS }> =
    ultrastate_graph::Cover::new(signal_name);

pub use ultrastate_graph::Tran;

/// No state handled the signal of index `signal` in the leaf of number `leaf`: counted,
/// and no outcome.
fn missed(leaf: u8, signal: usize) -> Option<Tran> {
    COVER.miss(leaf, signal, SIGNALS);
    None
}

/// The leaves of chart `Light`, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Leaf {
    /// State `off`.
    Off,
    /// State `dim`.
    Dim,
    /// State `bright`.
    Bright,
}

impl Leaf {
    /// The state's name in chart `Light`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Dim => "dim",
            Self::Bright => "bright",
        }
    }
}

/// What state `on` remembers: the direct substate last entered (shallow history).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OnMemory {
    /// State `dim`.
    Dim,
    /// State `bright`.
    Bright,
}

impl OnMemory {
    /// The state's name in chart `Light`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Dim => "dim",
            Self::Bright => "bright",
        }
    }
}

/// The configuration of chart `Light`: the current leaf, and what each state with
/// history remembers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Light {
    leaf: Leaf,
    on_memory: Option<OnMemory>,
}

impl Light {
    /// The current leaf.
    #[must_use]
    pub const fn leaf(self) -> Leaf {
        self.leaf
    }

    /// What state `on` remembers, or none.
    #[must_use]
    pub const fn on_memory(self) -> Option<OnMemory> {
        self.on_memory
    }

    /// Starts chart `Light` on `state`: its initial transition's action, its target
    /// entered from the outermost state down, then initial transitions down to a leaf.
    /// The outputs of its actions go to `outbox`.
    pub fn start(_state: &mut S, _outbox: &mut Outbox) -> Self {
        COVER.hit(0);
        COVER.hit(1);
        Self {
            leaf: Leaf::Off,
            on_memory: None,
        }
    }

    /// Runs one event to completion on `state`: the outcome that ended it, as its row in
    /// `GRAPH`, or none if no state handled its signal. The outputs of its actions go
    /// to `outbox`.
    pub fn dispatch(&mut self, state: &mut S, event: Ev, outbox: &mut Outbox) -> Option<Tran> {
        match (self.leaf, event) {
            (Leaf::Off, Ev::Switch) => {
                COVER.hit(2);
                COVER.hit(3);
                state.lit();
                match self.on_memory {
                    Some(OnMemory::Dim) => {
                        COVER.hit(9);
                        state.dimmed();
                        self.on_memory = Some(OnMemory::Dim);
                        self.leaf = Leaf::Dim;
                    }
                    Some(OnMemory::Bright) => {
                        COVER.hit(12);
                        state.full();
                        self.on_memory = Some(OnMemory::Bright);
                        self.leaf = Leaf::Bright;
                    }
                    None => {
                        COVER.hit(7);
                        COVER.hit(12);
                        state.full();
                        self.on_memory = Some(OnMemory::Bright);
                        self.leaf = Leaf::Bright;
                    }
                }
                Some(Tran::at(2))
            }
            (Leaf::Off, Ev::Turn) => missed(0, 1),
            (Leaf::Off, Ev::Tap) => missed(0, 2),
            (Leaf::Dim, Ev::Switch) => {
                COVER.hit(8);
                state.dark(outbox);
                COVER.hit(1);
                self.leaf = Leaf::Off;
                Some(Tran::at(8))
            }
            (Leaf::Dim, Ev::Turn) => {
                COVER.hit(11);
                COVER.hit(12);
                state.full();
                self.on_memory = Some(OnMemory::Bright);
                self.leaf = Leaf::Bright;
                Some(Tran::at(11))
            }
            (Leaf::Dim, Ev::Tap) => missed(2, 2),
            (Leaf::Bright, Ev::Switch) => {
                COVER.hit(8);
                state.dark(outbox);
                COVER.hit(1);
                self.leaf = Leaf::Off;
                Some(Tran::at(8))
            }
            (Leaf::Bright, Ev::Turn) => {
                COVER.hit(14);
                COVER.hit(9);
                state.dimmed();
                self.on_memory = Some(OnMemory::Dim);
                self.leaf = Leaf::Dim;
                Some(Tran::at(14))
            }
            (Leaf::Bright, Ev::Tap) => {
                COVER.hit(14);
                COVER.hit(9);
                state.dimmed();
                self.on_memory = Some(OnMemory::Dim);
                self.leaf = Leaf::Dim;
                Some(Tran::at(14))
            }
        }
    }
}
