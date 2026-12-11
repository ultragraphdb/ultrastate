-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Stmt

/-!
The printer of declarations: a domain as a newtype of its representation,
a record as a struct of private fields, an enumeration as an enum with
named fields, a bounded sequence as a struct of an array and a length.

A predicate, of a domain or of a record's relation, is evaluated in
`i128`, which holds every value of every representation, so that each
comparison and remainder is the integer one `Pred.eval` computes; its
negations are pushed to the comparisons, as Clippy asks.
-/

namespace UltrastateGraph.Emit

open UltrastateGraph.Core

/-! ### Predicates -/

/-- A term of a predicate, each variable printed by `var`. -/
def termText (var : String → String) : Term → Out
  | .var n => (var n, pPost)
  | .lit x => (toString x, if x < 0 then pUnary else pPost)
  | .rem t m => (s!"{wrap pMul (termText var t)} % {m}", pMul)

/-- A comparison as Rust writes it. -/
def _root_.UltrastateGraph.Core.Cmp.show : Cmp → String
  | .lt => "<" | .le => "<=" | .eq => "==" | .ne => "!=" | .ge => ">=" | .gt => ">"

/-- The comparison with the opposite outcome. -/
def _root_.UltrastateGraph.Core.Cmp.negate : Cmp → Cmp
  | .lt => .ge | .le => .gt | .eq => .ne | .ne => .eq | .ge => .lt | .gt => .le

/-- `a && b`, printed. -/
def andText (a b : Out) : Out := (s!"{wrap pAnd a} && {wrap (pAnd + 1) b}", pAnd)

/-- `a || b`, printed. -/
def orText (a b : Out) : Out := (s!"{wrap pOr a} || {wrap (pOr + 1) b}", pOr)

/-- A predicate, negated if `neg`, each variable printed by `var`; the
negations pushed to the comparisons. -/
def predText (var : String → String) : Bool → Pred → Out
  | neg, .true_ => (if neg then "false" else "true", pPost)
  | neg, .cmp op a b =>
    let op := if neg then op.negate else op
    (s!"{wrap (pCmp + 1) (termText var a)} {op.show} {wrap (pCmp + 1) (termText var b)}", pCmp)
  | neg, .and p q =>
    if neg then orText (predText var true p) (predText var true q)
    else andText (predText var false p) (predText var false q)
  | neg, .or p q =>
    if neg then andText (predText var true p) (predText var true q)
    else orText (predText var false p) (predText var false q)
  | neg, .not p => predText var (!neg) p

/-! ### Domains -/

/-- The first of `k` integers from `x` on, `step` apart, that `d` holds. -/
def _root_.UltrastateGraph.Core.Domain.firstFrom (d : Domain) (x step : Int) : Nat → Option Int
  | 0 => none
  | k + 1 => if d.mem x then some x else d.firstFrom (x + step) step k

/-- How many integers a domain spans from its lower bound to its upper. -/
def _root_.UltrastateGraph.Core.Domain.span (d : Domain) : Nat :=
  (d.hi - d.lo + 1).toNat

/-- The most values a domain's `VALUES` lists. -/
def valuesLimit : Nat := 4096

/-- `xs` in lines of `k`, each item followed by a comma. -/
def chunks (ind : String) (k : Nat) (xs : List String) : List String :=
  let rec go : Nat → List String → List String
    | 0, _ => []
    | _, [] => []
    | n + 1, ys => s!"{ind}{" ".intercalate ((ys.take k).map (· ++ ","))}" :: go n (ys.drop k)
  go (xs.length + 1) xs

/-- A domain as a newtype of its representation, with `MIN`, `MAX`,
`VALUES` (if it spans at most `valuesLimit` integers), `new` and `get`;
`origin` says where it came from. -/
def domainText (d : Domain) (origin : String) : M (List String) := do
  let some r := d.rep? | .error s!"domain `{d.name}`: no Rust integer type holds it"
  let budget := 1 <<< 16
  let some least := d.firstFrom d.lo 1 budget
    | .error s!"domain `{d.name}`: no value within {budget} of its lower bound"
  let some most := d.firstFrom d.hi (-1) budget
    | .error s!"domain `{d.name}`: no value within {budget} of its upper bound"
  let n := upper d.name
  let predDoc := if d.pred == Pred.true_ then "" else s!" for which `{(predText (fun _ => "x") false d.pred).1}`"
  let values := if d.span ≤ valuesLimit then
      let vs := d.values.map (s!"Self({·})")
      [s!"{tab}/// The values of the domain, in order.",
       s!"{tab}pub const VALUES: [Self; {vs.length}] = ["] ++ chunks (tab ++ tab) 8 vs ++ [s!"{tab}];"]
    else []
  let bounds : List Out :=
    if r.min < d.lo && d.hi < r.max then [(s!"({d.lo}..={d.hi}).contains(&x)", pPost)]
    else if r.min < d.lo then [(s!"x >= {d.lo}", pCmp)]
    else if d.hi < r.max then [(s!"x <= {d.hi}", pCmp)]
    else []
  let conds := bounds ++ (if d.pred == Pred.true_ then [] else [predText (fun _ => "i128::from(x)") false d.pred])
  let body := match conds with
    | [] => [s!"{tab}{tab}Some(Self(x))"]
    | o :: os =>
      let cond := os.foldl andText o
      [s!"{tab}{tab}if {cond.1} \{", s!"{tab}{tab}{tab}Some(Self(x))", s!"{tab}{tab}} else \{",
       s!"{tab}{tab}{tab}None", s!"{tab}{tab}}"]
  pure ([s!"/// {origin}: the integers from {d.lo} to {d.hi}{predDoc}.",
         "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]",
         s!"pub struct {n}({r.show});",
         "",
         s!"impl {n} \{",
         s!"{tab}/// The least value of the domain.",
         s!"{tab}pub const MIN: Self = Self({least});",
         s!"{tab}/// The greatest value of the domain.",
         s!"{tab}pub const MAX: Self = Self({most});"] ++ values ++
        ["",
         s!"{tab}/// `x` as a value of the domain; `None` if it lies outside.",
         s!"{tab}pub fn new(x: {r.show}) -> Option<Self> \{"] ++ body ++
        [s!"{tab}}",
         "",
         s!"{tab}/// The value, as its representation.",
         s!"{tab}pub const fn get(self) -> {r.show} \{",
         s!"{tab}{tab}self.0",
         s!"{tab}}",
         "}"])

/-! ### Records -/

/-- A list of names as a doc comment writes it: `a`, `b`. -/
def nameList (ns : List String) : String :=
  ", ".intercalate (ns.map (s!"`{·}`"))

/-- A record as a struct of private fields, its ghost fields left out, with
its `DEFAULT` if `withDefault`, `new`, which checks its relation, and a
getter for each field. -/
def recordText (p : Prog) (d : RecDecl) (withDefault : Bool) : M (List String) := do
  let n := upper d.name
  let fields := d.fields.filter (!d.isGhost ·.1)
  let ints := fields.all fun (_, t) => match t with | .int _ | .dom _ => true | _ => false
  let self := if byValue p (.record d.name) then "self" else "&self"
  let relDoc := if d.rel == Pred.true_ then "" else s!": its fields satisfy `{(predText id false d.rel).1}`"
  let doc := [s!"/// From `Core` record `{d.name}`{relDoc}."] ++
    (if d.durable.isEmpty then [] else ["///", s!"/// Durable fields: {nameList d.durable}."]) ++
    (if d.ghost.isEmpty then [] else ["///", s!"/// Ghost fields, kept for proofs only and not generated: {nameList d.ghost}."])
  let derives := if ints then "Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash"
    else "Clone, Copy, Debug, PartialEq, Eq, Hash"
  let decl := if fields.isEmpty then [s!"pub struct {n} \{}"] else
    s!"pub struct {n} \{" :: fields.map (fun (f, t) => s!"{tab}{lower f}: {t.rust},") ++ ["}"]
  let dflt := if withDefault then
      let inits := fields.map fun (f, t) => s!"{lower f}: {t.default}"
      [s!"{tab}const DEFAULT: Self = Self \{ {", ".intercalate inits} };", ""]
    else []
  let params := fields.map fun (f, t) => s!"{lower f}: {if byValue p t then "" else "&"}{t.rust}"
  let inits := fields.map fun (f, t) => if byValue p t then lower f else s!"{lower f}: *{lower f}"
  let built := if inits.isEmpty then "Self {}" else s!"Self \{ {", ".intercalate inits} }"
  let var (f : String) : String :=
    match fields.find? (·.1 == f) with
    | some (_, .dom _) => s!"i128::from({lower f}.get())"
    | _ => s!"i128::from({lower f})"
  let body := if d.rel == Pred.true_ then [s!"{tab}{tab}Some({built})"] else
    [s!"{tab}{tab}if {(predText var false d.rel).1} \{", s!"{tab}{tab}{tab}Some({built})",
     s!"{tab}{tab}} else \{", s!"{tab}{tab}{tab}None", s!"{tab}{tab}}"]
  let expects := if params.length > 7 then
      [s!"{tab}#[expect(clippy::too_many_arguments, reason = \"one argument for each field of the record\")]"]
    else []
  let ctor := [s!"{tab}/// A value of `{d.name}` of its fields; `None` if they do not satisfy its relation."] ++
    expects ++ [s!"{tab}pub fn new({", ".intercalate params}) -> Option<Self> \{"] ++ body ++ [s!"{tab}}"]
  let getters := fields.flatMap fun (f, t) =>
    ["", s!"{tab}/// Field `{f}`.", s!"{tab}pub fn {lower f}({self}) -> {t.rust} \{",
     s!"{tab}{tab}self.{lower f}", s!"{tab}}"]
  pure (doc ++ [s!"#[derive({derives})]"] ++ decl ++ ["", s!"impl {n} \{"] ++ dflt ++ ctor ++ getters ++ ["}"])

/-! ### Enumerations -/

/-- Clippy's `large_enum_variant` threshold: the bytes by which the largest
variant may exceed the next. -/
def variantSizeThreshold : Nat := 200

/-- Whether an enumeration's largest variant exceeds the next by more than
`variantSizeThreshold` bytes, as Clippy measures them. -/
def largeVariant (p : Prog) (d : EnumDecl) : Bool :=
  let fuel := p.records.length + p.enums.length + 8
  let sizes := d.variants.map fun v => (structLayout (v.fields.map (layoutN p fuel ·.2))).1
  let sorted := sizes.mergeSort (· ≥ ·)
  match sorted with
  | a :: b :: _ => a > b + variantSizeThreshold
  | _ => false

/-- An enumeration as an enum whose variants have named fields, with its
`DEFAULT`, its first variant of default fields, if `withDefault`. A large
variant stays inline, since the module allocates nothing; Clippy's
`large_enum_variant` is expected where it applies. -/
def enumText (p : Prog) (d : EnumDecl) (withDefault : Bool) : M (List String) := do
  let n := upper d.name
  let expects := if largeVariant p d then
      ["#[expect(clippy::large_enum_variant, reason = \"the module allocates nothing, so every variant is inline\")]"]
    else []
  let variants := d.variants.flatMap fun v =>
    if v.fields.isEmpty then [s!"{tab}/// Variant `{v.name}`.", s!"{tab}{upper v.name},"]
    else [s!"{tab}/// Variant `{v.name}`.", s!"{tab}{upper v.name} \{"] ++
      v.fields.flatMap (fun (f, t) => [s!"{tab}{tab}/// Field `{f}`.", s!"{tab}{tab}{lower f}: {t.rust},"]) ++
      [s!"{tab}},"]
  let dflt ← if withDefault then
      match d.variants with
      | v :: _ =>
        let value := if v.fields.isEmpty then s!"Self::{upper v.name}" else
          s!"Self::{upper v.name} \{ {", ".intercalate (v.fields.map fun (f, t) => s!"{lower f}: {t.default}")} }"
        pure ["", s!"impl {n} \{", s!"{tab}const DEFAULT: Self = {value};", "}"]
      | [] => .error s!"enumeration `{d.name}`: no variant to fill a sequence's slots with"
    else pure []
  pure ([s!"/// From `Core` enumeration `{d.name}`."] ++ expects ++
        ["#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
         s!"pub enum {n} \{"] ++ variants ++ ["}"] ++ dflt)

/-! ### Bounded sequences -/

/-- `Seq t n` as a struct of an array `[t; n]` and a length of the domain
`Len{n}`, every slot at or past the length holding `t`'s default, with
total operations: each leaves the sequence as it is where its obligation
(G3.6) does not hold. -/
def seqText (p : Prog) (t : Ty) (n : Nat) : List String :=
  let name := (Ty.seq t n).rust
  let elem := t.rust
  let d := t.default
  let r := (lenRep n).show
  let len := s!"Len{n}"
  let byVal := byValue p (.seq t n)
  let self := if byVal then "self" else "&self"
  let copy := if byVal then "self" else "*self"
  let vParam := if byValue p t then s!"v: {elem}" else s!"v: &{elem}"
  let v := if byValue p t then "v" else "*v"
  let tParam := if byVal then "t: Self" else "t: &Self"
  let usize (x : String) := toUsize (lenRep n) x
  let fromUsize (x : String) := s!"{len}({r}::try_from({x}).unwrap_or({r}::MAX))"
  let t2 := tab ++ tab
  let t3 := t2 ++ tab
  [s!"/// `Core`'s `Seq {t.show} {n}`: at most {n} value{if n == 1 then "" else "s"} of `{elem}`, the slots at or past",
   s!"/// its length holding `{d}`.",
   "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]",
   s!"pub struct {name} \{",
   s!"{tab}items: [{elem}; {n}],",
   s!"{tab}len: {len},",
   "}",
   "",
   s!"impl {name} \{",
   s!"{tab}/// The empty sequence.",
   s!"{tab}pub const EMPTY: Self = Self \{",
   s!"{t2}items: [{d}; {n}],",
   s!"{t2}len: {len}::MIN,",
   s!"{tab}};",
   "",
   s!"{tab}/// How many values it holds.",
   s!"{tab}pub const fn length({self}) -> {r} \{",
   s!"{t2}self.len.get()",
   s!"{tab}}",
   "",
   s!"{tab}/// The value at `i`; `None` at or past its length.",
   s!"{tab}pub fn get({self}, i: usize) -> Option<{elem}> \{",
   s!"{t2}if i < {usize "self.len.get()"} \{",
   s!"{t3}self.items.get(i).copied()",
   s!"{t2}} else \{",
   s!"{t3}None",
   s!"{t2}}",
   s!"{tab}}",
   "",
   s!"{tab}/// The last value; `None` if it is empty.",
   s!"{tab}pub fn last({self}) -> Option<{elem}> \{",
   s!"{t2}self.get({usize "self.len.get()"}.wrapping_sub(1))",
   s!"{tab}}",
   "",
   s!"{tab}/// The sequence with `v` after its values; the same sequence if it is full.",
   s!"{tab}pub fn push({self}, {vParam}) -> Self \{",
   s!"{t2}let mut s = {copy};",
   s!"{t2}if let Some(slot) = s.items.get_mut({usize "s.len.get()"}) \{",
   s!"{t3}*slot = {v};",
   s!"{t3}s.len = {len}(s.len.get().wrapping_add(1));",
   s!"{t2}}",
   s!"{t2}s",
   s!"{tab}}",
   "",
   s!"{tab}/// The sequence of its first `k` values; the same sequence if `k` is past its length.",
   s!"{tab}pub fn take({self}, k: usize) -> Self \{",
   s!"{t2}let mut s = {copy};",
   s!"{t2}if k <= {usize "s.len.get()"} \{",
   s!"{t3}for slot in s.items.iter_mut().skip(k) \{",
   s!"{t3}{tab}*slot = {d};",
   s!"{t3}}",
   s!"{t3}s.len = {fromUsize "k"};",
   s!"{t2}}",
   s!"{t2}s",
   s!"{tab}}",
   "",
   s!"{tab}/// The sequence without its first `k` values; the same sequence if `k` is past its length.",
   s!"{tab}pub fn skip({self}, k: usize) -> Self \{",
   s!"{t2}let n = {usize "self.len.get()"};",
   s!"{t2}if k > n \{",
   s!"{t3}return {copy};",
   s!"{t2}}",
   s!"{t2}let mut s = Self::EMPTY;",
   s!"{t2}for (slot, v) in s.items.iter_mut().zip(self.items.iter().take(n).skip(k)) \{",
   s!"{t3}*slot = *v;",
   s!"{t2}}",
   s!"{t2}s.len = {fromUsize "n.wrapping_sub(k)"};",
   s!"{t2}s",
   s!"{tab}}",
   "",
   s!"{tab}/// The sequence with the values of `t` after its own; the same sequence if they do not fit.",
   s!"{tab}pub fn append({self}, {tParam}) -> Self \{",
   s!"{t2}let mut s = {copy};",
   s!"{t2}let n = {usize "s.len.get()"};",
   s!"{t2}let m = {usize "t.len.get()"};",
   s!"{t2}if n.saturating_add(m) <= {n} \{",
   s!"{t3}for (slot, v) in s.items.iter_mut().skip(n).zip(t.items.iter().take(m)) \{",
   s!"{t3}{tab}*slot = *v;",
   s!"{t3}}",
   s!"{t3}s.len = {len}(s.len.get().wrapping_add(t.len.get()));",
   s!"{t2}}",
   s!"{t2}s",
   s!"{tab}}",
   "",
   s!"{tab}/// The sequence with the value at `i` replaced by `v`; the same sequence at or past its length.",
   s!"{tab}pub fn set({self}, i: usize, {vParam}) -> Self \{",
   s!"{t2}let mut s = {copy};",
   s!"{t2}if i < {usize "s.len.get()"} \{",
   s!"{t3}if let Some(slot) = s.items.get_mut(i) \{",
   s!"{t3}{tab}*slot = {v};",
   s!"{t3}}",
   s!"{t2}}",
   s!"{t2}s",
   s!"{tab}}",
   "}"]

end UltrastateGraph.Emit
