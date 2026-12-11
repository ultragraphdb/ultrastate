-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Module
import UltrastateGraph.Emit.Trace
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

/-- Element assignments whose values and indexes read the place they
write. -/
def assigns : Prog := core! {
  domain Small := 0 ..= 9
  domain Idx := 0 ..= 2
  record R { a : Small, b : Small }
  record S { arr : [Small; 3], log : Seq Small 3, m : [[Small; 3]; 3], rs : [R; 3] }
  enum Ev { Tick }
  enum Out { Done }
  state S
  event Ev
  output Out
  outbox 1
  reads first() -> Small { state.arr[0u8] }
  action swap(i : Idx, j : Idx) { state.arr[i] := state.arr[j]; state.log[i] := state.log[j] }
  action fromCall(i : Idx) { state.arr[i] := first() }
  action nested(i : Idx, j : Idx) { state.m[i][j] := state.m[j][i]; state.rs[i].a := state.rs[j].b }
  action atConst() { state.arr[0u8] := state.arr[1u8] }
  reads setNested(i : Idx) -> [Small; 3] { state.arr.set(i, 1u8).set(0u8, state.arr[2u8]) }
}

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
#guard result exprs "negative" == "-5i8"
#guard result exprs "bools" == "self.flags[0] && !self.flags[1]"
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
#guard result exprs "logic" == "self.n.get() < 2u8 && self.p.a.get() <= 3u8 || " ++
  "self.p.b.get() == 3u8 && self.n.get() != 2u8 || self.w.get() >= 4u16 && self.p.a.get() > 4u8"
#guard result exprs "minMax" == "self.n.get().min(3u8).max(self.p.a.get())"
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
-- An array's element set: the array, the index and the value bound at once.
#guard result cons "arrSet" == "{ let (mut a_, i_, v_) = (self.arr, usize::from(i.get()), Small(4u8)); " ++
  "if let Some(x_) = a_.get_mut(i_) { *x_ = v_; } a_ }"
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
-- An element at an index that is no constant: the value and the indexes
-- bound at once, in a block, before `get_mut` borrows the place they read.
#guard fnOf assigns "swap" == lines [
  "/// From `Core` action `swap`.",
  "pub fn swap(&mut self, i: Idx, j: Idx) {",
  "    {",
  "        let (v_, i0_) = (self.arr.get(usize::from(j.get())).copied().unwrap_or(Small::MIN), usize::from(i.get()));",
  "        if let Some(slot0_) = self.arr.get_mut(i0_) {",
  "            *slot0_ = v_;",
  "        }",
  "    }",
  "    {",
  "        let (v_, i0_) = (self.log.get(usize::from(j.get())).unwrap_or(Small::MIN), usize::from(i.get()));",
  "        if let Some(slot0_) = self.log.items.get_mut(i0_) {",
  "            *slot0_ = v_;",
  "        }",
  "    }",
  "}"]
#guard has (fnOf assigns "fromCall") "        let (v_, i0_) = (self.first(), usize::from(i.get()));"
-- Nested indexes: one slot each; a field of a slot.
#guard fnOf assigns "nested" == lines [
  "/// From `Core` action `nested`.",
  "pub fn nested(&mut self, i: Idx, j: Idx) {",
  "    {",
  "        let (v_, i0_, i1_) = (self.m.get(usize::from(j.get())).copied().unwrap_or([Small::MIN; 3])" ++
    ".get(usize::from(i.get())).copied().unwrap_or(Small::MIN), usize::from(i.get()), usize::from(j.get()));",
  "        if let Some(slot0_) = self.m.get_mut(i0_) {",
  "            if let Some(slot1_) = slot0_.get_mut(i1_) {",
  "                *slot1_ = v_;",
  "            }",
  "        }",
  "    }",
  "    {",
  "        let (v_, i0_) = (self.rs.get(usize::from(j.get())).copied().unwrap_or(R::DEFAULT).b, usize::from(i.get()));",
  "        if let Some(slot0_) = self.rs.get_mut(i0_) {",
  "            slot0_.a = v_;",
  "        }",
  "    }",
  "}"]
-- A constant index needs no block.
#guard has (fnOf assigns "atConst") "pub fn at_const(&mut self) {\n    self.arr[0] = self.arr[1];\n}"
-- A `set` nested in another's array: each binds its own names within the
-- other's initializer.
#guard result assigns "setNested" == "{ let (mut a_, v_) = ({ let (mut a_, i_, v_) = (self.arr, usize::from(i.get()), " ++
  "Small(1u8)); if let Some(x_) = a_.get_mut(i_) { *x_ = v_; } a_ }, self.arr[2]); a_[0] = v_; a_ }"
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
  "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Hash)]\npub struct P {\n    a: Small,\n    b: Small,\n}"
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
-- No `unsafe` but in the attribute that forbids it, no allocation, no
-- panicking construct.
#guard modules.all fun (_, m) => match m with
  | .ok t => ["unsafe", "unwrap()", ".expect(", "panic!", "unreachable!", "Vec", "String", "Box"].all
      (!has (t.replace "#![forbid(unsafe_code)]" "") ·)
  | .error _ => false
-- The outbox; the license; `#![forbid(unsafe_code)]` after the doc comment,
-- which says that no operation can panic, before the first item.
#guard modules.all fun (_, m) => match m with
  | .ok t => has t "pub type Outbox = " && t.startsWith "// Copyright (c) 2026. Marvin Hansen." &&
      has t "//! that cannot panic, and equals `Core.eval`'s operation whenever the program's obligations\n" &&
      has t "//! (G3) hold.\n\n#![forbid(unsafe_code)]\n\n/// From `Core` "
  | .error _ => false
-- A program `Core.check` refuses is refused.
#guard (moduleText "bad" { counter with state := "T" }).toOption.isNone

/-! ### Defaults -/

/-- Arrays of records and enumerations read at indexes that are no
constant, in the state and in a local, and one read only at a constant. -/
def defaults : Prog := core! {
  domain Small := 0 ..= 9
  domain Idx := 0 ..= 2
  record R { a : Small }
  record Q { a : Small }
  enum K { On, Off { v : Small } }
  enum L { Up, Down }
  record S { rs : [R; 3], ks : [[K; 2]; 3], qs : [Q; 3], ls : [L; 3] }
  enum Ev { Tick }
  enum Out { Done }
  state S
  event Ev
  output Out
  outbox 1
  reads atR(i : Idx) -> R { state.rs[i] }
  reads atK(i : Idx) -> K { state.ks[0u8][i.min(1u8)] }
  reads atQ() -> Q { state.qs[1u8] }
  reads atL(i : Idx) -> L { let a : [L; 3] := state.ls; a[i] }
}

-- The outbox's slots need `Out`'s `DEFAULT`; the reads at an index that is
-- no constant need `R`'s, `K`'s and `L`'s; `Q`, read at a constant, none.
#guard defaults.defaults == ["Out", "R", "K", "L"]
#guard match moduleText "defaults" defaults with
  | .ok t => has t "impl R {\n    const DEFAULT: Self = Self { a: Small::MIN };" &&
      has t "impl K {\n    const DEFAULT: Self = Self::On;\n}" &&
      has t "impl L {\n    const DEFAULT: Self = Self::Up;\n}" && !has t "impl Q {\n    const DEFAULT"
  | .error _ => false

/-! ### Names -/

/-- A program with no function, to which each refusal adds what clashes. -/
def base : Prog := core! {
  domain Small := 0 ..= 9
  record S { n : Small }
  enum Ev { Tick, Put { v : Small } }
  enum Out { Done }
  state S
  event Ev
  output Out
  outbox 1
}

/-- `base` with one function `f` of parameters `params`, body `body` and
result `result`, of type `u8`. -/
def withFn (params : List (String × Ty)) (body : List Stmt) (result : Expr) : Prog :=
  { base with fns := [{ name := "f", params, body, result := some (.int .u8, result) }] }

/-- `let n : u8 := 1u8`. -/
def one (n : String) : Stmt := .let_ n (.int .u8) false (.num 1 .u8)

-- Two locals, a parameter and a local, an arm's binding, nested in an
-- operand, and a local, a loop's value and a parameter: printed alike.
#guard refusal (moduleText "m" (withFn [] [one "xY", one "x_y"] (.var "xY"))) ==
  some "function `f`: the locals `xY` and `x_y` are both printed as `x_y`"
#guard refusal (moduleText "m" (withFn [("aB", .int .u8)] [one "a_b"] (.var "aB"))) ==
  some "function `f`: the locals `aB` and `a_b` are both printed as `a_b`"
#guard refusal (moduleText "m" (withFn [] [one "ab", one "AB"] (.var "ab"))) ==
  some "function `f`: the locals `ab` and `AB` are both printed as `ab`"
#guard refusal (moduleText "m" (withFn [] [one "x_y"]
    (.bin .add (.match_ .event [.mk "Put" ["xY"] (.num 1 .u8), .mk "Tick" [] (.num 2 .u8)]) (.var "x_y")))) ==
  some "function `f`: the locals `x_y` and `xY` are both printed as `x_y`"
#guard refusal (moduleText "m" (withFn [("i_j", .int .u8)] [.for_ "iJ" "Small" []] (.var "i_j"))) ==
  some "function `f`: the locals `i_j` and `iJ` are both printed as `i_j`"
-- A local the code does not read is printed with a leading `_`.
#guard refusal (moduleText "m" (withFn [("_x", .int .u8)] [one "x"] (.num 1 .u8))) ==
  some "function `f`: the locals `_x` and `x` are both printed as `_x`"
-- The names the printer passes and binds.
#guard refusal (moduleText "m" (withFn [("event", .bool)] [] (.num 1 .u8))) ==
  some "function `f`: the local `event` takes a name the printer reserves"
#guard ["a_", "v_", "x_", "i_", "i0_", "slot0_", "self", "outbox"].all fun n =>
  refusal (moduleText "m" (withFn [] [one n] (.num 1 .u8))) ==
    some s!"function `f`: the local `{n}` takes a name the printer reserves"
-- One name in two scopes, and a parameter the code does not read: printed.
#guard (moduleText "m" (withFn [("x", .int .u8)] [.for_ "i" "Small" [], .for_ "i" "Small" []] (.num 1 .u8))).isOk

-- Declarations printed alike, or as a name the prelude or the module gives
-- another meaning.
#guard refusal (moduleText "m" { base with domains := base.domains ++ [{ name := "small", lo := 0, hi := 1 }] }) ==
  some "domain `Small` and domain `small` are both printed as `Small`"
#guard refusal (moduleText "m" { base with
    domains := base.domains ++ [{ name := "U8", lo := 0, hi := 1 }],
    records := [{ name := "S", fields := [("n", .dom "Small"), ("a", .seq (.int .u8) 3), ("b", .seq (.dom "U8") 3)] }] }) ==
  some "the sequence `Seq<u8, 3>` and the sequence `Seq<U8, 3>` are both printed as `Seq3U8`"
#guard refusal (moduleText "m" { base with domains := base.domains ++ [{ name := "Len1", lo := 0, hi := 1 }] }) ==
  some "domain `Len1` and the length of a sequence of capacity 1 are both printed as `Len1`"
#guard ["option", "Some", "None", "self"].all fun n =>
  refusal (moduleText "m" { base with domains := base.domains ++ [{ name := n, lo := 0, hi := 1 }] }) ==
    some s!"domain `{n}` is printed as `{upper n}`, a name the printer reserves"
-- Fields, variants and methods printed alike, or as a name no raw
-- identifier escapes.
#guard refusal (moduleText "m" { base with records := [{ name := "S", fields := [("xY", .bool), ("x_y", .bool)] }] }) ==
  some "record `S`: field `xY` and field `x_y` are both printed as `x_y`"
#guard refusal (moduleText "m" { base with records := [{ name := "S", fields := [("Self", .bool)] }] }) ==
  some "record `S`: field `Self` is printed as `self`, a name the printer reserves"
#guard refusal (moduleText "m" { base with enums := [{ name := "Ev", variants := [{ name := "DEFAULT" }] }, { name := "Out", variants := [{ name := "Done" }] }] }) ==
  some "enumeration `Ev`: its default and variant `DEFAULT` are both printed as `DEFAULT`"
#guard refusal (moduleText "m" { base with enums := [{ name := "Ev", variants := [{ name := "Put", fields := [("vW", .bool), ("v_w", .bool)] }] },
    { name := "Out", variants := [{ name := "Done" }] }] }) ==
  some "variant `Ev::Put`: field `vW` and field `v_w` are both printed as `v_w`"
#guard refusal (moduleText "clash" { counter with fns := counter.fns ++ [{ name := "lo", result := some (.bool, .bool true) }] })
  == some "the state's methods: the getter of field `lo` and function `lo` are both printed as `lo`"
#guard refusal (moduleText "m" { base with fns := [{ name := "self", result := some (.bool, .bool true) }] }) ==
  some "the state's methods: function `self` is printed as `self`, a name the printer reserves"

/-! ### The traceability table -/

/-- The counter with its `tick` carrying a reference section. -/
def traced : Prog :=
  { UltrastateGraphTest.Utils.Counter.prog with
    fns := UltrastateGraphTest.Utils.Counter.prog.fns.map fun f =>
      if f.name == "tick" then { f with ref := some "Counter §1" } else f }

-- A section first, with its function and the Rust item; then the
-- functions that carry none.
#guard (((traceText "traced" traced).splitOn "\n").drop 7).take 3 ==
  ["| Counter §1 | `tick` (action) | `S::tick` |",
   "| (none) | `count` (reads) | `S::count` |",
   "| (none) | `vote` (action) | `S::vote` |"]

end UltrastateGraphTest.Emit.EmitTest
