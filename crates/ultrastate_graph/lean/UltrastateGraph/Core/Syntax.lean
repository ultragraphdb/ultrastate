-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Domain

/-!
The syntax of `Core`: its types, declarations, values, expressions,
statements, functions and programs.
-/

namespace UltrastateGraph.Core

/-- A type. An integer of a representation is an intermediate value; a
domain's value is an integer of the domain's representation that lies in
the domain. -/
inductive Ty where
  | bool
  | int (rep : Rep)
  | dom (name : String)
  | record (name : String)
  | enum (name : String)
  | arr (elem : Ty) (len : Nat)
  | seq (elem : Ty) (cap : Nat)
  | opt (elem : Ty)
  deriving Repr, DecidableEq, Inhabited

/-- A record: named fields, and a relation between its integer fields,
which every value of the record satisfies. `durable` names the fields kept
across a crash; `ghost` names the fields kept for proofs only, which only
ghost updates read and assign, and which no generated code holds. -/
structure RecDecl where
  name : String
  fields : List (String × Ty)
  rel : Pred := .true_
  durable : List String := []
  ghost : List String := []
  deriving Repr, Inhabited

/-- Whether the field named `f` is a ghost field. -/
def RecDecl.isGhost (d : RecDecl) (f : String) : Bool :=
  d.ghost.contains f

/-- A variant of an enumeration, with its fields. -/
structure Variant where
  name : String
  fields : List (String × Ty) := []
  deriving Repr, Inhabited

/-- An enumeration whose variants carry fields. -/
structure EnumDecl where
  name : String
  variants : List Variant
  deriving Repr, Inhabited

/-- A value. An integer carries the representation it is held in; a
record and a variant their names; a sequence its capacity. -/
inductive Val where
  | bool (b : Bool)
  | int (value : Int) (rep : Rep)
  | record (name : String) (fields : List Val)
  | arr (elems : List Val)
  | seq (cap : Nat) (elems : List Val)
  | opt (value : Option Val)
  | variant (name : String) (fields : List Val)
  deriving Repr, Inhabited

mutual
/-- Whether two values are equal. -/
def Val.beq : Val → Val → Bool
  | .bool a, .bool b => a == b
  | .int x r, .int y s => x == y && r == s
  | .record n vs, .record m ws => n == m && Val.beqs vs ws
  | .arr vs, .arr ws => Val.beqs vs ws
  | .seq c vs, .seq d ws => c == d && Val.beqs vs ws
  | .opt a, .opt b => Val.beqOpt a b
  | .variant n vs, .variant m ws => n == m && Val.beqs vs ws
  | _, _ => false

/-- Whether two lists of values are equal. -/
def Val.beqs : List Val → List Val → Bool
  | [], [] => true
  | a :: as, b :: bs => Val.beq a b && Val.beqs as bs
  | _, _ => false

/-- Whether two optional values are equal. -/
def Val.beqOpt : Option Val → Option Val → Bool
  | none, none => true
  | some a, some b => Val.beq a b
  | _, _ => false
end

instance : BEq Val := ⟨Val.beq⟩

/-- A binary operator, each with Rust's meaning. -/
inductive BinOp where
  | add | sub | mul | div | rem
  | band | bor | bxor | shl | shr
  | lt | le | eq | ne | ge | gt
  | and | or | min | max
  deriving Repr, DecidableEq, Inhabited

mutual
/-- An expression. -/
inductive Expr where
  /-- A boolean constant. -/
  | bool (b : Bool)
  /-- An integer constant of a representation. -/
  | num (value : Int) (rep : Rep)
  /-- A parameter or a local. -/
  | var (name : String)
  /-- The core's state. -/
  | state
  /-- The event being handled. -/
  | event
  | field (e : Expr) (name : String)
  /-- An element of an array or a sequence. -/
  | index (e i : Expr)
  | bin (op : BinOp) (a b : Expr)
  | not (e : Expr)
  | ite (c yes no : Expr)
  | record (name : String) (args : List Expr)
  | variant (enum name : String) (args : List Expr)
  | none_ (elem : Ty)
  | some_ (e : Expr)
  /-- An array of `len` copies of a value. -/
  | fill (e : Expr) (len : Nat)
  /-- An empty sequence of a capacity. -/
  | empty (elem : Ty) (cap : Nat)
  /-- An integer held in a wider representation. -/
  | widen (e : Expr) (rep : Rep)
  /-- An integer as a value of a domain, if it lies in it. -/
  | narrow (e : Expr) (dom : String)
  | len (s : Expr)
  | last (s : Expr)
  | push (s v : Expr)
  /-- The first `k` elements of a sequence. -/
  | take (s k : Expr)
  /-- A sequence without its first `k` elements. -/
  | drop (s k : Expr)
  | append (s t : Expr)
  /-- An array or a sequence with its element at `i` replaced. -/
  | set (s i v : Expr)
  /-- A call of a function that only reads. -/
  | call (fn : String) (args : List Expr)
  | match_ (scrut : Expr) (arms : List Arm)

/-- An arm of a `match`: a variant's name (`Some`, `None` for an option;
`_` for every other), the names its fields are bound to, and its body. -/
inductive Arm where
  | mk (name : String) (binds : List String) (body : Expr)
end

/-- A place a statement assigns to. -/
inductive Place where
  | var (name : String)
  | state
  | field (p : Place) (name : String)
  | index (p : Place) (i : Expr)

mutual
/-- A statement. -/
inductive Stmt where
  /-- A local of a type, for the statements after it in its block;
  `mutable` lets them assign to it. -/
  | let_ (name : String) (ty : Ty) (mutable : Bool) (e : Expr)
  | assign (p : Place) (e : Expr)
  | ite (c : Expr) (yes no : List Stmt)
  /-- The body run once for each value of a domain, in order. -/
  | for_ (name dom : String) (body : List Stmt)
  /-- An output put in the outbox. -/
  | emit (e : Expr)
  /-- A call of an action. -/
  | call (fn : String) (args : List Expr)
  | match_ (scrut : Expr) (arms : List Case)
  /-- A ghost update: a block that assigns only ghost fields and its own
  locals, emits nothing and calls no action. Erasing ghost fields erases
  it. -/
  | ghost (body : List Stmt)

/-- An arm of a `match` statement. -/
inductive Case where
  | mk (name : String) (binds : List String) (body : List Stmt)
end

/-- Whether a function only reads, or is an action, which may also assign
to the state and emit. -/
inductive FnKind where
  | reads | action
  deriving Repr, DecidableEq, Inhabited

/-- A function. Its body runs first; then its result, if it has one, is
evaluated. -/
structure Fn where
  name : String
  kind : FnKind := .reads
  params : List (String × Ty) := []
  body : List Stmt := []
  result : Option (Ty × Expr) := none
  /-- The section of the reference the function implements. -/
  ref : Option String := none

/-- A program: its declarations, the record of its state, the
enumerations of its events and outputs, how many outputs one step may
emit, and its functions. A function calls only functions before it. -/
structure Prog where
  domains : List Domain := []
  records : List RecDecl := []
  enums : List EnumDecl := []
  state : String
  event : String
  output : String
  outbox : Nat
  fns : List Fn := []

deriving instance Repr for Expr, Arm, Place, Stmt, Case, Fn, Prog

/-- The function named `name`. -/
def Prog.fn? (p : Prog) (name : String) : Option Fn :=
  p.fns.find? (·.name == name)

/-- The domain named `name`. -/
def Prog.domain? (p : Prog) (name : String) : Option Domain :=
  p.domains.find? (·.name == name)

/-- The record named `name`. -/
def Prog.record? (p : Prog) (name : String) : Option RecDecl :=
  p.records.find? (·.name == name)

/-- The enumeration named `name`. -/
def Prog.enum? (p : Prog) (name : String) : Option EnumDecl :=
  p.enums.find? (·.name == name)

/-- The names of the ghost fields of every record. -/
def Prog.ghostNames (p : Prog) : List String :=
  p.records.flatMap (·.ghost)

end UltrastateGraph.Core
