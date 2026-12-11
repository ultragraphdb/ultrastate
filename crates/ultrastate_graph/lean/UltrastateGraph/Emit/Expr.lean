-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Analysis

/-!
The printer of expressions: each `Core` expression to one line of Rust,
syntax-directed, with the parentheses Rust's precedence needs and no
others (Rust warns of unneeded ones).

An integer `+`, `-` and `*` is printed as `wrapping_add`, `wrapping_sub`
and `wrapping_mul`, `<<` and `>>` as `wrapping_shl` and `wrapping_shr`:
each equals `Core.eval`'s operation whenever the result fits its
representation and the shift is narrower than its operand (G3.1, G3.4).
`/` and `%` divide by a `NonZero` divisor, its `None` arm `MIN`, which
G3.3 makes unreachable. A domain's value is read by `get()` where an
integer stands, and an integer becomes a domain's value through the
domain's tuple constructor, which the module may call and which checks
nothing: G3.5 puts the value in the domain, and the value is the one
`Core.eval` holds even where it does not. An array is indexed by `[]` at
a constant index, which the compiler checks against its length, and read
through `get(i).copied().unwrap_or(d)` at any other, `d` the element's
default, whose `None` G3.2 rules out; a bounded sequence is read through
its total methods, `get(i).unwrap_or(d)`. An array's element set, `set`,
is a block that copies the array and writes the element through
`get_mut`, so no index can panic.
-/

namespace UltrastateGraph.Emit

open UltrastateGraph.Core

/-! ### Precedence -/

/-- `if`, `match` and blocks: an operand of nothing without parentheses. -/
def pLow : Nat := 0
def pOr : Nat := 1
def pAnd : Nat := 2
/-- Comparisons, which do not associate. -/
def pCmp : Nat := 3
def pBor : Nat := 4
def pBxor : Nat := 5
def pBand : Nat := 6
def pMul : Nat := 9
/-- `!`, `-`, `*` and `&` before an operand. -/
def pUnary : Nat := 10
/-- Literals, paths, calls, method calls, fields and indexes. -/
def pPost : Nat := 11

/-- A printed expression and how tightly it binds. -/
abbrev Out := String × Nat

/-- The text of `o`, in parentheses if it binds less tightly than `need`. -/
def wrap (need : Nat) (o : Out) : String :=
  if o.2 < need then s!"({o.1})" else o.1

/-- What an expression is printed in: the program, the typing scope of
`Core.check` (the function and its locals), the parameters passed by
reference, whether `self` and `event` are values or references, and the
locals the code does not read. -/
structure Ctx where
  prog : Prog
  sc : Check.Scope
  refs : List String := []
  selfValue : Bool := false
  eventRef : Bool := false
  /-- The locals no statement reads, printed with a leading `_`. -/
  unread : List String := []

namespace Ctx

variable (c : Ctx)

/-- The scope with a local, which shadows a parameter of its name. -/
def bind (n : String) (t : Ty) (mutable : Bool := false) : Ctx :=
  { c with sc := c.sc.bind n t mutable, refs := c.refs.erase n, unread := c.unread.erase n }

/-- The type `Core.check` gives an expression. -/
def ty (e : Expr) : M Ty :=
  typeOf c.sc e

/-- The representation of an integer type. -/
def rep (t : Ty) : M Rep :=
  match Check.rep? c.sc t with
  | some r => .ok r
  | none => .error s!"function `{c.sc.fn.name}`: {t.show} is no integer"

/-- The record named `r`. -/
def record (r : String) : M RecDecl :=
  match c.prog.record? r with
  | some d => .ok d
  | none => .error s!"no record `{r}`"

/-- The enumeration named `e`. -/
def enum (e : String) : M EnumDecl :=
  match c.prog.enum? e with
  | some d => .ok d
  | none => .error s!"no enumeration `{e}`"

/-- The function named `f`. -/
def fn (f : String) : M Fn :=
  match c.prog.fn? f with
  | some g => .ok g
  | none => .error s!"no function `{f}`"

end Ctx

/-! ### Pieces -/

/-- The default value of a type, which fills the slots of a bounded
sequence past its length: `false`, zero, a domain's least value, a
record's or an enumeration's `DEFAULT`, an empty sequence, `None`. -/
def _root_.UltrastateGraph.Core.Ty.default : Ty → String
  | .bool => "false"
  | .int r => s!"0{r.show}"
  | .dom d => s!"{upper d}::MIN"
  | .record r | .enum r => s!"{upper r}::DEFAULT"
  | .arr t n => s!"[{t.default}; {n}]"
  | .seq t n => s!"{(Ty.seq t n).rust}::EMPTY"
  | .opt _ => "None"

/-- An expression as the receiver of a method or a field: a parameter
passed by reference, `self` and `event` without `*`, which Rust inserts. -/
def recv (c : Ctx) (e : Expr) (o : Out) : String :=
  match e with
  | .var n => if c.refs.contains n then lower n else wrap pPost o
  | .state => "self"
  | .event => "event"
  | _ => wrap pPost o

/-- An integer expression as its representation's value: a domain's
through `get()`. -/
def asRep (c : Ctx) (e : Expr) (o : Out) : M Out := do
  match ← c.ty e with
  | .dom _ => pure (s!"{recv c e o}.get()", pPost)
  | _ => pure o

/-- An expression where a value of `expected` must stand: an integer as a
domain's value through the domain's constructor, a domain's value as an
integer through `get()`; as it is otherwise. -/
def coerce (c : Ctx) (e : Expr) (o : Out) (expected : Ty) : M Out := do
  let actual ← c.ty e
  if actual == expected then pure o else
  match expected, actual with
  | .dom d, .int _ => pure (s!"{upper d}({o.1})", pPost)
  | .dom d, .dom _ => pure (s!"{upper d}({recv c e o}.get())", pPost)
  | .int _, .dom _ => pure (s!"{recv c e o}.get()", pPost)
  | _, _ => pure o

/-- Whether an index is a constant, which the compiler checks against its
array's length. -/
def constIndex : Expr → Bool
  | .num x _ => 0 ≤ x
  | _ => false

/-- An index as a `usize`: a constant as it is, any other integer through
`toUsize`. -/
def index (c : Ctx) (i : Expr) (o : Out) : M String := do
  match i with
  | .num x _ => if 0 ≤ x then return toString x else pure ()
  | _ => pure ()
  let r ← c.rep (← c.ty i)
  return toUsize r (← asRep c i o).1

/-- A shift's amount as the `u32` `wrapping_shl` takes. -/
def shiftBy (c : Ctx) (b : Expr) (o : Out) : M String := do
  match b with
  | .num x _ => if 0 ≤ x then return toString x else pure ()
  | _ => pure ()
  let x := (← asRep c b o).1
  match ← c.rep (← c.ty b) with
  | .u8 | .u16 => pure s!"u32::from({x})"
  | .u32 => pure x
  | _ => pure s!"u32::try_from({x}).unwrap_or(u32::MAX)"

/-- The comparison with the opposite outcome. -/
def _root_.UltrastateGraph.Core.BinOp.negated? : BinOp → Option BinOp
  | .lt => some .ge | .le => some .gt | .eq => some .ne
  | .ne => some .eq | .ge => some .lt | .gt => some .le
  | _ => none

/-- A comparison of two printed operands. -/
def compare (op : BinOp) (a b : Out) : Out :=
  (s!"{wrap (pCmp + 1) a} {op.show} {wrap (pCmp + 1) b}", pCmp)

/-- A binary operator of two operands other than `&&` and `||`, both
printed: a comparison of records by their derived order, which is their
fields' order; of booleans and integers as Rust compares them; every
other operator on integers in the form of G5's table. -/
def binop (c : Ctx) (op : BinOp) (a b : Expr) (oa ob : Out) : M Out := do
  match ← c.ty a with
  | .record _ | .bool => pure (compare op oa ob)
  | ta =>
    let r ← c.rep ta
    let xa ← asRep c a oa
    let xb ← asRep c b ob
    let method (m : String) (arg : String) : Out := (s!"{wrap pPost xa}.{m}({arg})", pPost)
    let divisor := s!"{nonZero r}::new({xb.1}).unwrap_or({nonZero r}::MIN)"
    match op with
    | .add => pure (method "wrapping_add" xb.1)
    | .sub => pure (method "wrapping_sub" xb.1)
    | .mul => pure (method "wrapping_mul" xb.1)
    | .div => pure (s!"{wrap pMul xa} / {divisor}", pMul)
    | .rem => pure (s!"{wrap pMul xa} % {divisor}", pMul)
    | .band => pure (s!"{wrap pBand xa} & {wrap (pBand + 1) xb}", pBand)
    | .bxor => pure (s!"{wrap pBxor xa} ^ {wrap (pBxor + 1) xb}", pBxor)
    | .bor => pure (s!"{wrap pBor xa} | {wrap (pBor + 1) xb}", pBor)
    | .shl => pure (method "wrapping_shl" (← shiftBy c b ob))
    | .shr => pure (method "wrapping_shr" (← shiftBy c b ob))
    | .min => pure (method "min" xb.1)
    | .max => pure (method "max" xb.1)
    | .lt | .le | .eq | .ne | .ge | .gt => pure (compare op xa xb)
    | .and | .or => .error "`&&` and `||` are printed before"

/-- The names of the values a `match` on a value of `t` tells apart: the
variants of an enumeration, `Some` and `None` of an option. -/
def armNamesOf (c : Ctx) (t : Ty) : M (List String) := do
  match t with
  | .enum e => pure ((← c.enum e).variants.map (·.name))
  | .opt _ => pure ["Some", "None"]
  | _ => .error s!"a match on {t.show}"

/-- The pattern of every value of the variant or option arm `name`, binding
nothing. -/
def wildPattern (c : Ctx) (t : Ty) (name : String) : M String := do
  match t with
  | .enum e =>
    match (← c.enum e).variants.find? (·.name == name) with
    | some v => pure (if v.fields.isEmpty then s!"{upper e}::{upper name}" else s!"{upper e}::{upper name} \{ .. }")
    | none => .error s!"no variant `{name}` in `{e}`"
  | _ => pure (if name == "Some" then "Some(_)" else "None")

/-- The pattern of the arm `name` binding `binds` to the fields in order;
a name the body does not use (`used`) is bound to nothing. -/
def pattern (c : Ctx) (t : Ty) (name : String) (binds : List String) (used : String → Bool) :
    M String := do
  match t with
  | .enum e =>
    match (← c.enum e).variants.find? (·.name == name) with
    | some v =>
      if v.fields.isEmpty then return s!"{upper e}::{upper name}"
      let bound := (binds.zip v.fields).filter (fun (b, _) => used b)
      let entries := bound.map fun (b, (f, _)) =>
        if lower b == lower f then lower f else s!"{lower f}: {lower b}"
      let rest := if bound.length < v.fields.length then [".."] else []
      pure s!"{upper e}::{upper name} \{ {", ".intercalate (entries ++ rest)} }"
    | none => .error s!"no variant `{name}` in `{e}`"
  | _ =>
    if name == "Some" then
      match binds with
      | b :: _ => pure (if used b then s!"Some({lower b})" else "Some(_)")
      | [] => pure "Some(_)"
    else pure "None"

/-- The names an arm `name` newly matches, of `left` those no arm before it
matches: `_` every one left. An arm that matches nothing new is left out,
as `Core.eval` never runs it. -/
def newlyMatched (left : List String) (name : String) : List String :=
  if name == "_" then left else if left.contains name then [name] else []

/-- The pattern of an arm that matches the names `now`: its own pattern
for one name, the alternatives of every name it matches for `_`. -/
def armPattern (c : Ctx) (t : Ty) (name : String) (now : List String) (binds : List String)
    (used : String → Bool) : M String := do
  if name == "_" then
    pure (" | ".intercalate (← now.mapM (wildPattern c t)))
  else pattern c t name binds used

/-- `&&` and `||` of two printed operands, and every other binary
operator through `binop`. -/
def binApply (c : Ctx) (op : BinOp) (a b : Expr) (oa ob : Out) : M Out :=
  match op with
  | .and => pure (s!"{wrap pAnd oa} && {wrap (pAnd + 1) ob}", pAnd)
  | .or => pure (s!"{wrap pOr oa} || {wrap (pOr + 1) ob}", pOr)
  | _ => binop c op a b oa ob

mutual
/-- Whether an expression, printed, has a struct literal outside every
pair of brackets, which an `if` condition or a `match` scrutinee takes in
parentheses only. -/
def _root_.UltrastateGraph.Core.Expr.exterior : Expr → Bool
  | .record _ (_ :: _) | .variant _ _ (_ :: _) => true
  | .field e _ | .index e _ | .not e | .len e | .last e | .push e _ | .take e _ | .drop e _
  | .append e _ | .set e _ _ => e.exterior
  | .bin .and a b | .bin .or a b | .bin .band a b | .bin .bor a b | .bin .bxor a b
  | .bin .lt a b | .bin .le a b | .bin .eq a b | .bin .ne a b | .bin .ge a b | .bin .gt a b =>
    a.exterior || b.exterior
  | .bin _ a _ => a.exterior
  | _ => false
end

/-- An expression as an `if` condition or a `match` scrutinee. -/
def scrutinee (e : Expr) (o : Out) : String :=
  if e.exterior then s!"({o.1})" else o.1

/-! ### Expressions -/

mutual
/-- The Rust of an expression, and how tightly it binds. -/
def pe (c : Ctx) : Expr → M Out
  | .bool b => pure (toString b, pPost)
  | .num x r => pure (s!"{x}{r.show}", if x < 0 then pUnary else pPost)
  | .var n => pure (if c.refs.contains n then (s!"*{lower n}", pUnary) else (lower n, pPost))
  | .state => pure (if c.selfValue then ("self", pPost) else ("*self", pUnary))
  | .event => pure (if c.eventRef then ("*event", pUnary) else ("event", pPost))
  | .field e f => do
    let o ← pe c e
    pure (s!"{recv c e o}.{lower f}", pPost)
  | .index e i => do
    let o ← pe c e
    let ix ← index c i (← pe c i)
    match ← c.ty e with
    | .seq t _ => pure (s!"{recv c e o}.get({ix}).unwrap_or({t.default})", pPost)
    | .arr t _ =>
      -- A constant index is checked by the compiler; any other is read
      -- through `get`, whose `None` G3.2 rules out.
      if constIndex i then pure (s!"{recv c e o}[{ix}]", pPost)
      else pure (s!"{recv c e o}.get({ix}).copied().unwrap_or({t.default})", pPost)
    | _ => pure (s!"{recv c e o}[{ix}]", pPost)
  | .bin op a b => do binApply c op a b (← pe c a) (← pe c b)
  | .not (.bin op a b) => do
    let oa ← pe c a
    let ob ← pe c b
    match op.negated? with
    | some neg => binop c neg a b oa ob
    | none => pure (s!"!{wrap pUnary (← binApply c op a b oa ob)}", pUnary)
  | .not e => do pure (s!"!{wrap pUnary (← pe c e)}", pUnary)
  | .ite cnd yes no => do
    let oc ← pe c cnd
    pure (s!"if {scrutinee cnd oc} \{ {(← pe c yes).1} } else \{ {(← pe c no).1} }", pLow)
  | .record n args => do
    let d ← c.record n
    let os ← peAll c args
    let fields ← ((d.fields.zip (args.zip os)).filter (!d.isGhost ·.1.1)).mapM
      fun ((f, t), (a, o)) => do
        let v ← coerce c a o t
        pure (if v.1 == lower f then v.1 else s!"{lower f}: {v.1}")
    pure (if fields.isEmpty then s!"{upper n} \{}" else s!"{upper n} \{ {", ".intercalate fields} }", pPost)
  | .variant e n args => do
    let d ← c.enum e
    let os ← peAll c args
    match d.variants.find? (·.name == n) with
    | some v =>
      if v.fields.isEmpty then pure (s!"{upper e}::{upper n}", pPost) else
      let fields ← (v.fields.zip (args.zip os)).mapM fun ((f, t), (a, o)) => do
        let x ← coerce c a o t
        pure (if x.1 == lower f then x.1 else s!"{lower f}: {x.1}")
      pure (s!"{upper e}::{upper n} \{ {", ".intercalate fields} }", pPost)
    | none => .error s!"no variant `{n}` in `{e}`"
  | .none_ _ => pure ("None", pPost)
  | .some_ e => do pure (s!"Some({(← pe c e).1})", pPost)
  | .fill e n => do pure (s!"[{(← pe c e).1}; {n}]", pPost)
  | .empty t cap => pure (s!"{(Ty.seq t cap).rust}::EMPTY", pPost)
  | .widen e r => do
    let o ← pe c e
    let s ← c.rep (← c.ty e)
    let x ← asRep c e o
    pure (if s == r then x else (s!"{r.show}::from({x.1})", pPost))
  | .narrow e d => do
    let o ← pe c e
    let s ← c.rep (← c.ty e)
    let x := (← asRep c e o).1
    match (c.prog.domain? d).bind (·.rep?) with
    | some r =>
      if s == r then pure (s!"{upper d}::new({x})", pPost)
      else if s.within r then pure (s!"{upper d}::new({r.show}::from({x}))", pPost)
      else pure (s!"{r.show}::try_from({x}).ok().and_then({upper d}::new)", pPost)
    | none => .error s!"no domain `{d}`"
  | .len s => do
    let o ← pe c s
    match ← c.ty s with
    | .arr _ n => pure (s!"{n}{(lenRep n).show}", pPost)
    | _ => pure (s!"{recv c s o}.length()", pPost)
  | .last s => do
    let o ← pe c s
    match ← c.ty s with
    | .arr _ 0 => .error s!"function `{c.sc.fn.name}`: the last element of an empty array"
    | .arr _ (n + 1) => pure (s!"{recv c s o}[{n}]", pPost)
    | .seq t _ => pure (s!"{recv c s o}.last().unwrap_or({t.default})", pPost)
    | t => .error s!"the last element of {t.show}"
  | .push s v => do
    let o ← pe c s
    let t ← c.ty s
    match t with
    | .seq u _ =>
      let x ← coerce c v (← pe c v) u
      pure (s!"{recv c s o}.push({if byValue c.prog u then x.1 else "&" ++ wrap pUnary x})", pPost)
    | _ => .error s!"a push onto {t.show}"
  | .take s k => do
    let o ← pe c s
    pure (s!"{recv c s o}.take({← index c k (← pe c k)})", pPost)
  | .drop s k => do
    let o ← pe c s
    pure (s!"{recv c s o}.skip({← index c k (← pe c k)})", pPost)
  | .append s u => do
    let o ← pe c s
    let ou ← pe c u
    let arg := if byValue c.prog (← c.ty u) then ou.1 else "&" ++ wrap pUnary ou
    pure (s!"{recv c s o}.append({arg})", pPost)
  | .set s i v => do
    let o ← pe c s
    let ix ← index c i (← pe c i)
    match ← c.ty s with
    | .seq u _ =>
      let x ← coerce c v (← pe c v) u
      pure (s!"{recv c s o}.set({ix}, {if byValue c.prog u then x.1 else "&" ++ wrap pUnary x})", pPost)
    | .arr u _ =>
      let x ← coerce c v (← pe c v) u
      -- The array, the index and the value are bound at once, so that a
      -- binding of a `set` nested in one of them shadows none of these.
      if constIndex i then pure (s!"\{ let (mut a_, v_) = ({o.1}, {x.1}); a_[{ix}] = v_; a_ }", pPost)
      else pure (s!"\{ let (mut a_, i_, v_) = ({o.1}, {ix}, {x.1}); " ++
        "if let Some(x_) = a_.get_mut(i_) { *x_ = v_; } a_ }", pPost)
    | t => .error s!"an element set in {t.show}"
  | .call f args => do
    let g ← c.fn f
    let os ← peAll c args
    let xs ← (g.params.zip (args.zip os)).mapM fun ((_, t), (a, o)) => do
      let x ← coerce c a o t
      pure (if byValue c.prog t then x.1
            else match a with
              | .var n => if c.refs.contains n then lower n else "&" ++ wrap pUnary x
              | _ => "&" ++ wrap pUnary x)
    let ev := if takesEvent c.prog f then ["event"] else []
    pure (s!"self.{lower f}({", ".intercalate (ev ++ xs)})", pPost)
  | .match_ s arms => do
    let o ← pe c s
    let t ← c.ty s
    let names ← armNamesOf c t
    let texts ← peArms c t names arms
    pure (s!"match {scrutinee s o} \{ {", ".intercalate texts} }", pLow)

/-- The Rust of expressions, in order. -/
def peAll (c : Ctx) : List Expr → M (List Out)
  | [] => pure []
  | e :: es => do pure ((← pe c e) :: (← peAll c es))

/-- The arms of an expression `match` on a value of `t`, of `left` the
names no arm before matches. -/
def peArms (c : Ctx) (t : Ty) (left : List String) : List Arm → M (List String)
  | [] => pure []
  | .mk name binds body :: rest => do
    let now := newlyMatched left name
    if now.isEmpty then peArms c t left rest else
    let sc ← Check.bindArm c.sc t name binds
    let inner : Ctx := { c with sc, refs := c.refs.filter (!binds.contains ·) }
    let pat ← armPattern c t name now binds (body.names ·)
    let ob ← pe inner body
    pure (s!"{pat} => {ob.1}" :: (← peArms c t (left.filter (!now.contains ·)) rest))
end

end UltrastateGraph.Emit
