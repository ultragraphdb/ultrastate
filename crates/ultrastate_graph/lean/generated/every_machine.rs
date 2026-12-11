// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `Core` program `every_machine`, printed by `lake exe emit every_machine`: generated, not edited.
//!
//! A domain is a newtype of the narrowest Rust integer that holds it, a record a struct of
//! private fields without its ghost fields, an enumeration an enum with named fields, and
//! each `Seq T N` a struct of `[T; N]` and a length. Every operation is printed in a form
//! that cannot panic, and equals `Core.eval`'s operation whenever the program's obligations
//! (G3) hold.
//!
//! Then chart `Every`: its `GRAPH`, as `ultrastate_graph` builds it, its `COVER`,
//! its leaves, and its configuration, whose `dispatch` is the chart's flat dispatch (G4)
//! as one `match` on the leaf and the event.

#![forbid(unsafe_code)]

/// From `Core` domain `Code`: the integers from 0 to 31.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Code(u8);

impl Code {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(31);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 32] = [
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
        Self(11),
        Self(12),
        Self(13),
        Self(14),
        Self(15),
        Self(16),
        Self(17),
        Self(18),
        Self(19),
        Self(20),
        Self(21),
        Self(22),
        Self(23),
        Self(24),
        Self(25),
        Self(26),
        Self(27),
        Self(28),
        Self(29),
        Self(30),
        Self(31),
    ];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 31 {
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

/// The length of a `Core` sequence of capacity 16: the integers from 0 to 16.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Len16(u8);

impl Len16 {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(16);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 17] = [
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
        Self(11),
        Self(12),
        Self(13),
        Self(14),
        Self(15),
        Self(16),
    ];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 16 {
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

/// From `Core` record `S`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct S {
    log: Seq16Code,
    flag: bool,
}

impl S {
    /// A value of `S` of its fields; `None` if they do not satisfy its relation.
    pub fn new(log: Seq16Code, flag: bool) -> Option<Self> {
        Some(Self { log, flag })
    }

    /// Field `log`.
    pub fn log(self) -> Seq16Code {
        self.log
    }

    /// Field `flag`.
    pub fn flag(self) -> bool {
        self.flag
    }
}

/// From `Core` enumeration `Ev`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ev {
    /// Variant `A`.
    A,
    /// Variant `B`.
    B,
    /// Variant `C`.
    C,
    /// Variant `D`.
    D,
    /// Variant `E`.
    E,
    /// Variant `F`.
    F,
    /// Variant `G`.
    G,
    /// Variant `H`.
    H,
    /// Variant `I`.
    I,
    /// Variant `J`.
    J,
    /// Variant `K`.
    K,
    /// Variant `L`.
    L,
}

/// From `Core` enumeration `Out`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Out {
    /// Variant `First`.
    First,
    /// Variant `Acted`.
    Acted,
}

impl Out {
    const DEFAULT: Self = Self::First;
}

/// `Core`'s `Seq Code 16`: at most 16 values of `Code`, the slots at or past
/// its length holding `Code::MIN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq16Code {
    items: [Code; 16],
    len: Len16,
}

impl Seq16Code {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [Code::MIN; 16],
        len: Len16::MIN,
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
            s.len = Len16(s.len.get().wrapping_add(1));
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
            s.len = Len16(u8::try_from(k).unwrap_or(u8::MAX));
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
        s.len = Len16(u8::try_from(n.wrapping_sub(k)).unwrap_or(u8::MAX));
        s
    }

    /// The sequence with the values of `t` after its own; the same sequence if they do not fit.
    pub fn append(self, t: Self) -> Self {
        let mut s = self;
        let n = usize::from(s.len.get());
        let m = usize::from(t.len.get());
        if n.saturating_add(m) <= 16 {
            for (slot, v) in s.items.iter_mut().skip(n).zip(t.items.iter().take(m)) {
                *slot = *v;
            }
            s.len = Len16(s.len.get().wrapping_add(t.len.get()));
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

/// `Core`'s `Seq Out 2`: at most 2 values of `Out`, the slots at or past
/// its length holding `Out::DEFAULT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq2Out {
    items: [Out; 2],
    len: Len2,
}

impl Seq2Out {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [Out::DEFAULT; 2],
        len: Len2::MIN,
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
            s.len = Len2(s.len.get().wrapping_add(1));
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

/// The outbox: the outputs one step emits, at most 2.
pub type Outbox = Seq2Out;

impl S {
    /// From `Core` action `begin`.
    pub fn begin(&mut self) {
        self.log = self.log.push(Code(1u8));
    }

    /// From `Core` action `s_in`.
    pub fn s_in(&mut self) {
        self.log = self.log.push(Code(2u8));
    }

    /// From `Core` action `s_out`.
    pub fn s_out(&mut self) {
        self.log = self.log.push(Code(3u8));
    }

    /// From `Core` action `s_init`.
    pub fn s_init(&mut self) {
        self.log = self.log.push(Code(4u8));
    }

    /// From `Core` action `s1_in`.
    pub fn s1_in(&mut self) {
        self.log = self.log.push(Code(5u8));
    }

    /// From `Core` action `s1_out`.
    pub fn s1_out(&mut self) {
        self.log = self.log.push(Code(6u8));
    }

    /// From `Core` action `s11_in`.
    pub fn s11_in(&mut self) {
        self.log = self.log.push(Code(7u8));
    }

    /// From `Core` action `s11_out`.
    pub fn s11_out(&mut self) {
        self.log = self.log.push(Code(8u8));
    }

    /// From `Core` action `s12_in`.
    pub fn s12_in(&mut self) {
        self.log = self.log.push(Code(9u8));
    }

    /// From `Core` action `s12_out`.
    pub fn s12_out(&mut self) {
        self.log = self.log.push(Code(10u8));
    }

    /// From `Core` action `s2_in`.
    pub fn s2_in(&mut self) {
        self.log = self.log.push(Code(11u8));
    }

    /// From `Core` action `s2_out`.
    pub fn s2_out(&mut self) {
        self.log = self.log.push(Code(12u8));
    }

    /// From `Core` action `s21_in`.
    pub fn s21_in(&mut self) {
        self.log = self.log.push(Code(13u8));
    }

    /// From `Core` action `s21_out`.
    pub fn s21_out(&mut self) {
        self.log = self.log.push(Code(14u8));
    }

    /// From `Core` action `t_in`.
    pub fn t_in(&mut self) {
        self.log = self.log.push(Code(15u8));
    }

    /// From `Core` action `t_out`.
    pub fn t_out(&mut self) {
        self.log = self.log.push(Code(16u8));
    }

    /// From `Core` action `act`.
    pub fn act(&mut self, outbox: &mut Outbox) {
        self.log = self.log.push(Code(17u8));
        *outbox = outbox.push(Out::Acted);
    }

    /// From `Core` action `first`.
    pub fn first(&mut self, outbox: &mut Outbox) {
        self.log = self.log.push(Code(18u8));
        self.flag = !self.flag;
        *outbox = outbox.push(Out::First);
    }

    /// From `Core` function `holds`.
    pub fn holds(self) -> bool {
        self.flag
    }

    /// From `Core` function `never`.
    pub fn never(self) -> bool {
        false
    }
}

/// The rows of the chart's graph.
pub const ROWS: usize = 54;

/// The chart's states.
pub const STATES: usize = 7;

/// The chart's signals: the variants of the event.
pub const SIGNALS: usize = 12;

/// The names of the signals, by index.
const SIGNAL_NAMES: [&str; SIGNALS] = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"];

/// The name of the signal of index `index`, or empty.
fn signal_name(index: usize) -> &'static str {
    SIGNAL_NAMES.get(index).copied().unwrap_or("")
}

/// Chart `Every` as data: its rows in the order `statechart!` builds them, every
/// name resolved, the notation's rules kept. A `Tran` is the index of its row.
pub const GRAPH: ultrastate_graph::Graph<ROWS> = ultrastate_graph::Graph::new()
    .top("s", "begin")
    .place("s", "")
    .edge(ultrastate_graph::Kind::Entry, "s_in")
    .edge(ultrastate_graph::Kind::Exit, "s_out")
    .begin("s11", "s_init")
    .recall(ultrastate_graph::Memory::Deep, "s21")
    .on(&["E"], ultrastate_graph::Outcome::Target, "t", "act")
    .on(&["K"], ultrastate_graph::Outcome::Internal, "", "act")
    .place("s1", "s")
    .edge(ultrastate_graph::Kind::Entry, "s1_in")
    .edge(ultrastate_graph::Kind::Exit, "s1_out")
    .begin("s11", "")
    .recall(ultrastate_graph::Memory::Shallow, "s12")
    .on(&["A"], ultrastate_graph::Outcome::Target, "s1", "act")
    .on(&["B"], ultrastate_graph::Outcome::Target, "s12", "act")
    .on(&["C"], ultrastate_graph::Outcome::Target, "s", "act")
    .on(&["D"], ultrastate_graph::Outcome::Target, "s21", "act")
    .place("s11", "s1")
    .edge(ultrastate_graph::Kind::Entry, "s11_in")
    .edge(ultrastate_graph::Kind::Exit, "s11_out")
    .on(&["F"], ultrastate_graph::Outcome::Choice, "", "first")
    .branch("never", ultrastate_graph::Outcome::Target, "t", "", 1)
    .branch("holds", ultrastate_graph::Outcome::Choice, "", "", 1)
    .branch("never", ultrastate_graph::Outcome::Internal, "", "", 2)
    .branch("else", ultrastate_graph::Outcome::Target, "s12", "act", 2)
    .branch("else", ultrastate_graph::Outcome::Internal, "", "", 1)
    .on(&["G"], ultrastate_graph::Outcome::Internal, "", "")
    .on(&["H"], ultrastate_graph::Outcome::Choice, "", "")
    .branch("never", ultrastate_graph::Outcome::Pass, "", "", 1)
    .branch("holds", ultrastate_graph::Outcome::Internal, "", "act", 1)
    .branch("else", ultrastate_graph::Outcome::Pass, "", "", 1)
    .place("s12", "s1")
    .edge(ultrastate_graph::Kind::Entry, "s12_in")
    .edge(ultrastate_graph::Kind::Exit, "s12_out")
    .on(&["I"], ultrastate_graph::Outcome::Target, "s11", "")
    .on(&["L"], ultrastate_graph::Outcome::History, "s1", "act")
    .place("s2", "s")
    .edge(ultrastate_graph::Kind::Entry, "s2_in")
    .edge(ultrastate_graph::Kind::Exit, "s2_out")
    .begin("s21", "")
    .place("s21", "s2")
    .edge(ultrastate_graph::Kind::Entry, "s21_in")
    .edge(ultrastate_graph::Kind::Exit, "s21_out")
    .on(&["F"], ultrastate_graph::Outcome::Internal, "", "act")
    .on(&["L"], ultrastate_graph::Outcome::History, "s", "act")
    .place("t", "")
    .edge(ultrastate_graph::Kind::Entry, "t_in")
    .edge(ultrastate_graph::Kind::Exit, "t_out")
    .on(&["I"], ultrastate_graph::Outcome::History, "s1", "")
    .on(&["J"], ultrastate_graph::Outcome::History, "s", "act")
    .on(&["A", "B"], ultrastate_graph::Outcome::Choice, "", "")
    .branch("holds", ultrastate_graph::Outcome::Internal, "", "act", 1)
    .branch("else", ultrastate_graph::Outcome::Internal, "", "", 1)
    .on(&["C", "D"], ultrastate_graph::Outcome::Internal, "", "act")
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

/// The leaves of chart `Every`, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Leaf {
    /// State `s11`.
    S11,
    /// State `s12`.
    S12,
    /// State `s21`.
    S21,
    /// State `t`.
    T,
}

impl Leaf {
    /// The state's name in chart `Every`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::S11 => "s11",
            Self::S12 => "s12",
            Self::S21 => "s21",
            Self::T => "t",
        }
    }
}

/// What state `s` remembers: the leaf below it last entered (deep history).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SMemory {
    /// State `s11`.
    S11,
    /// State `s12`.
    S12,
    /// State `s21`.
    S21,
}

impl SMemory {
    /// The state's name in chart `Every`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::S11 => "s11",
            Self::S12 => "s12",
            Self::S21 => "s21",
        }
    }
}

/// What state `s1` remembers: the direct substate last entered (shallow history).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum S1Memory {
    /// State `s11`.
    S11,
    /// State `s12`.
    S12,
}

impl S1Memory {
    /// The state's name in chart `Every`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::S11 => "s11",
            Self::S12 => "s12",
        }
    }
}

/// The configuration of chart `Every`: the current leaf, and what each state with
/// history remembers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Every {
    leaf: Leaf,
    s_memory: Option<SMemory>,
    s1_memory: Option<S1Memory>,
}

impl Every {
    /// The current leaf.
    #[must_use]
    pub const fn leaf(self) -> Leaf {
        self.leaf
    }

    /// What state `s` remembers, or none.
    #[must_use]
    pub const fn s_memory(self) -> Option<SMemory> {
        self.s_memory
    }

    /// What state `s1` remembers, or none.
    #[must_use]
    pub const fn s1_memory(self) -> Option<S1Memory> {
        self.s1_memory
    }

    /// Starts chart `Every` on `state`: its initial transition's action, its target
    /// entered from the outermost state down, then initial transitions down to a leaf.
    /// The outputs of its actions go to `outbox`.
    pub fn start(state: &mut S, _outbox: &mut Outbox) -> Self {
        COVER.hit(0);
        state.begin();
        COVER.hit(1);
        state.s_in();
        COVER.hit(4);
        state.s_init();
        COVER.hit(8);
        state.s1_in();
        COVER.hit(17);
        state.s11_in();
        Self {
            leaf: Leaf::S11,
            s_memory: Some(SMemory::S11),
            s1_memory: Some(S1Memory::S11),
        }
    }

    /// Runs one event to completion on `state`: the outcome that ended it, as its row in
    /// `GRAPH`, or none if no state handled its signal. The outputs of its actions go
    /// to `outbox`.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each leaf and signal of the chart"
    )]
    pub fn dispatch(&mut self, state: &mut S, event: Ev, outbox: &mut Outbox) -> Option<Tran> {
        match (self.leaf, event) {
            (Leaf::S11, Ev::A) => {
                COVER.hit(13);
                state.s11_out();
                state.s1_out();
                state.act(outbox);
                COVER.hit(8);
                state.s1_in();
                COVER.hit(11);
                COVER.hit(17);
                state.s11_in();
                self.s1_memory = Some(S1Memory::S11);
                self.s_memory = Some(SMemory::S11);
                self.leaf = Leaf::S11;
                Some(Tran::at(13))
            }
            (Leaf::S11, Ev::B) => {
                COVER.hit(14);
                state.s11_out();
                state.act(outbox);
                COVER.hit(31);
                state.s12_in();
                self.s1_memory = Some(S1Memory::S12);
                self.s_memory = Some(SMemory::S12);
                self.leaf = Leaf::S12;
                Some(Tran::at(14))
            }
            (Leaf::S11, Ev::C) => {
                COVER.hit(15);
                state.s11_out();
                state.s1_out();
                state.act(outbox);
                COVER.hit(4);
                state.s_init();
                COVER.hit(8);
                state.s1_in();
                COVER.hit(17);
                state.s11_in();
                self.s1_memory = Some(S1Memory::S11);
                self.s_memory = Some(SMemory::S11);
                self.leaf = Leaf::S11;
                Some(Tran::at(15))
            }
            (Leaf::S11, Ev::D) => {
                COVER.hit(16);
                state.s11_out();
                state.s1_out();
                state.act(outbox);
                COVER.hit(36);
                state.s2_in();
                COVER.hit(40);
                state.s21_in();
                self.s_memory = Some(SMemory::S21);
                self.leaf = Leaf::S21;
                Some(Tran::at(16))
            }
            (Leaf::S11, Ev::E) => {
                COVER.hit(6);
                state.s11_out();
                state.s1_out();
                state.s_out();
                state.act(outbox);
                COVER.hit(45);
                state.t_in();
                self.leaf = Leaf::T;
                Some(Tran::at(6))
            }
            (Leaf::S11, Ev::F) => {
                state.first(outbox);
                if state.never() {
                    COVER.hit(21);
                    state.s11_out();
                    state.s1_out();
                    state.s_out();
                    COVER.hit(45);
                    state.t_in();
                    self.leaf = Leaf::T;
                    Some(Tran::at(21))
                } else if state.holds() {
                    if state.never() {
                        COVER.hit(23);
                        Some(Tran::at(23))
                    } else {
                        COVER.hit(24);
                        state.s11_out();
                        state.act(outbox);
                        COVER.hit(31);
                        state.s12_in();
                        self.s1_memory = Some(S1Memory::S12);
                        self.s_memory = Some(SMemory::S12);
                        self.leaf = Leaf::S12;
                        Some(Tran::at(24))
                    }
                } else {
                    COVER.hit(25);
                    Some(Tran::at(25))
                }
            }
            (Leaf::S11, Ev::G) => {
                COVER.hit(26);
                Some(Tran::at(26))
            }
            (Leaf::S11, Ev::H) => {
                if state.never() {
                    COVER.hit(28);
                    missed(2, 7)
                } else if state.holds() {
                    COVER.hit(29);
                    state.act(outbox);
                    Some(Tran::at(29))
                } else {
                    COVER.hit(30);
                    missed(2, 7)
                }
            }
            (Leaf::S11, Ev::I) => missed(2, 8),
            (Leaf::S11, Ev::J) => missed(2, 9),
            (Leaf::S11, Ev::K) => {
                COVER.hit(7);
                state.act(outbox);
                Some(Tran::at(7))
            }
            (Leaf::S11, Ev::L) => missed(2, 11),
            (Leaf::S12, Ev::A) => {
                COVER.hit(13);
                state.s12_out();
                state.s1_out();
                state.act(outbox);
                COVER.hit(8);
                state.s1_in();
                COVER.hit(11);
                COVER.hit(17);
                state.s11_in();
                self.s1_memory = Some(S1Memory::S11);
                self.s_memory = Some(SMemory::S11);
                self.leaf = Leaf::S11;
                Some(Tran::at(13))
            }
            (Leaf::S12, Ev::B) => {
                COVER.hit(14);
                state.s12_out();
                state.act(outbox);
                COVER.hit(31);
                state.s12_in();
                self.s1_memory = Some(S1Memory::S12);
                self.s_memory = Some(SMemory::S12);
                self.leaf = Leaf::S12;
                Some(Tran::at(14))
            }
            (Leaf::S12, Ev::C) => {
                COVER.hit(15);
                state.s12_out();
                state.s1_out();
                state.act(outbox);
                COVER.hit(4);
                state.s_init();
                COVER.hit(8);
                state.s1_in();
                COVER.hit(17);
                state.s11_in();
                self.s1_memory = Some(S1Memory::S11);
                self.s_memory = Some(SMemory::S11);
                self.leaf = Leaf::S11;
                Some(Tran::at(15))
            }
            (Leaf::S12, Ev::D) => {
                COVER.hit(16);
                state.s12_out();
                state.s1_out();
                state.act(outbox);
                COVER.hit(36);
                state.s2_in();
                COVER.hit(40);
                state.s21_in();
                self.s_memory = Some(SMemory::S21);
                self.leaf = Leaf::S21;
                Some(Tran::at(16))
            }
            (Leaf::S12, Ev::E) => {
                COVER.hit(6);
                state.s12_out();
                state.s1_out();
                state.s_out();
                state.act(outbox);
                COVER.hit(45);
                state.t_in();
                self.leaf = Leaf::T;
                Some(Tran::at(6))
            }
            (Leaf::S12, Ev::F) => missed(3, 5),
            (Leaf::S12, Ev::G) => missed(3, 6),
            (Leaf::S12, Ev::H) => missed(3, 7),
            (Leaf::S12, Ev::I) => {
                COVER.hit(34);
                state.s12_out();
                COVER.hit(17);
                state.s11_in();
                self.s1_memory = Some(S1Memory::S11);
                self.s_memory = Some(SMemory::S11);
                self.leaf = Leaf::S11;
                Some(Tran::at(34))
            }
            (Leaf::S12, Ev::J) => missed(3, 9),
            (Leaf::S12, Ev::K) => {
                COVER.hit(7);
                state.act(outbox);
                Some(Tran::at(7))
            }
            (Leaf::S12, Ev::L) => {
                COVER.hit(35);
                state.s12_out();
                state.act(outbox);
                match self.s1_memory {
                    Some(S1Memory::S11) => {
                        COVER.hit(17);
                        state.s11_in();
                        self.s1_memory = Some(S1Memory::S11);
                        self.s_memory = Some(SMemory::S11);
                        self.leaf = Leaf::S11;
                    }
                    Some(S1Memory::S12) => {
                        COVER.hit(31);
                        state.s12_in();
                        self.s1_memory = Some(S1Memory::S12);
                        self.s_memory = Some(SMemory::S12);
                        self.leaf = Leaf::S12;
                    }
                    None => {
                        COVER.hit(12);
                        COVER.hit(31);
                        state.s12_in();
                        self.s1_memory = Some(S1Memory::S12);
                        self.s_memory = Some(SMemory::S12);
                        self.leaf = Leaf::S12;
                    }
                }
                Some(Tran::at(35))
            }
            (Leaf::S21, Ev::A) => missed(5, 0),
            (Leaf::S21, Ev::B) => missed(5, 1),
            (Leaf::S21, Ev::C) => missed(5, 2),
            (Leaf::S21, Ev::D) => missed(5, 3),
            (Leaf::S21, Ev::E) => {
                COVER.hit(6);
                state.s21_out();
                state.s2_out();
                state.s_out();
                state.act(outbox);
                COVER.hit(45);
                state.t_in();
                self.leaf = Leaf::T;
                Some(Tran::at(6))
            }
            (Leaf::S21, Ev::F) => {
                COVER.hit(43);
                state.act(outbox);
                Some(Tran::at(43))
            }
            (Leaf::S21, Ev::G) => missed(5, 6),
            (Leaf::S21, Ev::H) => missed(5, 7),
            (Leaf::S21, Ev::I) => missed(5, 8),
            (Leaf::S21, Ev::J) => missed(5, 9),
            (Leaf::S21, Ev::K) => {
                COVER.hit(7);
                state.act(outbox);
                Some(Tran::at(7))
            }
            (Leaf::S21, Ev::L) => {
                COVER.hit(44);
                state.s21_out();
                state.s2_out();
                state.act(outbox);
                match self.s_memory {
                    Some(SMemory::S11) => {
                        COVER.hit(8);
                        state.s1_in();
                        COVER.hit(17);
                        state.s11_in();
                        self.s1_memory = Some(S1Memory::S11);
                        self.s_memory = Some(SMemory::S11);
                        self.leaf = Leaf::S11;
                    }
                    Some(SMemory::S12) => {
                        COVER.hit(8);
                        state.s1_in();
                        COVER.hit(31);
                        state.s12_in();
                        self.s1_memory = Some(S1Memory::S12);
                        self.s_memory = Some(SMemory::S12);
                        self.leaf = Leaf::S12;
                    }
                    Some(SMemory::S21) => {
                        COVER.hit(36);
                        state.s2_in();
                        COVER.hit(40);
                        state.s21_in();
                        self.s_memory = Some(SMemory::S21);
                        self.leaf = Leaf::S21;
                    }
                    None => {
                        COVER.hit(5);
                        COVER.hit(36);
                        state.s2_in();
                        COVER.hit(40);
                        state.s21_in();
                        self.s_memory = Some(SMemory::S21);
                        self.leaf = Leaf::S21;
                    }
                }
                Some(Tran::at(44))
            }
            (Leaf::T, Ev::A) => {
                if state.holds() {
                    COVER.hit(51);
                    state.act(outbox);
                    Some(Tran::at(51))
                } else {
                    COVER.hit(52);
                    Some(Tran::at(52))
                }
            }
            (Leaf::T, Ev::B) => {
                if state.holds() {
                    COVER.hit(51);
                    state.act(outbox);
                    Some(Tran::at(51))
                } else {
                    COVER.hit(52);
                    Some(Tran::at(52))
                }
            }
            (Leaf::T, Ev::C) => {
                COVER.hit(53);
                state.act(outbox);
                Some(Tran::at(53))
            }
            (Leaf::T, Ev::D) => {
                COVER.hit(53);
                state.act(outbox);
                Some(Tran::at(53))
            }
            (Leaf::T, Ev::E) => missed(6, 4),
            (Leaf::T, Ev::F) => missed(6, 5),
            (Leaf::T, Ev::G) => missed(6, 6),
            (Leaf::T, Ev::H) => missed(6, 7),
            (Leaf::T, Ev::I) => {
                COVER.hit(48);
                state.t_out();
                COVER.hit(1);
                state.s_in();
                COVER.hit(8);
                state.s1_in();
                match self.s1_memory {
                    Some(S1Memory::S11) => {
                        COVER.hit(17);
                        state.s11_in();
                        self.s1_memory = Some(S1Memory::S11);
                        self.s_memory = Some(SMemory::S11);
                        self.leaf = Leaf::S11;
                    }
                    Some(S1Memory::S12) => {
                        COVER.hit(31);
                        state.s12_in();
                        self.s1_memory = Some(S1Memory::S12);
                        self.s_memory = Some(SMemory::S12);
                        self.leaf = Leaf::S12;
                    }
                    None => {
                        COVER.hit(12);
                        COVER.hit(31);
                        state.s12_in();
                        self.s1_memory = Some(S1Memory::S12);
                        self.s_memory = Some(SMemory::S12);
                        self.leaf = Leaf::S12;
                    }
                }
                Some(Tran::at(48))
            }
            (Leaf::T, Ev::J) => {
                COVER.hit(49);
                state.t_out();
                state.act(outbox);
                COVER.hit(1);
                state.s_in();
                match self.s_memory {
                    Some(SMemory::S11) => {
                        COVER.hit(8);
                        state.s1_in();
                        COVER.hit(17);
                        state.s11_in();
                        self.s1_memory = Some(S1Memory::S11);
                        self.s_memory = Some(SMemory::S11);
                        self.leaf = Leaf::S11;
                    }
                    Some(SMemory::S12) => {
                        COVER.hit(8);
                        state.s1_in();
                        COVER.hit(31);
                        state.s12_in();
                        self.s1_memory = Some(S1Memory::S12);
                        self.s_memory = Some(SMemory::S12);
                        self.leaf = Leaf::S12;
                    }
                    Some(SMemory::S21) => {
                        COVER.hit(36);
                        state.s2_in();
                        COVER.hit(40);
                        state.s21_in();
                        self.s_memory = Some(SMemory::S21);
                        self.leaf = Leaf::S21;
                    }
                    None => {
                        COVER.hit(5);
                        COVER.hit(36);
                        state.s2_in();
                        COVER.hit(40);
                        state.s21_in();
                        self.s_memory = Some(SMemory::S21);
                        self.leaf = Leaf::S21;
                    }
                }
                Some(Tran::at(49))
            }
            (Leaf::T, Ev::K) => missed(6, 10),
            (Leaf::T, Ev::L) => missed(6, 11),
        }
    }
}
