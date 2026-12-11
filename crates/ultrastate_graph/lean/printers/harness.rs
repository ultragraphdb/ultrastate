// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The harness of the printers' checks: reads a generated module's cases,
//! written by `lake exe cases <core>`, runs each through the module's driver,
//! written by `lake exe cases --driver <core>`, and compares what the
//! generated Rust gives with what Lean gives. The cases' format is
//! documented in `UltrastateGraphTest/Printers/Cases.lean`.
//!
//! A case Lean faults on is counted by its fault, and its outcome not
//! compared, since the generated Rust equals `Core.eval` only where the
//! obligations (G3) hold; it is still run, and must not panic. Every case
//! runs with its panic caught, and a panic is a disagreement.

use std::collections::BTreeMap;
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::str::SplitAsciiWhitespace;

/// The input tokens of one case.
pub struct Toks<'a> {
    words: SplitAsciiWhitespace<'a>,
}

impl<'a> Toks<'a> {
    /// The tokens of `text`.
    pub fn new(text: &'a str) -> Self {
        Self {
            words: text.split_ascii_whitespace(),
        }
    }

    /// The next token as an integer of `T`; `None` if there is none, or it
    /// is no integer of `T`.
    pub fn int<T: TryFrom<i128>>(&mut self) -> Option<T> {
        T::try_from(self.words.next()?.parse::<i128>().ok()?).ok()
    }

    /// Whether every token has been read.
    pub fn done(&mut self) -> bool {
        self.words.next().is_none()
    }
}

/// A type read from and written as the cases' tokens.
pub trait Codec: Sized {
    /// The value the next tokens write; `None` if they write none.
    fn dec(t: &mut Toks<'_>) -> Option<Self>;
    /// Appends the value's tokens to `o`.
    fn enc(&self, o: &mut Vec<String>);
}

macro_rules! int_codec {
    ($($t:ty),*) => {$(
        impl Codec for $t {
            fn dec(t: &mut Toks<'_>) -> Option<Self> {
                t.int()
            }

            fn enc(&self, o: &mut Vec<String>) {
                o.push(self.to_string());
            }
        }
    )*};
}

int_codec!(u8, u16, u32, u64, i8, i16, i32, i64, usize);

impl Codec for bool {
    fn dec(t: &mut Toks<'_>) -> Option<Self> {
        match t.int::<u8>()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    fn enc(&self, o: &mut Vec<String>) {
        o.push(String::from(if *self { "1" } else { "0" }));
    }
}

/// A function without a result writes no token.
impl Codec for () {
    fn dec(_: &mut Toks<'_>) -> Option<Self> {
        Some(())
    }

    fn enc(&self, _: &mut Vec<String>) {}
}

impl<T: Codec> Codec for Option<T> {
    fn dec(t: &mut Toks<'_>) -> Option<Self> {
        match t.int::<u8>()? {
            0 => Some(None),
            1 => Some(Some(T::dec(t)?)),
            _ => None,
        }
    }

    fn enc(&self, o: &mut Vec<String>) {
        match self {
            None => o.push(String::from("0")),
            Some(v) => {
                o.push(String::from("1"));
                v.enc(o);
            }
        }
    }
}

impl<T: Codec, const N: usize> Codec for [T; N] {
    fn dec(t: &mut Toks<'_>) -> Option<Self> {
        let mut vs = Vec::with_capacity(N);
        for _ in 0..N {
            vs.push(T::dec(t)?);
        }
        vs.try_into().ok()
    }

    fn enc(&self, o: &mut Vec<String>) {
        for v in self {
            v.enc(o);
        }
    }
}

/// The tokens of a constructor's outcome: the value's, or `-` for `None`.
pub fn made<T: Codec>(v: Option<T>) -> Vec<String> {
    let mut o = Vec::new();
    match v {
        Some(v) => v.enc(&mut o),
        None => o.push(String::from("-")),
    }
    o
}

/// A generated module's constructors and functions, by their `Core` names,
/// and a machine's `start` and `dispatch`.
pub trait Driver {
    /// The module's state.
    type State: Codec + Copy;

    /// The outcome of the constructor of the domain or the record `name` of
    /// the next tokens; `None` if there is no such constructor, or the
    /// tokens are no arguments of it.
    fn construct(name: &str, t: &mut Toks<'_>) -> Option<Vec<String>>;

    /// Calls function `name` on `s` with the event and the arguments the
    /// next tokens write, and gives the outbox's tokens and the result's;
    /// `None` if there is no such function, or the tokens are no inputs of
    /// it.
    fn call(
        name: &str,
        s: &mut Self::State,
        t: &mut Toks<'_>,
    ) -> Option<(Vec<String>, Vec<String>)>;

    /// Starts the machine on `s`, and gives the configuration's tokens and
    /// the outbox's; `None` for a core's module.
    fn start(_s: &mut Self::State) -> Option<(Vec<String>, Vec<String>)> {
        None
    }

    /// Runs the event the next tokens write from the configuration the
    /// tokens before it write, on `s`, and gives the outcome's label, `-`
    /// for none, the configuration's tokens after and the outbox's; `None`
    /// for a core's module, or tokens that are no inputs of it.
    fn dispatch(
        _s: &mut Self::State,
        _t: &mut Toks<'_>,
    ) -> Option<(String, Vec<String>, Vec<String>)> {
        None
    }
}

/// The tokens of a value.
pub fn tokens<T: Codec>(v: &T) -> Vec<String> {
    let mut o = Vec::new();
    v.enc(&mut o);
    o
}

/// The state after a call written against the state before, as
/// `stateDiff` of `Cases.lean` writes it.
fn state_diff(before: &[String], after: &[String]) -> Vec<String> {
    if before == after {
        vec![String::from("~")]
    } else if before.len() == after.len() {
        let mut o = vec![String::from("*")];
        for (i, (b, a)) in before.iter().zip(after).enumerate() {
            if b != a {
                o.push(format!("{i}:{a}"));
            }
        }
        o
    } else {
        let mut o = vec![String::from("#")];
        o.extend(after.iter().cloned());
        o
    }
}

/// What the cases of a module came to.
#[derive(Default)]
struct Tally {
    /// Cases that agree, by kind.
    agree: BTreeMap<&'static str, usize>,
    /// Cases Lean faults on that ran without a panic, by the fault.
    faulted: BTreeMap<String, usize>,
    /// Cases that disagree, by kind and name.
    disagree: BTreeMap<String, usize>,
    /// The first disagreements, each with its line.
    shown: Vec<String>,
}

impl Tally {
    /// Records a disagreement of a case of `kind` and `name` on line `n`
    /// whose Rust gives `got`.
    fn disagree(&mut self, kind: &str, name: &str, n: usize, line: &str, got: &str) {
        *self.disagree.entry(format!("{kind} {name}")).or_default() += 1;
        if self.shown.len() < 10 {
            self.shown
                .push(format!("    line {n}: {line}\n      Rust: {got}"));
        }
    }

    /// Records a case of `kind` and `name` on line `n` whose Rust gives
    /// `got`, or panics with the message of `Err`, where Lean gives
    /// `expected`, or faults if `expected` is `! <fault>`.
    fn case(
        &mut self,
        kind: &'static str,
        name: &str,
        n: usize,
        line: &str,
        expected: &str,
        got: Result<Option<String>, String>,
    ) {
        match (got, expected.strip_prefix("! ")) {
            (Err(why), _) => self.disagree(kind, name, n, line, &format!("panicked: {why}")),
            (Ok(None), _) => {
                self.disagree(kind, name, n, line, "no outcome: inputs it cannot read");
            }
            (Ok(Some(_)), Some(fault)) => {
                *self.faulted.entry(format!("{kind} {fault}")).or_default() += 1;
            }
            (Ok(Some(got)), None) if got == expected => {
                *self.agree.entry(kind).or_default() += 1;
            }
            (Ok(Some(got)), None) => self.disagree(kind, name, n, line, &got),
        }
    }
}

/// What `f` gives, or the message it panics with.
fn guarded<T>(f: impl FnOnce() -> T) -> Result<T, String> {
    panic::catch_unwind(AssertUnwindSafe(f)).map_err(|e| {
        e.downcast_ref::<&str>()
            .map(|s| String::from(*s))
            .or_else(|| e.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| String::from("a panic without a message"))
    })
}

/// The state of number `id` in `pool`, and its tokens.
fn start_state<'p, S>(
    pool: &'p [Option<(S, Vec<String>)>],
    id: &str,
) -> Option<&'p (S, Vec<String>)> {
    id.parse::<usize>()
        .ok()
        .and_then(|k| pool.get(k))
        .and_then(Option::as_ref)
}

/// The tokens of `parts`, separated by `|`.
fn joined(parts: &[&[String]]) -> String {
    let mut o: Vec<&str> = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            o.push("|");
        }
        o.extend(part.iter().map(String::as_str));
    }
    o.join(" ")
}

/// Checks the module `core` against its cases, `<dir>/<core>.cases`;
/// prints what they came to, and every disagreement on standard error.
/// True if every case agrees, and none panics.
pub fn check<D: Driver>(core: &str, dir: &Path) -> bool {
    let path = dir.join(format!("{core}.cases"));
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("printers: {}: {e}", path.display());
            return false;
        }
    };
    // A panic is reported as its case's disagreement, not by the hook.
    panic::set_hook(Box::new(|_| {}));
    let mut pool: Vec<Option<(D::State, Vec<String>)>> = Vec::new();
    let mut tally = Tally::default();
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (given, expected) = line.split_once(" = ").unwrap_or((line, ""));
        let (kind, rest) = given.split_once(' ').unwrap_or((given, ""));
        match kind {
            "d" | "r" => {
                let (name, args) = rest.split_once(' ').unwrap_or((rest, ""));
                let got = guarded(|| {
                    let mut t = Toks::new(args);
                    D::construct(name, &mut t)
                        .filter(|_| t.done())
                        .map(|o| o.join(" "))
                });
                let kind = if kind == "d" { "domain" } else { "record" };
                tally.case(kind, name, n, line, expected, got);
            }
            "s" => {
                let state = guarded(|| {
                    let mut t = Toks::new(rest);
                    D::State::dec(&mut t).filter(|_| t.done())
                });
                let got = state
                    .as_ref()
                    .map(|s| s.as_ref().map(|s| tokens(s).join(" ")))
                    .map_err(Clone::clone);
                tally.case("state", "state", n, line, rest, got);
                pool.push(state.ok().flatten().map(|s| (s, tokens(&s))));
            }
            "f" => {
                let (name, args) = rest.split_once(' ').unwrap_or((rest, ""));
                let (id, args) = args.split_once(' ').unwrap_or((args, ""));
                let got = start_state(&pool, id).map_or(Ok(None), |(s, before)| {
                    guarded(|| {
                        let mut s = *s;
                        let mut t = Toks::new(args);
                        let (outbox, result) =
                            D::call(name, &mut s, &mut t).filter(|_| t.done())?;
                        let after = state_diff(before, &tokens(&s));
                        Some(joined(&[&after, &outbox, &result]))
                    })
                });
                tally.case("call", name, n, line, expected, got);
            }
            "b" => {
                let got = start_state(&pool, rest).map_or(Ok(None), |(s, before)| {
                    guarded(|| {
                        let mut s = *s;
                        let (config, outbox) = D::start(&mut s)?;
                        let after = state_diff(before, &tokens(&s));
                        Some(joined(&[&config, &after, &outbox]))
                    })
                });
                tally.case("start", "start", n, line, expected, got);
            }
            "m" => {
                let (id, args) = rest.split_once(' ').unwrap_or((rest, ""));
                let got = start_state(&pool, id).map_or(Ok(None), |(s, before)| {
                    guarded(|| {
                        let mut s = *s;
                        let mut t = Toks::new(args);
                        let (label, config, outbox) =
                            D::dispatch(&mut s, &mut t).filter(|_| t.done())?;
                        let after = state_diff(before, &tokens(&s));
                        Some(joined(&[&[label], &config, &after, &outbox]))
                    })
                });
                tally.case("dispatch", "dispatch", n, line, expected, got);
            }
            _ => tally.case("line", kind, n, line, "a case", Ok(None)),
        }
    }
    let _ = panic::take_hook();
    let agree = |k: &str| tally.agree.get(k).copied().unwrap_or(0);
    let faulted: usize = tally.faulted.values().sum();
    let faults: Vec<String> = tally
        .faulted
        .iter()
        .map(|(f, k)| format!("{f} {k}"))
        .collect();
    println!(
        "printers: {core}: {} domain, {} record, {} state, {} call, {} start and {} dispatch cases \
         agree with Lean; {faulted} cases Lean faults on ran without a panic ({})",
        agree("domain"),
        agree("record"),
        agree("state"),
        agree("call"),
        agree("start"),
        agree("dispatch"),
        if faults.is_empty() {
            String::from("none")
        } else {
            faults.join(", ")
        },
    );
    if tally.disagree.is_empty() {
        return true;
    }
    let total: usize = tally.disagree.values().sum();
    eprintln!("printers: {core}: {total} cases disagree with Lean, in:");
    for (what, k) in &tally.disagree {
        eprintln!("    {what}: {k}");
    }
    eprintln!("printers: {core}: the first of them, Lean's outcome after ` = `:");
    for s in &tally.shown {
        eprintln!("{s}");
    }
    false
}
