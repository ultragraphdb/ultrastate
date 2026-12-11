-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Syntax

/-!
`Core.eval`, the meaning of a program: a total function from a
function's name, the state, the event and the arguments to the state
after, the outputs and the result, or the fault that stopped it.

Each function's meaning is built from the meanings of the functions
before it, so a call reaches only those and nothing recurses. Every way a
step could fail in Rust is a `Fault`, named by the obligation (G3) that
rules it out. A fault `type_` is a program `Core.check` refuses, or a call
of `Core.eval` on a state or an event that is no value of its type.
-/

namespace UltrastateGraph.Core

/-- Why a step stopped, and in which function. -/
inductive Fault where
  /-- An integer outside the representation printed for it (G3.1). -/
  | overflow (fn : String)
  /-- An index outside its array or sequence (G3.2). -/
  | index (fn : String)
  /-- A divisor or a modulus of zero (G3.3). -/
  | divZero (fn : String)
  /-- A shift not narrower than its operand (G3.4). -/
  | shift (fn : String)
  /-- A value assigned outside its domain or its record's relation (G3.5). -/
  | domain (fn : String)
  /-- A sequence operation outside the sequence's length or capacity, or
  the outbox past its capacity (G3.6). -/
  | capacity (fn : String)
  /-- A `match` with no arm for its value (G3.7). -/
  | noArm (fn : String)
  /-- A program `Core.check` refuses, or a state or an event that is no
  value of its type. -/
  | type_ (fn : String) (what : String)
  /-- A fault inside a ghost update, which erasing ghost fields erases. -/
  | ghost (fault : Fault)
  deriving Repr, DecidableEq, Inhabited

/-- The obligation of G3 a fault breaks. -/
def Fault.obligation : Fault → String
  | .overflow _ => "G3.1, every intermediate value within its representation"
  | .index _ => "G3.2, every index within its array's length"
  | .divZero _ => "G3.3, every divisor and modulus not zero"
  | .shift _ => "G3.4, every shift narrower than its operand"
  | .domain _ => "G3.5, every value assigned to a domain or a record in it"
  | .capacity _ => "G3.6, every sequence operation within its length and capacity"
  | .noArm _ => "G3.7, every match exhaustive"
  | .type_ _ what => s!"Core.check: {what}"
  | .ghost f => f.obligation

/-- The function a fault stopped in. -/
def Fault.fn : Fault → String
  | .overflow f | .index f | .divZero f | .shift f | .domain f | .capacity f | .noArm f | .type_ f _ => f
  | .ghost f => f.fn

/-- A local: its name, whether it may be assigned, its type if it may,
and its value. -/
structure Local where
  name : String
  mutable : Bool
  ty : Option Ty
  val : Val
  deriving Repr, Inhabited

/-- What a step runs in: the state, the event, the locals (the innermost
first) and the outputs emitted so far. -/
structure Env where
  state : Val
  event : Val
  locals : List Local := []
  out : List Val := []
  deriving Repr, Inhabited

/-- The local named `name`, the innermost. -/
def Env.find? (env : Env) (name : String) : Option Local :=
  env.locals.find? (·.name == name)

/-- `env` with an immutable local. -/
def Env.bind (env : Env) (name : String) (v : Val) : Env :=
  { env with locals := ⟨name, false, none, v⟩ :: env.locals }

/-- `env` with the locals bound in a block left out, `n` being how many
were bound outside it. -/
def Env.trim (env : Env) (n : Nat) : Env :=
  { env with locals := env.locals.drop (env.locals.length - n) }

/-- A function's meaning: the environment it is called in and its
arguments, to the environment after and its result. -/
abbrev Sem := Env → List Val → Except Fault (Env × Option Val)

/-- The meanings of the functions a function may call, by name. -/
abbrev Table := String → Option Sem

/-- What an expression is evaluated in: the program, the meanings of the
functions it may call, and the name of the function evaluated. -/
structure Ctx where
  prog : Prog
  fns : Table
  fn : String

/-- The element at position `i`, counting the first of `xs` as `k`: each
element compared with `i` in turn, so that a symbolic `i` leaves a
condition on each element and the list itself concrete. -/
def getFrom (i : Nat) : Nat → List Val → Option Val
  | _, [] => none
  | k, x :: xs => if i = k then some x else getFrom i (k + 1) xs

/-- The elements with the one at position `i` replaced by `v`, counting the
first of `xs` as `k`: the list keeps its length, each element under its
own condition. -/
def setFrom (i : Nat) (v : Val) : Nat → List Val → List Val
  | _, [] => []
  | k, x :: xs => (if i = k then v else x) :: setFrom i v (k + 1) xs

/-- The position of the field named `f`. -/
def fieldIdx (f : String) : List (String × Ty) → Option Nat
  | [] => none
  | (g, _) :: gs => if g == f then some 0 else (fieldIdx f gs).map (· + 1)

/-- The values of a record's fields, of `fs` the fields of `d` still
unmatched, without those of ghost fields; values past the declared fields
are kept. -/
def RecDecl.visibleOf (d : RecDecl) : List (String × Ty) → List Val → List Val
  | (f, _) :: fs, v :: vs => if d.isGhost f then d.visibleOf fs vs else v :: d.visibleOf fs vs
  | [], vs => vs
  | _ :: _, [] => []

/-- A count of `n` held in the narrowest representation of `0` to `most`. -/
def countOf (n most : Nat) : Val :=
  .int n ((Rep.narrowest 0 most).getD .u64)

/-- The locals an arm named `name` binds to `binds`, if it matches `v`:
`_` matches every value, `None` and `Some` an option's. -/
def armBinds (name : String) (binds : List String) (v : Val) : Option (List (String × Val)) :=
  if name == "_" then some []
  else match v with
    | .variant n fs => if n == name then some (binds.zip fs) else none
    | .opt none => if name == "None" then some [] else none
    | .opt (some x) => if name == "Some" then some (binds.zip [x]) else none
    | _ => none

/-- The local a field or an element of which a place is, if any. -/
def Place.inLocal? : Place → Option String
  | .field (.var n) _ | .index (.var n) _ => some n
  | .field p _ | .index p _ => p.inLocal?
  | .var _ | .state => none

namespace Ctx

variable (c : Ctx)

/-- A fault of `Core.check`'s kind. -/
def type_ {α : Type} (what : String) : Except Fault α :=
  .error (.type_ c.fn what)

/-- `x` held in `r`, or an overflow. -/
def fit (x : Int) (r : Rep) : Except Fault Val :=
  if r.holds x then .ok (.int x r) else .error (.overflow c.fn)

/-- The value of an integer operator on `x` and `y`, both held in `r`. -/
def arith (op : BinOp) (x y : Int) (r : Rep) : Except Fault Val :=
  match op with
  | .add => c.fit (x + y) r
  | .sub => c.fit (x - y) r
  | .mul => c.fit (x * y) r
  | .div => if !r.unsigned then c.type_ "`/` of signed integers"
      else if y = 0 then .error (.divZero c.fn) else .ok (.int (x.tdiv y) r)
  | .rem => if !r.unsigned then c.type_ "`%` of signed integers"
      else if y = 0 then .error (.divZero c.fn) else .ok (.int (x.tmod y) r)
  | .band => .ok (.int (r.ofBits (r.toBits x &&& r.toBits y)) r)
  | .bor => .ok (.int (r.ofBits (r.toBits x ||| r.toBits y)) r)
  | .bxor => .ok (.int (r.ofBits (r.toBits x ^^^ r.toBits y)) r)
  | .lt => .ok (.bool (decide (x < y)))
  | .le => .ok (.bool (decide (x ≤ y)))
  | .eq => .ok (.bool (decide (x = y)))
  | .ne => .ok (.bool (decide (x ≠ y)))
  | .ge => .ok (.bool (decide (x ≥ y)))
  | .gt => .ok (.bool (decide (x > y)))
  | .min => .ok (.int (min x y) r)
  | .max => .ok (.int (max x y) r)
  | .shl | .shr | .and | .or => c.type_ "an operator of integers"

/-- The integers of a record's fields, in order, each with its
representation; none if a field is no integer. -/
def ints : List Val → Option (List (Int × Rep))
  | [] => some []
  | .int x r :: vs => (ints vs).map ((x, r) :: ·)
  | _ :: _ => none

/-- Two records of integer fields compared field by field, the first
field first. -/
def lex : List (Int × Rep) → List (Int × Rep) → Ordering
  | (x, _) :: xs, (y, _) :: ys => if x < y then .lt else if y < x then .gt else lex xs ys
  | [], [] => .eq
  | [], _ :: _ => .lt
  | _ :: _, [] => .gt

/-- Whether a comparison holds of an ordering. -/
def holds (op : BinOp) (o : Ordering) : Except Fault Val :=
  match op with
  | .lt => .ok (.bool (o == .lt))
  | .le => .ok (.bool (o != .gt))
  | .eq => .ok (.bool (o == .eq))
  | .ne => .ok (.bool (o != .eq))
  | .ge => .ok (.bool (o != .lt))
  | .gt => .ok (.bool (o == .gt))
  | _ => c.type_ "an operator of records"

/-- The values of the fields of a record named `n` that are no ghost
fields. -/
def visible (n : String) (vs : List Val) : List Val :=
  match c.prog.record? n with
  | some d => d.visibleOf d.fields vs
  | none => vs

/-- The value of a binary operator on two values, both evaluated. A shift's
amount may be held in any representation; every other integer operator
takes two integers of one. Records of integer fields compare in their
fields' order, ghost fields left out. -/
def binop (op : BinOp) (a b : Val) : Except Fault Val :=
  match op, a, b with
  | op, .record n vs, .record m ws =>
    match ints (c.visible n vs), ints (c.visible m ws) with
    | some xs, some ys =>
      if n == m && xs.map (·.2) == ys.map (·.2) then c.holds op (lex xs ys)
      else c.type_ "a comparison of two records of different types"
    | _, _ => c.type_ "a comparison of records with fields that are no integers"
  | .shl, .int x r, .int s _ =>
    if s < 0 ∨ s ≥ r.bits then .error (.shift c.fn) else c.fit (x * 2 ^ s.toNat) r
  | .shr, .int x r, .int s _ =>
    if s < 0 ∨ s ≥ r.bits then .error (.shift c.fn) else .ok (.int (x.fdiv (2 ^ s.toNat : Nat)) r)
  | .eq, .bool x, .bool y => .ok (.bool (x == y))
  | .ne, .bool x, .bool y => .ok (.bool (x != y))
  | op, .int x r, .int y s => if r = s then c.arith op x y r else c.type_ "integers of two representations"
  | _, _, _ => c.type_ "an operator's operands"

/-- The relation's variables, from a record's integer fields that are no
ghost fields. -/
def relEnv (d : RecDecl) (vs : List Val) (name : String) : Int :=
  if d.isGhost name then 0 else
  match (d.fields.zip vs).find? (·.1.1 == name) with
  | some (_, .int x _) => x
  | _ => 0

/-- Whether `v` is a value of `t`, looking `n` levels deep: each integer of
a domain in it, each record satisfying its relation, each sequence within
its capacity. A record's ghost fields are not looked into. -/
def conformsN : Nat → Ty → Val → Bool
  | 0, _, _ => false
  | n + 1, t, v =>
    match t, v with
    | .bool, .bool _ => true
    | .int r, .int x s => r == s && r.holds x
    | .dom d, .int x r =>
      match c.prog.domain? d with
      | some dom => dom.rep? == some r && dom.mem x
      | none => false
    | .record name, .record name' vs =>
      match c.prog.record? name with
      | some decl =>
        name == name' && decl.fields.length == vs.length &&
          ((decl.fields.filter (!decl.isGhost ·.1)).zip (decl.visibleOf decl.fields vs)).all
            (fun (f, v) => conformsN n f.2 v) &&
          decl.rel.eval (relEnv decl vs)
      | none => false
    | .enum e, .variant name vs =>
      match c.prog.enum? e with
      | some decl =>
        match decl.variants.find? (·.name == name) with
        | some var =>
          var.fields.length == vs.length && (var.fields.zip vs).all (fun (f, v) => conformsN n f.2 v)
        | none => false
      | none => false
    | .arr t len, .arr vs => vs.length == len && vs.all (conformsN n t)
    | .seq t cap, .seq cap' vs => cap == cap' && decide (vs.length ≤ cap) && vs.all (conformsN n t)
    | .opt _, .opt none => true
    | .opt t, .opt (some v) => conformsN n t v
    | _, _ => false

/-- The deepest a type is written. -/
def _root_.UltrastateGraph.Core.Ty.depth : Ty → Nat
  | .arr t _ | .seq t _ | .opt t => t.depth + 1
  | _ => 1

/-- Deep enough for any value of the program: every type unfolded through
every declaration once. -/
def depth : Nat :=
  let fields := c.prog.records.flatMap (·.fields) ++
    c.prog.enums.flatMap (fun e => e.variants.flatMap (·.fields))
  let deepest := fields.foldl (fun m f => max m f.2.depth) 1
  deepest * (c.prog.records.length + c.prog.enums.length + 1) + 1

/-- Whether `v` is a value of `t`. -/
def conforms (t : Ty) (v : Val) : Bool :=
  c.conformsN (c.depth + t.depth) t v

/-- `v`, if it is a value of `t`; a fault of G3.5 otherwise. -/
def conform (t : Ty) (v : Val) : Except Fault Val :=
  if c.conforms t v then .ok v else .error (.domain c.fn)

/-- The field `f` of a record. -/
def field (v : Val) (f : String) : Except Fault Val :=
  match v with
  | .record name vs =>
    match c.prog.record? name with
    | some decl =>
      match ((decl.fields.zip vs).find? (·.1.1 == f)) with
      | some (_, x) => .ok x
      | none => c.type_ s!"no field `{f}` in `{name}`"
    | none => c.type_ s!"no record `{name}`"
  | _ => c.type_ s!"field `{f}` of a value that is no record"

/-- A record with its field `f` replaced by `x`. -/
def setField (v : Val) (f : String) (x : Val) : Except Fault Val :=
  match v with
  | .record name vs =>
    match c.prog.record? name with
    | some decl =>
      match fieldIdx f decl.fields with
      | some i => .ok (.record name (vs.set i x))
      | none => c.type_ s!"no field `{f}` in `{name}`"
    | none => c.type_ s!"no record `{name}`"
  | _ => c.type_ s!"field `{f}` of a value that is no record"

/-- The elements of an array or a sequence. -/
def elems (v : Val) : Except Fault (List Val) :=
  match v with
  | .arr vs | .seq _ vs => .ok vs
  | _ => c.type_ "elements of a value that is no array or sequence"

/-- The position an index names, if it is one of `n`. -/
def pos (i : Val) (n : Nat) : Except Fault Nat :=
  match i with
  | .int x _ => if 0 ≤ x ∧ x < n then .ok x.toNat else .error (.index c.fn)
  | _ => c.type_ "an index that is no integer"

/-- The element at `i`. -/
def at_ (v i : Val) : Except Fault Val := do
  let vs ← c.elems v
  let k ← c.pos i vs.length
  match getFrom k 0 vs with
  | some x => .ok x
  | none => .error (.index c.fn)

/-- An array or a sequence with its element at `i` replaced by `x`. -/
def setAt (v i x : Val) : Except Fault Val := do
  let vs ← c.elems v
  let k ← c.pos i vs.length
  match v with
  | .seq cap _ => .ok (.seq cap (setFrom k x 0 vs))
  | _ => .ok (.arr (setFrom k x 0 vs))

/-- A sequence's capacity and elements. -/
def seq (v : Val) : Except Fault (Nat × List Val) :=
  match v with
  | .seq cap vs => .ok (cap, vs)
  | _ => c.type_ "a sequence's operation on a value that is no sequence"

/-- A length `k` of at most `n`. -/
def upTo (k : Val) (n : Nat) : Except Fault Nat :=
  match k with
  | .int x _ => if 0 ≤ x ∧ x ≤ n then .ok x.toNat else .error (.capacity c.fn)
  | _ => c.type_ "a length that is no integer"

/-- The length of an array or a sequence. -/
def len (v : Val) : Except Fault Val :=
  match v with
  | .arr vs => .ok (countOf vs.length vs.length)
  | .seq cap vs => .ok (countOf vs.length cap)
  | _ => c.type_ "the length of a value that is no array or sequence"

/-- The last element of an array or a sequence. -/
def last (v : Val) : Except Fault Val := do
  let vs ← c.elems v
  match vs.getLast? with
  | some x => .ok x
  | none => .error (.index c.fn)

/-- `x` appended to a sequence. -/
def push (s x : Val) : Except Fault Val := do
  let (cap, vs) ← c.seq s
  if vs.length < cap then .ok (.seq cap (vs ++ [x])) else .error (.capacity c.fn)

/-- The first `k` elements of a sequence. -/
def take (s k : Val) : Except Fault Val := do
  let (cap, vs) ← c.seq s
  let n ← c.upTo k vs.length
  .ok (.seq cap (vs.take n))

/-- A sequence without its first `k` elements. -/
def drop (s k : Val) : Except Fault Val := do
  let (cap, vs) ← c.seq s
  let n ← c.upTo k vs.length
  .ok (.seq cap (vs.drop n))

/-- One sequence followed by another, within the first's capacity. -/
def append (s t : Val) : Except Fault Val := do
  let (cap, vs) ← c.seq s
  let (_, ws) ← c.seq t
  if vs.length + ws.length ≤ cap then .ok (.seq cap (vs ++ ws)) else .error (.capacity c.fn)

/-- An integer held in the wider representation `r`. -/
def widen (v : Val) (r : Rep) : Except Fault Val :=
  match v with
  | .int x s => if s.within r then .ok (.int x r) else c.type_ "a widening to a narrower representation"
  | _ => c.type_ "a widening of a value that is no integer"

/-- An integer as a value of the domain `d`, if it lies in it. -/
def narrow (v : Val) (d : String) : Except Fault Val :=
  match v, c.prog.domain? d with
  | .int x _, some dom =>
    match dom.rep? with
    | some r => .ok (.opt (if dom.mem x then some (.int x r) else none))
    | none => c.type_ s!"domain `{d}` has no representation"
  | _, some _ => c.type_ "a narrowing of a value that is no integer"
  | _, none => c.type_ s!"no domain `{d}`"

/-- A function's meaning, by its name. -/
def sem? (f : String) : Option Sem :=
  c.fns f

end Ctx

/-- `env` with `binds`, each an immutable local. -/
def Env.bindAll (env : Env) (binds : List (String × Val)) : Env :=
  binds.foldl (fun e (n, v) => e.bind n v) env

mutual
/-- The value of an expression. -/
def evalE (c : Ctx) (env : Env) : Expr → Except Fault Val
  | .bool b => .ok (.bool b)
  | .num x r => c.fit x r
  | .var n =>
    match env.find? n with
    | some l => .ok l.val
    | none => c.type_ s!"no local `{n}`"
  | .state => .ok env.state
  | .event => .ok env.event
  | .field e f => do c.field (← evalE c env e) f
  | .index e i => do c.at_ (← evalE c env e) (← evalE c env i)
  | .bin .and a b => do
    match ← evalE c env a with
    | .bool false => .ok (.bool false)
    | .bool true => evalE c env b
    | _ => c.type_ "`&&` of a value that is no boolean"
  | .bin .or a b => do
    match ← evalE c env a with
    | .bool true => .ok (.bool true)
    | .bool false => evalE c env b
    | _ => c.type_ "`||` of a value that is no boolean"
  | .bin op a b => do c.binop op (← evalE c env a) (← evalE c env b)
  | .not e => do
    match ← evalE c env e with
    | .bool b => .ok (.bool !b)
    | _ => c.type_ "`!` of a value that is no boolean"
  | .ite cnd yes no => do
    match ← evalE c env cnd with
    | .bool true => evalE c env yes
    | .bool false => evalE c env no
    | _ => c.type_ "a condition that is no boolean"
  | .record n args => do c.conform (.record n) (.record n (← evalEs c env args))
  | .variant e n args => do c.conform (.enum e) (.variant n (← evalEs c env args))
  | .none_ _ => .ok (.opt none)
  | .some_ e => do .ok (.opt (some (← evalE c env e)))
  | .fill e n => do .ok (.arr (List.replicate n (← evalE c env e)))
  | .empty _ cap => .ok (.seq cap [])
  | .widen e r => do c.widen (← evalE c env e) r
  | .narrow e d => do c.narrow (← evalE c env e) d
  | .len s => do c.len (← evalE c env s)
  | .last s => do c.last (← evalE c env s)
  | .push s v => do c.push (← evalE c env s) (← evalE c env v)
  | .take s k => do c.take (← evalE c env s) (← evalE c env k)
  | .drop s k => do c.drop (← evalE c env s) (← evalE c env k)
  | .append s t => do c.append (← evalE c env s) (← evalE c env t)
  | .set s i v => do c.setAt (← evalE c env s) (← evalE c env i) (← evalE c env v)
  | .call f args => do
    let vs ← evalEs c env args
    match c.sem? f with
    | some sem =>
      match ← sem env vs with
      | (_, some v) => .ok v
      | (_, none) => c.type_ s!"`{f}` returns nothing"
    | none => c.type_ s!"no function `{f}` before `{c.fn}`"
  | .match_ s arms => do evalArms c env (← evalE c env s) arms

/-- The values of expressions, in order. -/
def evalEs (c : Ctx) (env : Env) : List Expr → Except Fault (List Val)
  | [] => .ok []
  | e :: es => do
    let v ← evalE c env e
    let vs ← evalEs c env es
    .ok (v :: vs)

/-- The value of an arm's body if the arm matches `v`. -/
def evalArm (c : Ctx) (env : Env) (v : Val) : Arm → Option (Except Fault Val)
  | .mk name binds body =>
    (armBinds name binds v).map fun bs => evalE c (env.bindAll bs) body

/-- The value of the first arm that matches `v`. -/
def evalArms (c : Ctx) (env : Env) (v : Val) : List Arm → Except Fault Val
  | [] => .error (.noArm c.fn)
  | a :: as =>
    match evalArm c env v a with
    | some r => r
    | none => evalArms c env v as
end

namespace Ctx

variable (c : Ctx)

/-- The type of a place. -/
def placeTy (env : Env) : Place → Except Fault Ty
  | .var n =>
    match env.find? n with
    | some ⟨_, true, some t, _⟩ => .ok t
    | some _ => c.type_ s!"`{n}` is not mutable"
    | none => c.type_ s!"no local `{n}`"
  | .state => .ok (.record c.prog.state)
  | .field p f => do
    match ← placeTy env p with
    | .record r =>
      match c.prog.record? r with
      | some decl =>
        match decl.fields.find? (·.1 == f) with
        | some (_, t) => .ok t
        | none => c.type_ s!"no field `{f}` in `{r}`"
      | none => c.type_ s!"no record `{r}`"
    | _ => c.type_ s!"field `{f}` of a place that is no record"
  | .index p _ => do
    match ← placeTy env p with
    | .arr t _ | .seq t _ => .ok t
    | _ => c.type_ "an index into a place that is no array or sequence"

/-- The value at a place. -/
def read (env : Env) : Place → Except Fault Val
  | .var n =>
    match env.find? n with
    | some l => .ok l.val
    | none => c.type_ s!"no local `{n}`"
  | .state => .ok env.state
  | .field p f => do c.field (← read env p) f
  | .index p i => do c.at_ (← read env p) (← evalE c env i)

/-- `env` with `v` at a place, unchecked. -/
def write (env : Env) : Place → Val → Except Fault Env
  | .var n, v =>
    if (env.find? n).isSome then
      let rec go : List Local → List Local
        | [] => []
        | l :: ls => if l.name == n then { l with val := v } :: ls else l :: go ls
      .ok { env with locals := go env.locals }
    else c.type_ s!"no local `{n}`"
  | .state, v => .ok { env with state := v }
  | .field p f, v => do write env p (← c.setField (← c.read env p) f v)
  | .index p i, v => do write env p (← c.setAt (← c.read env p) (← evalE c env i) v)

/-- `env`, if the local place `p` lies inside, if any, is a value of its
type, relation included (G3.5). -/
def recheck (env : Env) (p : Place) : Except Fault Env :=
  match p.inLocal? with
  | some n =>
    match env.find? n with
    | some ⟨_, _, some t, w⟩ => do let _ ← c.conform t w; .ok env
    | _ => .ok env
  | none => .ok env

/-- `env` with `v` assigned to a place, if `v` is a value of the place's
type and, for a place inside a local, the local after is a value of its
type (G3.5). -/
def assign (env : Env) (p : Place) (v : Val) : Except Fault Env := do
  let t ← c.placeTy env p
  let v ← c.conform t v
  let after ← c.write env p v
  c.recheck after p

/-- `env` with `v` emitted, within the outbox's capacity (G3.6). -/
def emit (env : Env) (v : Val) : Except Fault Env :=
  if env.out.length < c.prog.outbox then .ok { env with out := env.out ++ [v] }
  else .error (.capacity c.fn)

end Ctx

mutual
/-- The environment after a statement. -/
def step (c : Ctx) (env : Env) : Stmt → Except Fault Env
  | .let_ n t m e => do
    let v ← c.conform t (← evalE c env e)
    .ok { env with locals := ⟨n, m, some t, v⟩ :: env.locals }
  | .assign p e => do c.assign env p (← evalE c env e)
  | .ite cnd yes no => do
    match ← evalE c env cnd with
    | .bool true => .ok ((← exec c env yes).trim env.locals.length)
    | .bool false => .ok ((← exec c env no).trim env.locals.length)
    | _ => c.type_ "a condition that is no boolean"
  | .for_ n d body =>
    match c.prog.domain? d, (c.prog.domain? d).bind (·.rep?) with
    | some dom, some r =>
      dom.values.foldlM (init := env) fun e x => do
        .ok ((← exec c (e.bind n (.int x r)) body).trim e.locals.length)
    | _, _ => c.type_ s!"no domain `{d}` to run over"
  | .emit e => do c.emit env (← evalE c env e)
  | .call f args => do
    let vs ← evalEs c env args
    match c.sem? f with
    | some sem => do
      let (after, _) ← sem env vs
      .ok { after with locals := env.locals }
    | none => c.type_ s!"no function `{f}` before `{c.fn}`"
  | .match_ s cases => do runCases c env (← evalE c env s) cases
  | .ghost body =>
    match exec c env body with
    | .ok e => .ok (e.trim env.locals.length)
    | .error f => .error (.ghost f)

/-- The environment after statements, in order. -/
def exec (c : Ctx) (env : Env) : List Stmt → Except Fault Env
  | [] => .ok env
  | s :: ss => do exec c (← step c env s) ss

/-- The environment after a case's body if the case matches `v`. -/
def runCase (c : Ctx) (env : Env) (v : Val) : Case → Option (Except Fault Env)
  | .mk name binds body =>
    (armBinds name binds v).map fun bs => do
      .ok ((← exec c (env.bindAll bs) body).trim env.locals.length)

/-- The environment after the first case that matches `v`. -/
def runCases (c : Ctx) (env : Env) (v : Val) : List Case → Except Fault Env
  | [] => .error (.noArm c.fn)
  | k :: ks =>
    match runCase c env v k with
    | some r => r
    | none => runCases c env v ks
end

/-- `env` with each argument bound to its parameter, if it is a value of
the parameter's type. -/
def Ctx.bindParams (c : Ctx) (env : Env) : List (String × Ty) → List Val → Except Fault Env
  | (n, t) :: ps, a :: as => do c.bindParams (env.bind n (← c.conform t a)) ps as
  | _, _ => .ok env

/-- A function's meaning, given the meanings of the functions before it:
its arguments bound to its parameters, its body run, an action's state
held to its record (G3.5), and its result evaluated. -/
def Fn.sem (p : Prog) (before : Table) (f : Fn) : Sem := fun env args =>
  let c : Ctx := { prog := p, fns := before, fn := f.name }
  if args.length != f.params.length then c.type_ s!"`{f.name}` called with {args.length} arguments"
  else do
    let inner ← c.bindParams { env with locals := [] } f.params args
    let after ← exec c inner f.body
    if f.kind == .action then
      let _ ← c.conform (.record p.state) after.state
    let r ← match f.result with
      | none => pure none
      | some (t, e) => do pure (some (← c.conform t (← evalE c after e)))
    .ok ({ after with locals := env.locals }, r)

/-- The meanings of a program's functions, by name, each built from those
before it. A meaning is built only when its name is looked up. -/
def Prog.table (p : Prog) : Table :=
  p.fns.foldl (fun before f n => if n == f.name then some (f.sem p before) else before n) fun _ => none

/-- What a call of a program's function gives: the state after, the
outputs emitted and the result; or the fault that stopped it. -/
structure Outcome where
  state : Val
  out : List Val
  result : Option Val
  deriving Repr, Inhabited, BEq

/-- `Core.eval`: the function `fn` of `p` called in `state`, handling
`event`, with `args`. A state or an event that is no value of its type is
no input of the program, as Rust's types make it none; an argument that is
no value of its parameter's type is a fault `domain`, as at any call. -/
def eval (p : Prog) (fn : String) (state event : Val) (args : List Val := []) :
    Except Fault Outcome :=
  let c : Ctx := { prog := p, fns := fun _ => none, fn }
  if !c.conforms (.record p.state) state then .error (.type_ fn s!"a state that is no value of `{p.state}`")
  else if !c.conforms (.enum p.event) event then .error (.type_ fn s!"an event that is no value of `{p.event}`")
  else match p.table fn with
    | some sem => do
      let (after, r) ← sem { state, event } args
      .ok { state := after.state, out := after.out, result := r }
    | none => .error (.type_ fn s!"no function `{fn}`")

end UltrastateGraph.Core
