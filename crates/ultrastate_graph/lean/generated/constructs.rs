// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The `Core` program `constructs`, printed by `lake exe emit constructs`: generated, not edited.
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

/// From `Core` domain `Odd`: the integers from 1 to 7 for which `x % 2 == 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Odd(u8);

impl Odd {
    /// The least value of the domain.
    pub const MIN: Self = Self(1);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(7);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 4] = [Self(1), Self(3), Self(5), Self(7)];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if (1..=7).contains(&x) && i128::from(x) % 2 == 1 {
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

/// From `Core` domain `Few`: the integers from -4 to 4 for which `x != 0 && x % 3 != 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Few(i8);

impl Few {
    /// The least value of the domain.
    pub const MIN: Self = Self(-4);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(4);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 6] = [Self(-4), Self(-2), Self(-1), Self(1), Self(2), Self(4)];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: i8) -> Option<Self> {
        if (-4..=4).contains(&x) && (i128::from(x) != 0 && i128::from(x) % 3 != 0) {
            Some(Self(x))
        } else {
            None
        }
    }

    /// The value, as its representation.
    pub const fn get(self) -> i8 {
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

/// From `Core` domain `Idx`: the integers from 0 to 39.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Idx(u8);

impl Idx {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(39);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 40] = [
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
    ];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 39 {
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

/// The length of a `Core` sequence of capacity 40: the integers from 0 to 40.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct Len40(u8);

impl Len40 {
    /// The least value of the domain.
    pub const MIN: Self = Self(0);
    /// The greatest value of the domain.
    pub const MAX: Self = Self(40);
    /// The values of the domain, in order.
    pub const VALUES: [Self; 41] = [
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
    ];

    /// `x` as a value of the domain; `None` if it lies outside.
    pub fn new(x: u8) -> Option<Self> {
        if x <= 40 {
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

/// From `Core` record `P`: its fields satisfy `a <= b`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]
pub struct P {
    a: Small,
    b: Small,
}

impl P {
    /// A value of `P` of its fields; `None` if they do not satisfy its relation.
    pub fn new(a: Small, b: Small) -> Option<Self> {
        if i128::from(a.get()) <= i128::from(b.get()) {
            Some(Self { a, b })
        } else {
            None
        }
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

/// From `Core` record `Big`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Big {
    xs: [u64; 40],
}

impl Big {
    /// A value of `Big` of its fields; `None` if they do not satisfy its relation.
    pub fn new(xs: &[u64; 40]) -> Option<Self> {
        Some(Self { xs: *xs })
    }

    /// Field `xs`.
    pub fn xs(&self) -> [u64; 40] {
        self.xs
    }
}

/// From `Core` record `S`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct S {
    n: Small,
    p: P,
    big: Big,
    log: Seq4Small,
    arr: [Small; 3],
    f: Few,
    long: Seq40U64,
}

impl S {
    /// A value of `S` of its fields; `None` if they do not satisfy its relation.
    pub fn new(
        n: Small,
        p: P,
        big: &Big,
        log: Seq4Small,
        arr: [Small; 3],
        f: Few,
        long: &Seq40U64,
    ) -> Option<Self> {
        Some(Self {
            n,
            p,
            big: *big,
            log,
            arr,
            f,
            long: *long,
        })
    }

    /// Field `n`.
    pub fn n(&self) -> Small {
        self.n
    }

    /// Field `p`.
    pub fn p(&self) -> P {
        self.p
    }

    /// Field `big`.
    pub fn big(&self) -> Big {
        self.big
    }

    /// Field `log`.
    pub fn log(&self) -> Seq4Small {
        self.log
    }

    /// Field `arr`.
    pub fn arr(&self) -> [Small; 3] {
        self.arr
    }

    /// Field `f`.
    pub fn f(&self) -> Few {
        self.f
    }

    /// Field `long`.
    pub fn long(&self) -> Seq40U64 {
        self.long
    }
}

/// From `Core` enumeration `Ev`.
#[expect(
    clippy::large_enum_variant,
    reason = "the module allocates nothing, so every variant is inline"
)]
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
    /// Variant `Load`.
    Load {
        /// Field `b`.
        b: Big,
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

/// `Core`'s `Seq u64 40`: at most 40 values of `u64`, the slots at or past
/// its length holding `0u64`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Seq40U64 {
    items: [u64; 40],
    len: Len40,
}

impl Seq40U64 {
    /// The empty sequence.
    pub const EMPTY: Self = Self {
        items: [0u64; 40],
        len: Len40::MIN,
    };

    /// How many values it holds.
    pub const fn length(&self) -> u8 {
        self.len.get()
    }

    /// The value at `i`; `None` at or past its length.
    pub fn get(&self, i: usize) -> Option<u64> {
        if i < usize::from(self.len.get()) {
            self.items.get(i).copied()
        } else {
            None
        }
    }

    /// The last value; `None` if it is empty.
    pub fn last(&self) -> Option<u64> {
        self.get(usize::from(self.len.get()).wrapping_sub(1))
    }

    /// The sequence with `v` after its values; the same sequence if it is full.
    pub fn push(&self, v: u64) -> Self {
        let mut s = *self;
        if let Some(slot) = s.items.get_mut(usize::from(s.len.get())) {
            *slot = v;
            s.len = Len40(s.len.get().wrapping_add(1));
        }
        s
    }

    /// The sequence of its first `k` values; the same sequence if `k` is past its length.
    pub fn take(&self, k: usize) -> Self {
        let mut s = *self;
        if k <= usize::from(s.len.get()) {
            for slot in s.items.iter_mut().skip(k) {
                *slot = 0u64;
            }
            s.len = Len40(u8::try_from(k).unwrap_or(u8::MAX));
        }
        s
    }

    /// The sequence without its first `k` values; the same sequence if `k` is past its length.
    pub fn skip(&self, k: usize) -> Self {
        let n = usize::from(self.len.get());
        if k > n {
            return *self;
        }
        let mut s = Self::EMPTY;
        for (slot, v) in s.items.iter_mut().zip(self.items.iter().take(n).skip(k)) {
            *slot = *v;
        }
        s.len = Len40(u8::try_from(n.wrapping_sub(k)).unwrap_or(u8::MAX));
        s
    }

    /// The sequence with the values of `t` after its own; the same sequence if they do not fit.
    pub fn append(&self, t: &Self) -> Self {
        let mut s = *self;
        let n = usize::from(s.len.get());
        let m = usize::from(t.len.get());
        if n.saturating_add(m) <= 40 {
            for (slot, v) in s.items.iter_mut().skip(n).zip(t.items.iter().take(m)) {
                *slot = *v;
            }
            s.len = Len40(s.len.get().wrapping_add(t.len.get()));
        }
        s
    }

    /// The sequence with the value at `i` replaced by `v`; the same sequence at or past its length.
    pub fn set(&self, i: usize, v: u64) -> Self {
        let mut s = *self;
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
    /// From `Core` function `order`.
    pub fn order(&self, x: P, y: P) -> bool {
        x < y && x != y
    }

    /// From `Core` function `sum`.
    pub fn sum(&self, b: &Big) -> u64 {
        b.xs[0].wrapping_add(b.xs[39])
    }

    /// From `Core` function `shift`.
    pub fn shift(&self, k: Small) -> u8 {
        1u8.wrapping_shl(u32::from(k.get())).wrapping_shr(1)
    }

    /// From `Core` function `quot`.
    pub fn quot(&self, k: Odd) -> u8 {
        self.n.get() / core::num::NonZeroU8::new(k.get()).unwrap_or(core::num::NonZeroU8::MIN)
            % core::num::NonZeroU8::new(k.get()).unwrap_or(core::num::NonZeroU8::MIN)
    }

    /// From `Core` function `sign`.
    pub fn sign(&self, k: Few) -> bool {
        k.get() >= 0i8
    }

    /// From `Core` function `arrSet`.
    pub fn arr_set(&self, i: Idx) -> [Small; 3] {
        {
            let (mut a_, i_, v_) = (self.arr, usize::from(i.get()), Small(4u8));
            if let Some(x_) = a_.get_mut(i_) {
                *x_ = v_;
            }
            a_
        }
    }

    /// From `Core` function `lastArr`.
    pub fn last_arr(&self) -> Small {
        self.arr[2]
    }

    /// From `Core` function `same`.
    pub fn same(&self) -> u8 {
        self.n.get()
    }

    /// From `Core` function `within`.
    pub fn within(&self, x: u8) -> Option<Wide> {
        Wide::new(u16::from(x))
    }

    /// From `Core` function `exterior`.
    pub fn exterior(&self) -> u8 {
        if (P {
            a: Small(1u8),
            b: Small(2u8),
        }
        .a
        .get()
            == 1u8)
        {
            3u8
        } else {
            4u8
        }
    }

    /// From `Core` function `unused`.
    pub fn unused(&self, _k: Small) -> u8 {
        0u8
    }

    /// From `Core` function `longAt`.
    pub fn long_at(&self, i: Idx) -> u64 {
        self.long
            .get(usize::from(i.get()))
            .unwrap_or(0u64)
            .wrapping_add(u64::from(self.long.length()))
    }

    /// From `Core` action `nested`.
    pub fn nested(&mut self) {
        if self.n.get() > 0u8 && self.n.get() < 5u8 && self.n.get() != 3u8 {
            self.n = Small(0u8);
        }
        if self.n.get() == 0u8 {
            let t: Small = Small(2u8);
            self.n = t;
        }
    }

    /// From `Core` action `bump`.
    pub fn bump(&mut self) -> u8 {
        self.n = Small(self.n.get().wrapping_add(1u8));
        1u8
    }

    /// From `Core` action `callBump`.
    pub fn call_bump(&mut self) {
        let _: u8 = self.bump();
    }

    /// From `Core` action `place`.
    pub fn place(&mut self, i: Idx) {
        {
            let (v_, i0_) = (5u64, usize::from(i.get()));
            if let Some(slot0_) = self.long.items.get_mut(i0_) {
                *slot0_ = v_;
            }
        }
        self.log.items[0] = Small(3u8);
    }

    /// From `Core` function `copy`.
    pub fn copy(&self) -> S {
        *self
    }

    /// From `Core` action `whole`.
    pub fn whole(&mut self) {
        *self = self.copy();
    }

    /// From `Core` action `load`.
    pub fn load(&mut self, event: &Ev, outbox: &mut Outbox) {
        match *event {
            Ev::Load { b } => {
                self.big = b;
            }
            Ev::Tick | Ev::Put { .. } => {
                *outbox = outbox.push(Out::Done { n: self.n });
            }
        }
    }
}
