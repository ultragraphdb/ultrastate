-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Module
import UltrastateGraphTest.Emit.Registry

/-! Tests of the printer: each construct's printed Rust, and the module's
properties over every core of the registry. -/

namespace UltrastateGraphTest.Emit.EmitTest

open UltrastateGraph.Core
open UltrastateGraph.Emit
open UltrastateGraphTest.Emit.Registry

def exprs : Prog := UltrastateGraphTest.Core.NotationTest.exprs
def stmts : Prog := UltrastateGraphTest.Core.NotationTest.stmts
def cons : Prog := UltrastateGraphTest.Utils.Constructs.prog
def counter : Prog := UltrastateGraphTest.Utils.Counter.prog
def history : Prog := UltrastateGraphTest.Utils.History.prog

/-- The result of the function `f` of `p`, printed. -/
def result (p : Prog) (f : String) : String :=
  match (p.fn? f).bind (·.result), fnCtxOf p f with
  | some (_, e), .ok c => match pe c e with
    | .ok o => o.1
    | .error m => s!"refused: {m}"
  | _, _ => "no such result"

/-- The function `f` of `p`, its ghost updates erased, printed without
indentation. -/
def fnOf (p : Prog) (f : String) : String :=
  let q := p.erase
  match q.fn? f with
  | some g => match fnText q (q.fns.takeWhile (·.name != f)) g "" with
    | .ok ls => "\n".intercalate ls
    | .error m => s!"refused: {m}"
  | none => "no such function"

/-- Lines of text. -/
def lines (ls : List String) : String := "\n".intercalate ls

/-- Whether `s` contains `part`. -/
def has (s part : String) : Bool := (s.splitOn part).length > 1

/-! ### Constants, variables, the state and the event -/

#guard result exprs "num" == "5u8"
#guard result exprs "neg" == "-5i8"
#guard result exprs "bools" == "true && !false"
#guard result exprs "arg" == "x.get().wrapping_add(y)"
#guard result exprs "matchEv" ==
  "match event { Ev::Tick => 0u8, Ev::Put { v, .. } => v.get().wrapping_add(0u8) }"

/-! ### Operators -/

-- `+ - *` wrapping; `/` and `%` by a `NonZero` divisor; precedence kept.
#guard result exprs "arith" == "1u8.wrapping_add(2u8.wrapping_mul(3u8)).wrapping_sub(8u8 / " ++
  "core::num::NonZeroU8::new(2u8).unwrap_or(core::num::NonZeroU8::MIN) % " ++
  "core::num::NonZeroU8::new(3u8).unwrap_or(core::num::NonZeroU8::MIN))"
#guard result exprs "paren" == "1u8.wrapping_add(2u8).wrapping_mul(3u8)"
-- `& ^ |` plain, in Rust's precedence; shifts wrapping, a constant amount as it is.
#guard result exprs "bits" == "1u8 | 2u8 ^ 3u8 & 4u8.wrapping_shl(1).wrapping_shr(2)"
-- A shift by a domain's value: its representation, as a `u32`.
#guard result cons "shift" == "1u8.wrapping_shl(u32::from(k.get())).wrapping_shr(1)"
-- A divisor of a domain.
#guard result cons "quot" == "self.n.get() / core::num::NonZeroU8::new(k.get())" ++
  ".unwrap_or(core::num::NonZeroU8::MIN) % core::num::NonZeroU8::new(k.get()).unwrap_or(core::num::NonZeroU8::MIN)"
#guard result exprs "logic" == "1u8 < 2u8 && 2u8 <= 3u8 || 3u8 == 3u8 && 1u8 != 2u8 || 4u8 >= 4u8 && 5u8 > 4u8"
#guard result exprs "minMax" == "self.n.get().min(3u8).max(1u8)"
-- Records compare by their derived order; a negated comparison is the opposite one.
#guard result cons "order" == "x < y && x != y"
#guard result cons "sign" == "k.get() >= 0i8"
#guard result exprs "ite" == "if self.n.get() == 0u8 { 1u8 } else { 2u8 }"
-- A struct literal in a condition, in parentheses.
#guard result cons "exterior" == "if (P { a: Small(1u8), b: Small(2u8) }.a.get() == 1u8) { 3u8 } else { 4u8 }"

/-! ### Fields, indexes and sequences -/

#guard result exprs "path" == "self.p.a"
#guard result exprs "index" == "self.flags[1]"
#guard result cons "sum" == "b.xs[0].wrapping_add(b.xs[39])"
#guard result cons "longAt" ==
  "self.long.get(usize::from(i.get())).unwrap_or(0u64).wrapping_add(u64::from(self.long.length()))"
#guard result exprs "seq" ==
  "self.log.push(Small(1u8)).take(3).skip(1).append(Seq4Small::EMPTY).set(0, Small(2u8))"
#guard result exprs "last" == "self.log.last().unwrap_or(Small::MIN)"
#guard result cons "lastArr" == "self.arr[2]"
#guard result exprs "len" == "self.log.length()"
#guard result cons "arrSet" == "{ let mut a_ = self.arr; a_[usize::from(i.get())] = Small(4u8); a_ }"
#guard result exprs "fill" == "[false; 3]"

/-! ### Construction and conversion -/

#guard result exprs "record" == "P { a: Small(1u8), b: Small(3u8) }.a"
#guard result exprs "put" == "Ev::Put { v: Small(1u8), w: Small(2u8) }"
#guard result exprs "tick" == "Ev::Tick"
#guard result exprs "none" == "None"
#guard result exprs "some" == "Some(3u8)"
#guard result exprs "widen" == "u16::from(self.n.get())"
#guard result cons "same" == "self.n.get()"
-- Narrowing to a narrower, a wider and the same representation.
#guard result exprs "narrow" == "u8::try_from(self.w.get()).ok().and_then(Small::new)"
#guard result cons "within" == "Wide::new(u16::from(x))"
#guard result exprs "call" == "self.arg(Small(2u8), 3u8)"
#guard result cons "copy" == "*self"
-- A `match` on an option; `_` as the variants no arm before matches.
#guard result exprs "matchOpt" == "match self.opt { Some(x) => x.get().wrapping_add(1u8), None => 0u8 }"
#guard result exprs "matchPath" ==
  "match event { Ev::Put { v, w } => v.get().wrapping_add(w.get()), Ev::Tick => 2u8 }"

/-! ### Statements and functions -/

-- `let`, `mut` only if assigned, a local never read with a leading `_`;
-- assignments to fields, an array's and a sequence's element.
#guard fnOf stmts "locals" == lines [
  "/// From `Core` action `locals`.",
  "pub fn locals(&mut self, k: Small) {",
  "    let a: u8 = 1u8;",
  "    let mut _b: u8 = 2u8;",
  "    _b = a;",
  "    self.n = k;",
  "    self.p.a = k;",
  "    self.p.b = k;",
  "    self.flags[0] = true;",
  "    self.log.items[0] = k;",
  "}"]
-- `if`, `if`/`else`, `else if`; calls of actions.
#guard fnOf stmts "branches" == lines [
  "/// From `Core` action `branches`.",
  "pub fn branches(&mut self) {",
  "    if self.n.get() == 0u8 {",
  "        self.bump();",
  "    }",
  "    if self.n.get() == 1u8 {",
  "        self.bump();",
  "    } else {",
  "        self.bump();",
  "        self.bump();",
  "    }",
  "    if self.n.get() == 2u8 {",
  "        self.bump();",
  "    } else if self.n.get() == 3u8 {",
  "        self.bump();",
  "    }",
  "}"]
-- Nested `if`s without `else` joined by `&&`.
#guard has (fnOf cons "nested") "if self.n.get() > 0u8 && self.n.get() < 5u8 && self.n.get() != 3u8 {"
-- `for` over a domain's values; `emit` into the outbox, which the action takes.
#guard fnOf stmts "loop" == lines [
  "/// From `Core` action `loop`.",
  "pub fn r#loop(&mut self, outbox: &mut Outbox) {",
  "    for i in Small::VALUES {",
  "        *outbox = outbox.push(Out::Done { n: i });",
  "    }",
  "}"]
-- A `match` statement; its reference; the event taken; `_` matching nothing new left out.
#guard fnOf stmts "cases" == lines [
  "/// From `Core` action `cases`.",
  "///",
  "/// Reference: Raft §5.3.",
  "pub fn cases(&mut self, event: Ev) {",
  "    match event {",
  "        Ev::Tick => {",
  "            self.bump();",
  "            self.bump();",
  "        }",
  "        Ev::Put { v, .. } => {",
  "            self.n = v;",
  "        }",
  "    }",
  "}"]
-- A result: the function's last line.
#guard fnOf stmts "withBody" == lines [
  "/// From `Core` function `withBody`.",
  "pub fn with_body(self) -> u8 {",
  "    let x: u8 = 1u8;",
  "    x",
  "}"]
-- An action's result discarded by a typed `let _`; the whole state assigned.
#guard has (fnOf cons "callBump") "    let _: u8 = self.bump();"
#guard has (fnOf cons "whole") "    *self = self.copy();"
-- A state, an event and a parameter larger than 256 bytes, by reference;
-- an unused parameter with a leading `_`.
#guard has (fnOf cons "load") "pub fn load(&mut self, event: &Ev, outbox: &mut Outbox) {"
#guard has (fnOf cons "load") "    match *event {"
#guard has (fnOf cons "load") "        Ev::Tick | Ev::Put { .. } => {"
#guard has (fnOf cons "sum") "pub fn sum(&self, b: &Big) -> u64 {"
#guard has (fnOf cons "unused") "pub fn unused(&self, _k: Small) -> u8 {"
-- A ghost update erased.
#guard fnOf history "add" == lines [
  "/// From `Core` action `add`.",
  "pub fn add(&mut self, outbox: &mut Outbox, v: Small) {",
  "    self.n = v;",
  "    *outbox = outbox.push(Out::Sum { n: self.n });",
  "}"]
-- Whether a function takes the event and the outbox.
#guard [takesEvent counter "count", takesEvent counter "handle"] == [false, true]
#guard [takesOutbox counter "tick", takesOutbox counter "vote", takesOutbox counter "handle"] ==
  [false, true, true]

/-! ### Declarations -/

/-- The declaration printed by `f`, or the refusal. -/
def decl (r : M (List String)) : String :=
  match r with
  | .ok ls => lines ls
  | .error m => s!"refused: {m}"

-- A domain: its bounds as a range, its predicate in `i128`.
#guard has (decl (domainText ((cons.domain? "Few").getD default) "From `Core` domain `Few`"))
  "if (-4..=4).contains(&x) && (i128::from(x) != 0 && i128::from(x) % 3 != 0) {"
#guard has (decl (domainText ((cons.domain? "Odd").getD default) "d"))
  "pub const VALUES: [Self; 4] = [\n        Self(1), Self(3), Self(5), Self(7),\n    ];"
#guard has (decl (domainText ((counter.domain? "Small").getD default) "d")) "if x <= 9 {"
#guard has (decl (domainText { name := "All", lo := 0, hi := 255 } "d")) "        Some(Self(x))\n    }"
#guard has (decl (domainText { name := "None", lo := 1, hi := 1, pred := .cmp .eq (.var "x") (.lit 0) } "d"))
  "refused: domain `None`: no value"
-- A record: private fields, its relation in `new`, getters; `Ord` for integers only.
#guard has (decl (recordText cons ((cons.record? "P").getD default) false))
  "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub struct P {\n    a: Small,\n    b: Small,\n}"
#guard has (decl (recordText cons ((cons.record? "P").getD default) false))
  "if i128::from(a.get()) <= i128::from(b.get()) {"
#guard has (decl (recordText cons ((cons.record? "S").getD default) false))
  "Some(Self { n, p, big: *big, log, arr, f, long: *long })"
#guard has (decl (recordText cons ((cons.record? "S").getD default) false)) "pub fn long(&self) -> Seq40U64 {"
-- A ghost field is not printed.
#guard has (decl (recordText history ((history.record? "S").getD default) false)) "pub struct S {\n    n: Small,\n}"
-- An enumeration, its `DEFAULT` the first variant; a large variant expected.
#guard has (decl (enumText counter ((counter.enum? "Out").getD default) true))
  "pub enum Out {\n    /// Variant `Quorum`.\n    Quorum,"
#guard has (decl (enumText counter ((counter.enum? "Out").getD default) true)) "const DEFAULT: Self = Self::Quorum;"
#guard has (decl (enumText cons ((cons.enum? "Ev").getD default) false)) "#[expect(clippy::large_enum_variant"
#guard !has (decl (enumText counter ((counter.enum? "Ev").getD default) false)) "large_enum_variant"
-- A bounded sequence: an array and a length domain; large ones by reference.
#guard has (lines (seqText counter (.dom "Small") 2)) "pub struct Seq2Small {\n    items: [Small; 2],\n    len: Len2,\n}"
#guard has (lines (seqText cons (.int .u64) 40)) "pub fn push(&self, v: u64) -> Self {\n        let mut s = *self;"

/-! ### The module -/

/-- Why the printer refused, if it did. -/
def refusal (m : M String) : Option String :=
  match m with
  | .ok _ => none
  | .error why => some why

/-- The module of every core of the registry. -/
def modules : List (String × M String) := cores.map fun (n, p) => (n, moduleText n p)

-- Every core prints, twice to the same bytes.
#guard modules.all fun (_, m) => m.isOk
#guard cores.all fun (n, p) => (moduleText n p).toOption == (moduleText n p).toOption
-- No `unsafe`, no allocation, no panicking construct.
#guard modules.all fun (_, m) => match m with
  | .ok t => ["unsafe", "unwrap()", ".expect(", "panic!", "unreachable!", "Vec", "String", "Box"].all
      (!has t ·)
  | .error _ => false
-- The outbox; the license.
#guard modules.all fun (_, m) => match m with
  | .ok t => has t "pub type Outbox = " && t.startsWith "// Copyright (c) 2026. Marvin Hansen."
  | .error _ => false
-- A program `Core.check` refuses, and one whose names clash, are refused.
#guard (moduleText "bad" { counter with state := "T" }).toOption.isNone
#guard refusal (moduleText "clash" { counter with fns := counter.fns ++ [{ name := "lo", result := some (.bool, .bool true) }] })
  == some "two methods of the state printed as `lo`"
#guard refusal (moduleText "reserved" { counter with fns := counter.fns ++
    [{ name := "f", params := [("event", .bool)], result := some (.bool, .var "event") }] })
  == some "function `f`: the local `event` takes a name the printer reserves"

end UltrastateGraphTest.Emit.EmitTest
