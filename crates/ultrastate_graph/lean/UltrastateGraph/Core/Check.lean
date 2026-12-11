-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Eval

/-!
`Core.check`: whether a program is one `Core` gives a meaning to. Its
declarations name what exists and refer to one another without a cycle;
every expression has a type; an integer operator takes operands of one
representation; a function that only reads assigns to no state and emits
nothing; a call reaches only a function before the caller; every `match`
has an arm for each variant (G3.7); a ghost field is read and assigned only
in a ghost update, which assigns nothing else but its own locals, emits
nothing and calls no action. A refusal names the function, or the
declaration, and what is wrong.
-/

namespace UltrastateGraph.Core

/-- A refusal: where, and what. -/
abbrev Checked (α : Type) := Except String α

/-- A representation as Rust writes it. -/
def Rep.show : Rep → String
  | .u8 => "u8" | .u16 => "u16" | .u32 => "u32" | .u64 => "u64"
  | .i8 => "i8" | .i16 => "i16" | .i32 => "i32" | .i64 => "i64"

/-- A type as a refusal names it. -/
def Ty.show : Ty → String
  | .bool => "bool"
  | .int r => r.show
  | .dom d | .record d | .enum d => d
  | .arr t n => s!"[{t.show}; {n}]"
  | .seq t n => s!"Seq<{t.show}, {n}>"
  | .opt t => s!"Option<{t.show}>"

/-- An operator as Rust writes it. -/
def BinOp.show : BinOp → String
  | .add => "+" | .sub => "-" | .mul => "*" | .div => "/" | .rem => "%"
  | .band => "&" | .bor => "|" | .bxor => "^" | .shl => "<<" | .shr => ">>"
  | .lt => "<" | .le => "<=" | .eq => "==" | .ne => "!=" | .ge => ">=" | .gt => ">"
  | .and => "&&" | .or => "||" | .min => "min" | .max => "max"

/-- Whether every name a type uses is declared. -/
def Prog.checkTy (p : Prog) (where_ : String) : Ty → Checked Unit
  | .bool | .int _ => .ok ()
  | .dom d => if (p.domain? d).isSome then .ok () else .error s!"{where_}: no domain `{d}`"
  | .record r => if (p.record? r).isSome then .ok () else .error s!"{where_}: no record `{r}`"
  | .enum e => if (p.enum? e).isSome then .ok () else .error s!"{where_}: no enumeration `{e}`"
  | .arr t _ | .seq t _ | .opt t => p.checkTy where_ t

namespace Check

/-- What an expression is typed in: the program, the function it is in,
the functions before that one, and the locals: name, type, mutable. -/
structure Scope where
  prog : Prog
  fn : Fn
  before : List Fn
  locals : List (String × Ty × Bool) := []

variable (sc : Scope)

/-- A refusal in the scope's function. -/
def fail {α : Type} (what : String) : Checked α :=
  .error s!"function `{sc.fn.name}`: {what}"

/-- Every name type `t` uses declared, or a refusal naming `what`. -/
def declared (t : Ty) (what : String) : Checked Unit :=
  match sc.prog.checkTy what t with
  | .ok () => .ok ()
  | .error m => fail sc m

/-- The scope with a local. -/
def Scope.bind (name : String) (t : Ty) (mutable : Bool := false) : Scope :=
  { sc with locals := (name, t, mutable) :: sc.locals }

/-- The representation of an integer type: an integer's own, or its
domain's. -/
def rep? (t : Ty) : Option Rep :=
  match t with
  | .int r => some r
  | .dom d => (sc.prog.domain? d).bind (·.rep?)
  | _ => none

/-- Whether a value of `actual` may stand where `expected` is: the same
type, or an integer of the representation of the expected domain or
integer, whose membership `Core.eval` checks (G3.5). -/
def fits (actual expected : Ty) : Bool :=
  actual == expected ||
    ((rep? sc actual).isSome && rep? sc actual == rep? sc expected)

/-- `actual` where `expected` must stand, or a refusal naming `what`. -/
def expect (actual expected : Ty) (what : String) : Checked Unit :=
  if fits sc actual expected then .ok ()
  else fail sc s!"{what} is {actual.show}, where {expected.show} must stand"

/-- The type of a record's field. -/
def fieldTy (r f : String) : Checked Ty :=
  match sc.prog.record? r with
  | some decl =>
    match decl.fields.find? (·.1 == f) with
    | some (_, t) => .ok t
    | none => fail sc s!"no field `{f}` in record `{r}`"
  | none => fail sc s!"no record `{r}`"

/-- The variant `n` of the enumeration `e`. -/
def variant? (e n : String) : Checked Variant :=
  match sc.prog.enum? e with
  | some decl =>
    match decl.variants.find? (·.name == n) with
    | some v => .ok v
    | none => fail sc s!"no variant `{n}` in enumeration `{e}`"
  | none => fail sc s!"no enumeration `{e}`"

/-- The function `f`, if it stands before the scope's function. -/
def callee (f : String) : Checked Fn :=
  match sc.before.find? (·.name == f) with
  | some g => .ok g
  | none => fail sc s!"calls `{f}`, which is no function before it"

/-- The types the arms of a `match` on a value of `t` bind, by arm name;
a refusal for a name that is no arm of `t`. -/
def armFields (t : Ty) (name : String) : Checked (List Ty) :=
  if name == "_" then .ok [] else
  match t with
  | .enum e => do
    let v ← variant? sc e name
    .ok (v.fields.map (·.2))
  | .opt u =>
    if name == "Some" then .ok [u]
    else if name == "None" then .ok []
    else fail sc s!"no arm `{name}` of an option"
  | _ => fail sc s!"a match on a value of {t.show}, which is no enumeration or option"

/-- Whether the arm names cover every value of `t`. -/
def covers (t : Ty) (names : List String) : Bool :=
  names.contains "_" ||
    match t with
    | .enum e =>
      match sc.prog.enum? e with
      | some decl => decl.variants.all (fun v => names.contains v.name)
      | none => false
    | .opt _ => names.contains "Some" && names.contains "None"
    | _ => false

/-- The scope with an arm's fields bound, if it binds no more than it
has. -/
def bindArm (t : Ty) (name : String) (binds : List String) : Checked Scope := do
  let tys ← armFields sc t name
  if binds.length > tys.length then
    fail sc s!"arm `{name}` binds {binds.length} fields of {tys.length}"
  else .ok ((binds.zip tys).foldl (fun s (n, u) => s.bind n u) sc)

/-- Whether every field of the record `r` but its ghost fields is an
integer. -/
def intRecord (r : String) : Bool :=
  match sc.prog.record? r with
  | some decl => decl.fields.all fun (f, t) => decl.isGhost f || (rep? sc t).isSome
  | none => false

/-- The type of an integer operator's result. -/
def binTy (op : BinOp) (a b : Ty) : Checked Ty :=
  match a, b with
  | .record r, .record r' =>
    match op with
    | .lt | .le | .eq | .ne | .ge | .gt =>
      if r != r' then fail sc s!"a comparison of {r} and {r'}"
      else if !intRecord sc r then fail sc s!"a comparison of {r}, whose fields are not all integers"
      else .ok .bool
    | _ => fail sc s!"`{op.show}` of records"
  | _, _ =>
  match op with
  | .and | .or =>
    if a == .bool && b == .bool then .ok .bool else fail sc s!"`{op.show}` of {a.show} and {b.show}"
  | .shl | .shr =>
    match rep? sc a, rep? sc b with
    | some r, some _ => .ok (.int r)
    | _, _ => fail sc s!"a shift of {a.show} by {b.show}"
  | .eq | .ne =>
    if a == .bool && b == .bool then .ok .bool
    else match rep? sc a, rep? sc b with
      | some r, some s => if r == s then .ok .bool else fail sc s!"a comparison of {a.show} and {b.show}"
      | _, _ => fail sc s!"a comparison of {a.show} and {b.show}"
  | .lt | .le | .ge | .gt =>
    match rep? sc a, rep? sc b with
    | some r, some s => if r == s then .ok .bool else fail sc s!"a comparison of {a.show} and {b.show}"
    | _, _ => fail sc s!"a comparison of {a.show} and {b.show}"
  | .div | .rem =>
    match rep? sc a, rep? sc b with
    | some r, some s =>
      if r != s then fail sc s!"`{op.show}` of {a.show} and {b.show}, two representations"
      else if !r.unsigned then fail sc s!"`{op.show}` of signed integers"
      else .ok (.int r)
    | _, _ => fail sc s!"`{op.show}` of {a.show} and {b.show}"
  | .band | .bor | .bxor =>
    match rep? sc a, rep? sc b with
    | some r, some s =>
      if r != s then fail sc s!"`{op.show}` of {a.show} and {b.show}, two representations"
      else .ok (.int r)
    | _, _ => fail sc s!"`{op.show}` of {a.show} and {b.show}"
  | .add | .sub | .mul | .min | .max =>
    match rep? sc a, rep? sc b with
    | some r, some s =>
      if r == s then .ok (.int r) else fail sc s!"`{op.show}` of {a.show} and {b.show}, two representations"
    | _, _ => fail sc s!"`{op.show}` of {a.show} and {b.show}"

/-- The elements' type of an array or a sequence. -/
def elemTy (t : Ty) : Checked Ty :=
  match t with
  | .arr u _ | .seq u _ => .ok u
  | _ => fail sc s!"an element of {t.show}, which is no array or sequence"

/-- The type of a sequence, or a refusal. -/
def seqTy (t : Ty) : Checked Ty :=
  match t with
  | .seq _ _ => .ok t
  | _ => fail sc s!"a sequence's operation on {t.show}"

/-- An integer type, or a refusal naming `what`. -/
def intTy (t : Ty) (what : String) : Checked Unit :=
  if (rep? sc t).isSome then .ok () else fail sc s!"{what} is {t.show}, which is no integer"

end Check

open Check in
mutual
/-- The type of an expression. -/
def typeOf (sc : Scope) : Expr → Checked Ty
  | .bool _ => .ok .bool
  | .num x r => if r.holds x then .ok (.int r) else fail sc s!"{x} does not fit {r.show}"
  | .var n =>
    match sc.locals.find? (·.1 == n) with
    | some (_, t, _) => .ok t
    | none => fail sc s!"no local `{n}`"
  | .state => .ok (.record sc.prog.state)
  | .event => .ok (.enum sc.prog.event)
  | .field e f => do
    match ← typeOf sc e with
    | .record r => fieldTy sc r f
    | t => fail sc s!"field `{f}` of {t.show}, which is no record"
  | .index e i => do
    let t ← elemTy sc (← typeOf sc e)
    intTy sc (← typeOf sc i) "an index"
    .ok t
  | .bin op a b => do binTy sc op (← typeOf sc a) (← typeOf sc b)
  | .not e => do
    let t ← typeOf sc e
    if t == .bool then .ok .bool else fail sc s!"`!` of {t.show}"
  | .ite cnd yes no => do
    let t ← typeOf sc cnd
    if t != .bool then fail sc s!"a condition of {t.show}" else
    let a ← typeOf sc yes
    let b ← typeOf sc no
    if a == b then .ok a else fail sc s!"an `if` of {a.show} and {b.show}"
  | .record r args => do
    match sc.prog.record? r with
    | some decl =>
      let ts ← typesOf sc args
      if ts.length != decl.fields.length then
        fail sc s!"record `{r}` built of {ts.length} fields of {decl.fields.length}"
      else
        for (t, (f, u)) in ts.zip decl.fields do
          expect sc t u s!"field `{f}` of record `{r}`"
        .ok (.record r)
    | none => fail sc s!"no record `{r}`"
  | .variant e n args => do
    let v ← variant? sc e n
    let ts ← typesOf sc args
    if ts.length != v.fields.length then
      fail sc s!"variant `{n}` built of {ts.length} fields of {v.fields.length}"
    else
      for (t, (f, u)) in ts.zip v.fields do
        expect sc t u s!"field `{f}` of variant `{n}`"
      .ok (.enum e)
  | .none_ t => do declared sc t "`None`"; .ok (.opt t)
  | .some_ e => do .ok (.opt (← typeOf sc e))
  | .fill e n => do .ok (.arr (← typeOf sc e) n)
  | .empty t cap => do declared sc t "an empty sequence"; .ok (.seq t cap)
  | .widen e r => do
    match rep? sc (← typeOf sc e) with
    | some s => if s.within r then .ok (.int r) else fail sc s!"a widening of {s.show} to {r.show}"
    | none => fail sc "a widening of a value that is no integer"
  | .narrow e d => do
    intTy sc (← typeOf sc e) "a narrowing"
    match sc.prog.domain? d with
    | some _ => .ok (.opt (.dom d))
    | none => fail sc s!"no domain `{d}`"
  | .len s => do
    match ← typeOf sc s with
    | .arr _ n | .seq _ n => .ok (.int ((Rep.narrowest 0 n).getD .u64))
    | t => fail sc s!"the length of {t.show}"
  | .last s => do elemTy sc (← typeOf sc s)
  | .push s v => do
    let t ← seqTy sc (← typeOf sc s)
    expect sc (← typeOf sc v) (← elemTy sc t) "the element pushed"
    .ok t
  | .take s k | .drop s k => do
    let t ← seqTy sc (← typeOf sc s)
    intTy sc (← typeOf sc k) "a length"
    .ok t
  | .append s u => do
    let t ← seqTy sc (← typeOf sc s)
    let t' ← typeOf sc u
    if t == t' then .ok t else fail sc s!"{t.show} appended {t'.show}"
  | .set s i v => do
    let t ← typeOf sc s
    let e ← elemTy sc t
    intTy sc (← typeOf sc i) "an index"
    expect sc (← typeOf sc v) e "the element set"
    .ok t
  | .call f args => do
    let g ← callee sc f
    if g.kind != .reads then fail sc s!"calls action `{f}` in an expression" else
    let ts ← typesOf sc args
    if ts.length != g.params.length then
      fail sc s!"calls `{f}` with {ts.length} arguments of {g.params.length}"
    else
      for (t, (p, u)) in ts.zip g.params do
        expect sc t u s!"argument `{p}` of `{f}`"
      match g.result with
      | some (t, _) => .ok t
      | none => fail sc s!"calls `{f}`, which returns nothing, in an expression"
  | .match_ s arms => do
    let t ← typeOf sc s
    let ts ← armTypes sc t arms
    if !covers sc t (armNames arms) then fail sc s!"a match on {t.show} without an arm for every value"
    else match ts with
      | [] => fail sc "a match with no arm"
      | u :: us => if us.all (· == u) then .ok u else fail sc "a match whose arms differ in type"

/-- The types of expressions, in order. -/
def typesOf (sc : Scope) : List Expr → Checked (List Ty)
  | [] => .ok []
  | e :: es => do
    let t ← typeOf sc e
    let ts ← typesOf sc es
    .ok (t :: ts)

/-- The type of an arm's body, on a value of `t`. -/
def armType (sc : Scope) (t : Ty) : Arm → Checked Ty
  | .mk name binds body => do typeOf (← bindArm sc t name binds) body

/-- The types of the arms' bodies. -/
def armTypes (sc : Scope) (t : Ty) : List Arm → Checked (List Ty)
  | [] => .ok []
  | a :: as => do
    let u ← armType sc t a
    let us ← armTypes sc t as
    .ok (u :: us)

/-- The names of the arms. -/
def armNames : List Arm → List String
  | [] => []
  | .mk name _ _ :: as => name :: armNames as
end

open Check

/-- A place as a refusal names it: `state.log[_]`. -/
def Place.show : Place → String
  | .var n => n
  | .state => "state"
  | .field p f => s!"{p.show}.{f}"
  | .index p _ => s!"{p.show}[_]"

/-- The type of a place, if the scope may assign to it. -/
def placeTy (sc : Scope) : Place → Checked Ty
  | .var n =>
    match sc.locals.find? (·.1 == n) with
    | some (_, t, true) => .ok t
    | some _ => fail sc s!"assigns to `{n}`, which is not mutable"
    | none => fail sc s!"no local `{n}`"
  | .state =>
    if sc.fn.kind == .action then .ok (.record sc.prog.state)
    else fail sc "assigns to the state in a function that only reads"
  | .field p f => do
    match ← placeTy sc p with
    | .record r => fieldTy sc r f
    | t => fail sc s!"field `{f}` of {t.show}, which is no record"
  | .index p i => do
    let t ← elemTy sc (← placeTy sc p)
    intTy sc (← typeOf sc i) "an index"
    .ok t

/-- The names of the cases. -/
def caseNames : List Case → List String
  | [] => []
  | .mk name _ _ :: ks => name :: caseNames ks

mutual
/-- The scope after a statement, if it is typed. -/
def checkStmt (sc : Scope) : Stmt → Checked Scope
  | .let_ n t m e => do
    declared sc t s!"local `{n}`"
    expect sc (← typeOf sc e) t s!"local `{n}`"
    .ok (sc.bind n t m)
  | .assign p e => do
    let t ← placeTy sc p
    expect sc (← typeOf sc e) t s!"the value assigned to `{p.show}`"
    .ok sc
  | .ite cnd yes no => do
    let t ← typeOf sc cnd
    if t != .bool then fail sc s!"a condition of {t.show}" else
    let _ ← checkStmts sc yes
    let _ ← checkStmts sc no
    .ok sc
  | .for_ n d body =>
    match sc.prog.domain? d with
    | some _ => do
      let _ ← checkStmts (sc.bind n (.dom d)) body
      .ok sc
    | none => fail sc s!"runs over `{d}`, which is no domain"
  | .emit e => do
    if sc.fn.kind != .action then fail sc "emits in a function that only reads" else
    expect sc (← typeOf sc e) (.enum sc.prog.output) "the output emitted"
    .ok sc
  | .call f args => do
    let g ← callee sc f
    if g.kind != .action then fail sc s!"calls `{f}`, which only reads, as a statement"
    else if sc.fn.kind != .action then fail sc s!"calls action `{f}` in a function that only reads"
    else
      let ts ← typesOf sc args
      if ts.length != g.params.length then
        fail sc s!"calls `{f}` with {ts.length} arguments of {g.params.length}"
      else
        for (t, (p, u)) in ts.zip g.params do
          expect sc t u s!"argument `{p}` of `{f}`"
        .ok sc
  | .match_ s cases => do
    let t ← typeOf sc s
    checkCases sc t cases
    if covers sc t (caseNames cases) then .ok sc
    else fail sc s!"a match on {t.show} without an arm for every value"
  | .ghost body => do
    let _ ← checkStmts sc body
    .ok sc

/-- The scope after statements, in order. -/
def checkStmts (sc : Scope) : List Stmt → Checked Scope
  | [] => .ok sc
  | s :: ss => do checkStmts (← checkStmt sc s) ss

/-- Whether a case's body is typed. -/
def checkCase (sc : Scope) (t : Ty) : Case → Checked Unit
  | .mk name binds body => do
    let _ ← checkStmts (← bindArm sc t name binds) body
    .ok ()

/-- Whether the cases' bodies are typed. -/
def checkCases (sc : Scope) (t : Ty) : List Case → Checked Unit
  | [] => .ok ()
  | k :: ks => do
    checkCase sc t k
    checkCases sc t ks
end

/-- The records and enumerations a type names. -/
def Ty.names : Ty → List String
  | .record r | .enum r => [r]
  | .arr t _ | .seq t _ | .opt t => t.names
  | _ => []

/-- The declarations each record and enumeration names in its fields. -/
def Prog.uses (p : Prog) : List (String × List String) :=
  p.records.map (fun r => (r.name, r.fields.flatMap (·.2.names))) ++
    p.enums.map (fun e => (e.name, e.variants.flatMap (·.fields.flatMap (·.2.names))))

/-- Whether the declarations name one another without a cycle: removing,
round by round, those that name only removed ones removes them all. -/
def Prog.acyclic (p : Prog) : Bool :=
  let rec go : Nat → List (String × List String) → Bool
    | _, [] => true
    | 0, _ => false
    | n + 1, left =>
      let names := left.map (·.1)
      let (free, rest) := left.partition (fun (_, us) => us.all (fun u => !names.contains u))
      if free.isEmpty then false else go n rest
  go (p.uses.length + 1) p.uses

/-- Whether names are distinct. -/
def distinct (names : List String) : Bool :=
  names.eraseDups.length == names.length

/-- Whether a function is typed, given the functions before it. -/
def Prog.checkFn (p : Prog) (before : List Fn) (f : Fn) : Checked Unit := do
  for (n, t) in f.params do
    p.checkTy s!"function `{f.name}`, parameter `{n}`" t
  if !distinct (f.params.map (·.1)) then .error s!"function `{f.name}`: two parameters of one name" else
  let sc : Scope := { prog := p, fn := f, before,
                      locals := f.params.map (fun (n, t) => (n, t, false)) }
  let after ← checkStmts sc f.body
  match f.result with
  | none => .ok ()
  | some (t, e) => do
    p.checkTy s!"function `{f.name}`, its result" t
    expect after (← typeOf after e) t "the result"

/-- Whether the program's declarations and functions are typed. -/
def Prog.checkTypes (p : Prog) : Checked Unit := do
  for d in p.domains do
    if let some why := d.refusal then .error why
  if !distinct (p.domains.map (·.name)) then .error "two domains of one name"
  if !distinct (p.records.map (·.name) ++ p.enums.map (·.name)) then
    .error "two records or enumerations of one name"
  for d in p.domains do
    if (p.record? d.name).isSome || (p.enum? d.name).isSome then
      .error s!"domain `{d.name}` shares its name with a record or enumeration"
  for r in p.records do
    for (f, t) in r.fields do
      p.checkTy s!"record `{r.name}`, field `{f}`" t
    if !distinct (r.fields.map (·.1)) then .error s!"record `{r.name}`: two fields of one name"
    let ints := r.fields.filter (fun (_, t) => match t with | .int _ | .dom _ => true | _ => false)
    if r.rel.vars.any (fun v => !(ints.map (·.1)).contains v) then
      .error s!"record `{r.name}`: its relation names a variable that is no integer field"
    if r.rel.remByZero then .error s!"record `{r.name}`: its relation takes a remainder by zero"
  for e in p.enums do
    if !distinct (e.variants.map (·.name)) then .error s!"enumeration `{e.name}`: two variants of one name"
    for v in e.variants do
      for (f, t) in v.fields do
        p.checkTy s!"enumeration `{e.name}`, variant `{v.name}`, field `{f}`" t
  if !p.acyclic then .error "records and enumerations that name one another in a cycle"
  if (p.record? p.state).isNone then .error s!"the state `{p.state}` is no record"
  if (p.enum? p.event).isNone then .error s!"the event `{p.event}` is no enumeration"
  if (p.enum? p.output).isNone then .error s!"the output `{p.output}` is no enumeration"
  if !distinct (p.fns.map (·.name)) then .error "two functions of one name"
  let mut before : List Fn := []
  for f in p.fns do
    p.checkFn before f
    before := before ++ [f]

namespace Ghost

/-- A refusal in the function `fn`. -/
def fail {α : Type} (fn what : String) : Checked α :=
  .error s!"function `{fn}`: {what}"

mutual
/-- Whether an expression outside a ghost update reads no ghost field and
builds no record that has one. `gs` names the ghost fields. -/
def expr (p : Prog) (gs : List String) (fn : String) : Expr → Checked Unit
  | .field e f => if gs.contains f then fail fn s!"reads ghost field `{f}` outside a ghost update"
    else expr p gs fn e
  | .record n args =>
    match (p.record? n).map (·.ghost) with
    | some (g :: _) => fail fn s!"builds `{n}`, whose field `{g}` is ghost, outside a ghost update"
    | _ => exprs p gs fn args
  | .bool _ | .num _ _ | .var _ | .state | .event | .none_ _ | .empty _ _ => .ok ()
  | .index e i | .bin _ e i | .push e i | .take e i | .drop e i | .append e i => do
    expr p gs fn e
    expr p gs fn i
  | .not e | .some_ e | .fill e _ | .widen e _ | .narrow e _ | .len e | .last e => expr p gs fn e
  | .ite c a b | .set c a b => do
    expr p gs fn c
    expr p gs fn a
    expr p gs fn b
  | .variant _ _ args | .call _ args => exprs p gs fn args
  | .match_ s arms => do
    expr p gs fn s
    arms_ p gs fn arms

/-- Whether expressions outside a ghost update read no ghost field. -/
def exprs (p : Prog) (gs : List String) (fn : String) : List Expr → Checked Unit
  | [] => .ok ()
  | e :: es => do
    expr p gs fn e
    exprs p gs fn es

/-- Whether the bodies of arms outside a ghost update read no ghost
field. -/
def arms_ (p : Prog) (gs : List String) (fn : String) : List Arm → Checked Unit
  | [] => .ok ()
  | .mk _ _ body :: as => do
    expr p gs fn body
    arms_ p gs fn as
end

/-- Whether a place outside a ghost update goes through no ghost field. -/
def place (p : Prog) (gs : List String) (fn : String) : Place → Checked Unit
  | .var _ | .state => .ok ()
  | .field q f => if gs.contains f then fail fn s!"assigns ghost field `{f}` outside a ghost update"
    else place p gs fn q
  | .index q i => do
    place p gs fn q
    expr p gs fn i

/-- Whether a place goes through a ghost field. -/
def Place.throughGhost (gs : List String) : Place → Bool
  | .var _ | .state => false
  | .field q f => gs.contains f || throughGhost gs q
  | .index q _ => throughGhost gs q

/-- The local a place is in; none for the state. -/
def Place.root? : Place → Option String
  | .var n => some n
  | .state => none
  | .field q _ | .index q _ => root? q

mutual
/-- Whether a statement in a ghost update assigns only ghost fields and
the update's own locals, `own`, those it declares with `let`, emits
nothing and calls no action; the update's own locals after it. -/
def inGhost (gs : List String) (fn : String) (own : List String) : Stmt → Checked (List String)
  | .let_ n _ _ _ => .ok (n :: own)
  | .assign q _ =>
    if Place.throughGhost gs q || (Place.root? q).any own.contains then .ok own
    else fail fn s!"a ghost update assigns `{q.show}`, which is no ghost field and no local of its own"
  | .ite _ yes no => do
    let _ ← inGhosts gs fn own yes
    let _ ← inGhosts gs fn own no
    .ok own
  | .for_ _ _ body => do
    let _ ← inGhosts gs fn own body
    .ok own
  | .emit _ => fail fn "a ghost update emits"
  | .call f _ => fail fn s!"a ghost update calls action `{f}`"
  | .match_ _ cases => do
    inGhostCases gs fn own cases
    .ok own
  | .ghost body => do
    let _ ← inGhosts gs fn own body
    .ok own

/-- Whether statements in a ghost update assign only ghost fields and its
own locals, emit nothing and call no action. -/
def inGhosts (gs : List String) (fn : String) (own : List String) : List Stmt → Checked (List String)
  | [] => .ok own
  | s :: ss => do inGhosts gs fn (← inGhost gs fn own s) ss

/-- Whether the cases' bodies in a ghost update assign only ghost fields
and its own locals. -/
def inGhostCases (gs : List String) (fn : String) (own : List String) : List Case → Checked Unit
  | [] => .ok ()
  | .mk _ _ body :: ks => do
    let _ ← inGhosts gs fn own body
    inGhostCases gs fn own ks
end

mutual
/-- Whether a statement outside a ghost update reads and assigns no ghost
field, and each ghost update in it keeps to its rules. -/
def stmt (p : Prog) (gs : List String) (fn : String) : Stmt → Checked Unit
  | .let_ _ _ _ e | .emit e => expr p gs fn e
  | .assign q e => do
    place p gs fn q
    expr p gs fn e
  | .ite c yes no => do
    expr p gs fn c
    stmts p gs fn yes
    stmts p gs fn no
  | .for_ _ _ body => stmts p gs fn body
  | .call _ args => exprs p gs fn args
  | .match_ s cases => do
    expr p gs fn s
    cases_ p gs fn cases
  | .ghost body => do
    let _ ← inGhosts gs fn [] body
    .ok ()

/-- Whether statements outside a ghost update read and assign no ghost
field. -/
def stmts (p : Prog) (gs : List String) (fn : String) : List Stmt → Checked Unit
  | [] => .ok ()
  | s :: ss => do
    stmt p gs fn s
    stmts p gs fn ss

/-- Whether the cases' bodies outside a ghost update read and assign no
ghost field. -/
def cases_ (p : Prog) (gs : List String) (fn : String) : List Case → Checked Unit
  | [] => .ok ()
  | .mk _ _ body :: ks => do
    stmts p gs fn body
    cases_ p gs fn ks
end

/-- Whether a record declares its durable and ghost fields among its
fields, none both, names no ghost field in its relation, and has a field
of a name ghost in another record only as a ghost field. -/
def record (gs : List String) (r : RecDecl) : Checked Unit := do
  let names := r.fields.map (·.1)
  r.durable.forM fun f =>
    if names.contains f then .ok ()
    else .error s!"record `{r.name}`: declares `{f}` durable, which is no field of it"
  r.ghost.forM fun f =>
    if names.contains f then .ok ()
    else .error s!"record `{r.name}`: declares `{f}` ghost, which is no field of it"
  r.ghost.forM fun f =>
    if r.durable.contains f then .error s!"record `{r.name}`: field `{f}` is both durable and ghost" else .ok ()
  r.rel.vars.forM fun v =>
    if r.isGhost v then .error s!"record `{r.name}`: its relation names ghost field `{v}`" else .ok ()
  names.forM fun f =>
    if gs.contains f && !r.isGhost f then
      .error s!"record `{r.name}`: field `{f}` is ghost in another record, and not in this one"
    else .ok ()

/-- Whether a function reads and assigns ghost fields only in ghost
updates, and each ghost update keeps to its rules. -/
def fn (p : Prog) (gs : List String) (f : Fn) : Checked Unit := do
  stmts p gs f.name f.body
  match f.result with
  | some (_, e) => expr p gs f.name e
  | none => .ok ()

end Ghost

/-- Whether the program's durable and ghost fields are declared, and its
ghost fields read and assigned, as `Core.check` requires. -/
def Prog.checkGhost (p : Prog) : Checked Unit := do
  p.records.forM (Ghost.record p.ghostNames)
  p.fns.forM (Ghost.fn p p.ghostNames)

/-- `Core.check`: whether `Core` gives the program a meaning, or why not. -/
def check (p : Prog) : Checked Unit := do
  p.checkTypes
  p.checkGhost

/-- Whether `Core.check` accepts the program. -/
def Prog.checks (p : Prog) : Bool :=
  match check p with
  | .ok () => true
  | .error _ => false

end UltrastateGraph.Core
