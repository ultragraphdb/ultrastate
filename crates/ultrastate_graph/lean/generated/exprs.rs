// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `Core` program `exprs`, printed by `lake exe emit exprs`: generated, not edited.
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

/// From `Core` domain `Wide`: the integers from 0 to 300.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Wide(u16);

impl Wide {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(300);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 301] = [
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
        Self(32),
        Self(33),
        Self(34),
        Self(35),
        Self(36),
        Self(37),
        Self(38),
        Self(39),
        Self(40),
        Self(41),
        Self(42),
        Self(43),
        Self(44),
        Self(45),
        Self(46),
        Self(47),
        Self(48),
        Self(49),
        Self(50),
        Self(51),
        Self(52),
        Self(53),
        Self(54),
        Self(55),
        Self(56),
        Self(57),
        Self(58),
        Self(59),
        Self(60),
        Self(61),
        Self(62),
        Self(63),
        Self(64),
        Self(65),
        Self(66),
        Self(67),
        Self(68),
        Self(69),
        Self(70),
        Self(71),
        Self(72),
        Self(73),
        Self(74),
        Self(75),
        Self(76),
        Self(77),
        Self(78),
        Self(79),
        Self(80),
        Self(81),
        Self(82),
        Self(83),
        Self(84),
        Self(85),
        Self(86),
        Self(87),
        Self(88),
        Self(89),
        Self(90),
        Self(91),
        Self(92),
        Self(93),
        Self(94),
        Self(95),
        Self(96),
        Self(97),
        Self(98),
        Self(99),
        Self(100),
        Self(101),
        Self(102),
        Self(103),
        Self(104),
        Self(105),
        Self(106),
        Self(107),
        Self(108),
        Self(109),
        Self(110),
        Self(111),
        Self(112),
        Self(113),
        Self(114),
        Self(115),
        Self(116),
        Self(117),
        Self(118),
        Self(119),
        Self(120),
        Self(121),
        Self(122),
        Self(123),
        Self(124),
        Self(125),
        Self(126),
        Self(127),
        Self(128),
        Self(129),
        Self(130),
        Self(131),
        Self(132),
        Self(133),
        Self(134),
        Self(135),
        Self(136),
        Self(137),
        Self(138),
        Self(139),
        Self(140),
        Self(141),
        Self(142),
        Self(143),
        Self(144),
        Self(145),
        Self(146),
        Self(147),
        Self(148),
        Self(149),
        Self(150),
        Self(151),
        Self(152),
        Self(153),
        Self(154),
        Self(155),
        Self(156),
        Self(157),
        Self(158),
        Self(159),
        Self(160),
        Self(161),
        Self(162),
        Self(163),
        Self(164),
        Self(165),
        Self(166),
        Self(167),
        Self(168),
        Self(169),
        Self(170),
        Self(171),
        Self(172),
        Self(173),
        Self(174),
        Self(175),
        Self(176),
        Self(177),
        Self(178),
        Self(179),
        Self(180),
        Self(181),
        Self(182),
        Self(183),
        Self(184),
        Self(185),
        Self(186),
        Self(187),
        Self(188),
        Self(189),
        Self(190),
        Self(191),
        Self(192),
        Self(193),
        Self(194),
        Self(195),
        Self(196),
        Self(197),
        Self(198),
        Self(199),
        Self(200),
        Self(201),
        Self(202),
        Self(203),
        Self(204),
        Self(205),
        Self(206),
        Self(207),
        Self(208),
        Self(209),
        Self(210),
        Self(211),
        Self(212),
        Self(213),
        Self(214),
        Self(215),
        Self(216),
        Self(217),
        Self(218),
        Self(219),
        Self(220),
        Self(221),
        Self(222),
        Self(223),
        Self(224),
        Self(225),
        Self(226),
        Self(227),
        Self(228),
        Self(229),
        Self(230),
        Self(231),
        Self(232),
        Self(233),
        Self(234),
        Self(235),
        Self(236),
        Self(237),
        Self(238),
        Self(239),
        Self(240),
        Self(241),
        Self(242),
        Self(243),
        Self(244),
        Self(245),
        Self(246),
        Self(247),
        Self(248),
        Self(249),
        Self(250),
        Self(251),
        Self(252),
        Self(253),
        Self(254),
        Self(255),
        Self(256),
        Self(257),
        Self(258),
        Self(259),
        Self(260),
        Self(261),
        Self(262),
        Self(263),
        Self(264),
        Self(265),
        Self(266),
        Self(267),
        Self(268),
        Self(269),
        Self(270),
        Self(271),
        Self(272),
        Self(273),
        Self(274),
        Self(275),
        Self(276),
        Self(277),
        Self(278),
        Self(279),
        Self(280),
        Self(281),
        Self(282),
        Self(283),
        Self(284),
        Self(285),
        Self(286),
        Self(287),
        Self(288),
        Self(289),
        Self(290),
        Self(291),
        Self(292),
        Self(293),
        Self(294),
        Self(295),
        Self(296),
        Self(297),
        Self(298),
        Self(299),
        Self(300),
    ];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u16) -> Option<Self> {
        if x <= 300 {
            Some(Self(x))
        } else {
            None
        }
    }

    /// The value, as its representation.
    pub const fn get(self) -> u16 {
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
    opt: Option<Small>,
    p: P,
    w: Wide,
}

impl S {
    /// A value of `S` of its fields; `None` if they do not satisfy its relation.
    pub fn new(
        n: Small,
        flags: [bool; 3],
        log: Seq4Small,
        opt: Option<Small>,
        p: P,
        w: Wide,
    ) -> Option<Self> {
        Some(Self {
            n,
            flags,
            log,
            opt,
            p,
            w,
        })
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

    /// Field `opt`.
    pub fn opt(self) -> Option<Small> {
        self.opt
    }

    /// Field `p`.
    pub fn p(self) -> P {
        self.p
    }

    /// Field `w`.
    pub fn w(self) -> Wide {
        self.w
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

impl Ev {
    const DEFAULT: Self = Self::Tick;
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

/// `Core`'s `Seq Ev 1`: at most 1 value of `Ev`, the slots at or past
/// its length holding `Ev::DEFAULT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq1Ev {
    items: [Ev; 1],
    len: Len1,
}

impl Seq1Ev {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [Ev::DEFAULT; 1],
        len: Len1::MIN,
    };

    /// How many values it holds.
    pub const fn length(self) -> u8 {
        self.len.get()
    }

    /// The value at `i`; `None` at or past its length.
    pub fn get(self, i: usize) -> Option<Ev> {
        if i < usize::from(self.len.get()) {
            self.items.get(i).copied()
        } else {
            None
        }
    }

    /// The last value; `None` if it is empty.
    pub fn last(self) -> Option<Ev> {
        self.get(usize::from(self.len.get()).wrapping_sub(1))
    }

    /// The sequence with `v` after its values; the same sequence if it is full.
    pub fn push(self, v: Ev) -> Self {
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
                *slot = Ev::DEFAULT;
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
    pub fn set(self, i: usize, v: Ev) -> Self {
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
pub type Outbox = Seq1Ev;

impl S {
    /// From `Core` function `num`.
    pub fn num(self) -> u8 {
        5u8
    }

    /// From `Core` function `negative`.
    pub fn negative(self) -> i8 {
        -5i8
    }

    /// From `Core` function `lean`.
    pub fn lean(self) -> u16 {
        300u16
    }

    /// From `Core` function `bools`.
    pub fn bools(self) -> bool {
        self.flags[0] && !self.flags[1]
    }

    /// From `Core` function `arith`.
    pub fn arith(self) -> u8 {
        1u8.wrapping_add(2u8.wrapping_mul(3u8)).wrapping_sub(
            8u8 / core::num::NonZeroU8::new(2u8).unwrap_or(core::num::NonZeroU8::MIN)
                % core::num::NonZeroU8::new(3u8).unwrap_or(core::num::NonZeroU8::MIN),
        )
    }

    /// From `Core` function `bits`.
    pub fn bits(self) -> u8 {
        1u8 | 2u8 ^ 3u8 & 4u8.wrapping_shl(1).wrapping_shr(2)
    }

    /// From `Core` function `logic`.
    pub fn logic(self) -> bool {
        self.n.get() < 2u8 && self.p.a.get() <= 3u8
            || self.p.b.get() == 3u8 && self.n.get() != 2u8
            || self.w.get() >= 4u16 && self.p.a.get() > 4u8
    }

    /// From `Core` function `paren`.
    pub fn paren(self) -> u8 {
        1u8.wrapping_add(2u8).wrapping_mul(3u8)
    }

    /// From `Core` function `path`.
    pub fn path(self) -> Small {
        self.p.a
    }

    /// From `Core` function `field`.
    pub fn field(self) -> Small {
        self.p.b
    }

    /// From `Core` function `index`.
    pub fn index(self) -> bool {
        self.flags[1]
    }

    /// From `Core` function `minMax`.
    pub fn min_max(self) -> u8 {
        self.n.get().min(3u8).max(self.p.a.get())
    }

    /// From `Core` function `seq`.
    pub fn seq(self) -> Seq4Small {
        self.log
            .push(Small(1u8))
            .take(3)
            .skip(1)
            .append(Seq4Small::EMPTY)
            .set(0, Small(2u8))
    }

    /// From `Core` function `last`.
    pub fn last(self) -> Small {
        self.log.last().unwrap_or(Small::MIN)
    }

    /// From `Core` function `len`.
    pub fn len(self) -> u8 {
        self.log.length()
    }

    /// From `Core` function `isEmpty`.
    pub fn is_empty(self) -> bool {
        self.log.length() == 0u8
    }

    /// From `Core` function `record`.
    pub fn record(self) -> Small {
        P {
            a: Small(1u8),
            b: Small(3u8),
        }
        .a
    }

    /// From `Core` function `put`.
    pub fn put(self) -> Ev {
        Ev::Put {
            v: Small(1u8),
            w: Small(2u8),
        }
    }

    /// From `Core` function `putNamed`.
    pub fn put_named(self) -> Ev {
        Ev::Put {
            v: Small(1u8),
            w: Small(2u8),
        }
    }

    /// From `Core` function `tick`.
    pub fn tick(self) -> Ev {
        Ev::Tick
    }

    /// From `Core` function `none`.
    pub fn none(self) -> Option<Small> {
        None
    }

    /// From `Core` function `some`.
    pub fn some(self) -> Option<u8> {
        Some(3u8)
    }

    /// From `Core` function `narrow`.
    pub fn narrow(self) -> Option<Small> {
        u8::try_from(self.w.get()).ok().and_then(Small::new)
    }

    /// From `Core` function `widen`.
    pub fn widen(self) -> u16 {
        u16::from(self.n.get())
    }

    /// From `Core` function `fill`.
    pub fn fill(self) -> [bool; 3] {
        [false; 3]
    }

    /// From `Core` function `ite`.
    pub fn ite(self) -> u8 {
        if self.n.get() == 0u8 {
            1u8
        } else {
            2u8
        }
    }

    /// From `Core` function `arg`.
    pub fn arg(self, x: Small, y: u8) -> u8 {
        x.get().wrapping_add(y)
    }

    /// From `Core` function `call`.
    pub fn call(self) -> u8 {
        self.arg(Small(2u8), 3u8)
    }

    /// From `Core` function `matchEv`.
    pub fn match_ev(self, event: Ev) -> u8 {
        match event {
            Ev::Tick => 0u8,
            Ev::Put { v, .. } => v.get().wrapping_add(0u8),
        }
    }

    /// From `Core` function `matchOpt`.
    pub fn match_opt(self) -> u8 {
        match self.opt {
            Some(x) => x.get().wrapping_add(1u8),
            None => 0u8,
        }
    }

    /// From `Core` function `matchPath`.
    pub fn match_path(self, event: Ev) -> u8 {
        match event {
            Ev::Put { v, w } => v.get().wrapping_add(w.get()),
            Ev::Tick => 2u8,
        }
    }
}
