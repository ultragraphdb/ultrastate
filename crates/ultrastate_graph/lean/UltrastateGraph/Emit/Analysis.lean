-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Uses
import UltrastateGraph.Emit.Names

/-!
What the printer needs to know of a program beyond its syntax: which
locals a block names, which functions take the event and the outbox, and
how large each type is in Rust, which decides whether it is passed by
value or by reference.
-/

namespace UltrastateGraph.Core

mutual
/-- Whether an expression reads the local `n`. A local of the same name
bound inside it counts as `n`, so the answer errs towards naming. -/
def Expr.names (n : String) : Expr → Bool
  | .var m => m == n
  | .bool _ | .num _ _ | .state | .event | .none_ _ | .empty _ _ => false
  | .field e _ | .not e | .some_ e | .fill e _ | .widen e _ | .narrow e _ | .len e | .last e =>
    e.names n
  | .index a b | .bin _ a b | .push a b | .take a b | .drop a b | .append a b => a.names n || b.names n
  | .ite a b c | .set a b c => a.names n || b.names n || c.names n
  | .record _ args | .variant _ _ args | .call _ args => Expr.namesAny n args
  | .match_ s arms => s.names n || Arm.namesAny n arms

/-- Whether any of the expressions names the local `n`. -/
def Expr.namesAny (n : String) : List Expr → Bool
  | [] => false
  | e :: es => e.names n || Expr.namesAny n es

/-- Whether any arm's body names the local `n`. -/
def Arm.namesAny (n : String) : List Arm → Bool
  | [] => false
  | .mk _ _ e :: as => e.names n || Arm.namesAny n as
end

/-- Whether an index of a place names the local `n`; a place that is `n`
or lies in it writes `n`, and does not read it. -/
def Place.names (n : String) : Place → Bool
  | .var _ | .state => false
  | .field p _ => p.names n
  | .index p i => p.names n || i.names n

mutual
/-- Whether a statement reads the local `n`. -/
def Stmt.names (n : String) : Stmt → Bool
  | .let_ _ _ _ e | .emit e => e.names n
  | .assign p e => p.names n || e.names n
  | .ite c yes no => c.names n || Stmt.namesAny n yes || Stmt.namesAny n no
  | .for_ _ _ body | .ghost body => Stmt.namesAny n body
  | .call _ args => Expr.namesAny n args
  | .match_ s cases => s.names n || Case.namesAny n cases

/-- Whether any of the statements names the local `n`. -/
def Stmt.namesAny (n : String) : List Stmt → Bool
  | [] => false
  | s :: ss => s.names n || Stmt.namesAny n ss

/-- Whether any case's body names the local `n`. -/
def Case.namesAny (n : String) : List Case → Bool
  | [] => false
  | .mk _ _ body :: ks => Stmt.namesAny n body || Case.namesAny n ks
end

/-- The local a place lies in, if any. -/
def Place.local? : Place → Option String
  | .var n => some n
  | .state => none
  | .field p _ | .index p _ => p.local?

mutual
/-- Whether a statement assigns to the local `n`, or to a part of it. -/
def Stmt.assigns (n : String) : Stmt → Bool
  | .assign p _ => p.local? == some n
  | .ite _ yes no => Stmt.assignsAny n yes || Stmt.assignsAny n no
  | .for_ _ _ body | .ghost body => Stmt.assignsAny n body
  | .match_ _ cases => Case.assignsAny n cases
  | .let_ _ _ _ _ | .emit _ | .call _ _ => false

/-- Whether any of the statements assigns to the local `n`. -/
def Stmt.assignsAny (n : String) : List Stmt → Bool
  | [] => false
  | s :: ss => s.assigns n || Stmt.assignsAny n ss

/-- Whether any case's body assigns to the local `n`. -/
def Case.assignsAny (n : String) : List Case → Bool
  | [] => false
  | .mk _ _ body :: ks => Stmt.assignsAny n body || Case.assignsAny n ks
end

mutual
/-- Whether a statement emits. -/
def Stmt.emits : Stmt → Bool
  | .emit _ => true
  | .ite _ yes no => Stmt.emitsAny yes || Stmt.emitsAny no
  | .for_ _ _ body | .ghost body => Stmt.emitsAny body
  | .match_ _ cases => Case.emitsAny cases
  | .let_ _ _ _ _ | .assign _ _ | .call _ _ => false

/-- Whether any of the statements emits. -/
def Stmt.emitsAny : List Stmt → Bool
  | [] => false
  | s :: ss => s.emits || Stmt.emitsAny ss

/-- Whether any case's body emits. -/
def Case.emitsAny : List Case → Bool
  | [] => false
  | .mk _ _ body :: ks => Stmt.emitsAny body || Case.emitsAny ks
end

end UltrastateGraph.Core

namespace UltrastateGraph.Emit

open UltrastateGraph.Core

/-- Whether function `fn` emits, or calls an action that does, looking at
most `k` calls deep. -/
def emitsFrom (p : Prog) : Nat → String → Bool
  | 0, _ => false
  | k + 1, fn =>
    match p.fn? fn with
    | some f => f.kind == .action &&
        (Stmt.emitsAny f.body || f.uses.any fun
          | .call g => emitsFrom p k g
          | .event => false)
    | none => false

/-- Whether a generated function takes the event: whether it names
`event`, or calls a function that does. -/
def takesEvent (p : Prog) (fn : String) : Bool :=
  p.readsEvent fn

/-- Whether a generated function takes the outbox: whether it is an action
that emits, or calls an action that does. -/
def takesOutbox (p : Prog) (fn : String) : Bool :=
  emitsFrom p (p.fns.length + 1) fn

/-- `x` rounded up to a multiple of `a`. -/
def roundUp (x a : Nat) : Nat :=
  if a == 0 then x else (x + a - 1) / a * a

/-- The size and the alignment of fields laid out as Rust lays out a
struct: the sum of their sizes rounded up to the largest alignment. -/
def structLayout (fs : List (Nat × Nat)) : Nat × Nat :=
  let a := fs.foldl (fun m f => max m f.2) 1
  (roundUp (fs.foldl (fun s f => s + f.1) 0) a, a)

/-- An upper bound on the size of a type in Rust, with its alignment,
looking `k` declarations deep: exact for integers, booleans, arrays and
structs, and for an enumeration or an option one alignment more than its
largest payload. -/
def layoutN (p : Prog) : Nat → Ty → Nat × Nat
  | 0, _ => (0, 1)
  | k + 1, t =>
    match t with
    | .bool => (1, 1)
    | .int r => (r.bits / 8, r.bits / 8)
    | .dom d =>
      match (p.domain? d).bind (·.rep?) with
      | some r => (r.bits / 8, r.bits / 8)
      | none => (8, 8)
    | .record r =>
      match p.record? r with
      | some d => structLayout ((d.fields.filter (!d.isGhost ·.1)).map (layoutN p k ·.2))
      | none => (0, 1)
    | .enum e =>
      match p.enum? e with
      | some d =>
        let vs := d.variants.map fun v => structLayout (v.fields.map (layoutN p k ·.2))
        let a := vs.foldl (fun m v => max m v.2) 1
        (roundUp (vs.foldl (fun m v => max m v.1) 0 + a) a, a)
      | none => (0, 1)
    | .arr u n => let (s, a) := layoutN p k u; (n * s, a)
    | .seq u n =>
      let (s, a) := layoutN p k u
      let l := (lenRep n).bits / 8
      structLayout [(n * s, a), (l, l)]
    | .opt u => let (s, a) := layoutN p k u; (roundUp (s + a) a, a)

/-- An upper bound on the size of a type in Rust, in bytes. -/
def rustSize (p : Prog) (t : Ty) : Nat :=
  (layoutN p (p.records.length + p.enums.length + t.depth + 8) t).1

/-- Whether a value of `t` is passed by value: whether it is at most 256
bytes, the size above which Clippy asks for a reference. Every type is
`Copy`, and a reference to one of at most 8 bytes is what Clippy refuses
on the other side, so every type passed by reference is larger. -/
def byValue (p : Prog) (t : Ty) : Bool :=
  rustSize p t ≤ 256

end UltrastateGraph.Emit
