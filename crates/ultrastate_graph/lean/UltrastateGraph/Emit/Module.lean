-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Erase
import UltrastateGraph.Emit.Decl

/-!
The module: a checked program, its ghost updates erased (`Prog.erase`),
printed as one Rust module: its domains, the length domain of each bounded
sequence, its records, its enumerations, its bounded sequences, the
outbox, and its functions as methods of the state's struct.

Each construct's Rust:

* a domain: `pub struct D(r)` of its narrowest representation `r`, the
  field private; `MIN`, `MAX`, `VALUES`, `new` (`None` outside the domain,
  its predicate in `i128`) and `get`;
* a record: a struct of private fields, its ghost fields left out; `new`
  (`None` when the relation fails) and a getter for each field;
  `PartialOrd` derived when every field is an integer, which is `Core`'s
  order (`Ord` is not, as its `clamp` can panic);
* an enumeration: an enum with named fields; `Option T`: `Option<T>`;
  `[T; N]`: `[T; N]`;
* `Seq T N`: a struct `SeqNT` of `[T; N]` and a length of the domain
  `LenN`, slots past the length holding `T`'s default, its operations
  total; the outbox: `Outbox`, the sequence of outputs;
* a function: a method of the state's struct (see `Stmt.lean`).

The module forbids `unsafe` (`#![forbid(unsafe_code)]`), allocates
nothing, and calls no `panic!`, `unwrap`, `expect` or `unreachable!`; an
index that is no constant is read through `get` and written through
`get_mut`, whose `None` G3.2 rules out, so no index can panic. Items follow
the program's order, sequences in the order a walk of the program first
meets them, so the same program gives the same bytes on every host. The
printer refuses a program `Core.check` refuses, and a program two of whose
names Rust would print alike, or one of whose names Rust would print as a
name the module or the prelude gives another meaning (`checkNames`); the
refusal names the program's names that clash.
-/

namespace UltrastateGraph.Core

/-! ### What a program uses -/

/-- `xs` without repetitions, each kept where it first stands. -/
def dedup {α : Type} [BEq α] (xs : List α) : List α :=
  xs.foldl (fun acc x => if acc.contains x then acc else acc ++ [x]) []

/-- The bounded sequences a type names, each after those in its elements. -/
def Ty.seqs : Ty → List (Ty × Nat)
  | .seq t n => t.seqs ++ [(t, n)]
  | .arr t _ | .opt t => t.seqs
  | _ => []

mutual
/-- The types an expression names: of `None`s and empty sequences. -/
def Expr.tys : Expr → List Ty
  | .none_ t => [t]
  | .empty t cap => [.seq t cap]
  | .bool _ | .num _ _ | .var _ | .state | .event => []
  | .field e _ | .not e | .some_ e | .fill e _ | .widen e _ | .narrow e _ | .len e | .last e => e.tys
  | .index a b | .bin _ a b | .push a b | .take a b | .drop a b | .append a b => a.tys ++ b.tys
  | .ite a b c | .set a b c => a.tys ++ b.tys ++ c.tys
  | .record _ args | .variant _ _ args | .call _ args => Expr.tysAll args
  | .match_ s arms => s.tys ++ Arm.tysAll arms

/-- The types expressions name. -/
def Expr.tysAll : List Expr → List Ty
  | [] => []
  | e :: es => e.tys ++ Expr.tysAll es

/-- The types arms' bodies name. -/
def Arm.tysAll : List Arm → List Ty
  | [] => []
  | .mk _ _ e :: as => e.tys ++ Arm.tysAll as
end

/-- The types a place's indexes name. -/
def Place.tys : Place → List Ty
  | .var _ | .state => []
  | .field p _ => p.tys
  | .index p i => p.tys ++ i.tys

mutual
/-- The types a statement names: of its locals, and those its expressions
name. -/
def Stmt.tys : Stmt → List Ty
  | .let_ _ t _ e => t :: e.tys
  | .emit e => e.tys
  | .assign p e => p.tys ++ e.tys
  | .ite c yes no => c.tys ++ Stmt.tysAll yes ++ Stmt.tysAll no
  | .for_ _ _ body | .ghost body => Stmt.tysAll body
  | .call _ args => Expr.tysAll args
  | .match_ s cases => s.tys ++ Case.tysAll cases

/-- The types statements name. -/
def Stmt.tysAll : List Stmt → List Ty
  | [] => []
  | s :: ss => s.tys ++ Stmt.tysAll ss

/-- The types cases' bodies name. -/
def Case.tysAll : List Case → List Ty
  | [] => []
  | .mk _ _ body :: ks => Stmt.tysAll body ++ Case.tysAll ks
end

mutual
/-- The names the arms of an expression and of its subexpressions bind. -/
def Expr.binds : Expr → List String
  | .bool _ | .num _ _ | .var _ | .state | .event | .none_ _ | .empty _ _ => []
  | .field e _ | .not e | .some_ e | .fill e _ | .widen e _ | .narrow e _ | .len e | .last e => e.binds
  | .index a b | .bin _ a b | .push a b | .take a b | .drop a b | .append a b => a.binds ++ b.binds
  | .ite a b c | .set a b c => a.binds ++ b.binds ++ c.binds
  | .record _ args | .variant _ _ args | .call _ args => Expr.bindsAll args
  | .match_ s arms => s.binds ++ Arm.bindsAll arms

/-- The names expressions bind. -/
def Expr.bindsAll : List Expr → List String
  | [] => []
  | e :: es => e.binds ++ Expr.bindsAll es

/-- The names arms bind. -/
def Arm.bindsAll : List Arm → List String
  | [] => []
  | .mk _ bs e :: as => bs ++ e.binds ++ Arm.bindsAll as
end

/-- The names the arms of a place's indexes bind. -/
def Place.binds : Place → List String
  | .var _ | .state => []
  | .field p _ => p.binds
  | .index p i => p.binds ++ i.binds

mutual
/-- The locals a statement binds, with the arms' bindings and the loops'
values. -/
def Stmt.binds : Stmt → List String
  | .let_ n _ _ e => n :: e.binds
  | .for_ n _ body => n :: Stmt.bindsAll body
  | .ite c yes no => c.binds ++ Stmt.bindsAll yes ++ Stmt.bindsAll no
  | .ghost body => Stmt.bindsAll body
  | .match_ s cases => s.binds ++ Case.bindsAll cases
  | .emit e => e.binds
  | .assign p e => p.binds ++ e.binds
  | .call _ args => Expr.bindsAll args

/-- The locals statements bind. -/
def Stmt.bindsAll : List Stmt → List String
  | [] => []
  | s :: ss => s.binds ++ Stmt.bindsAll ss

/-- The locals cases bind. -/
def Case.bindsAll : List Case → List String
  | [] => []
  | .mk _ bs body :: ks => bs ++ Stmt.bindsAll body ++ Case.bindsAll ks
end

/-- Every type the program names: of its records' fields that are no
ghost fields, its variants' fields, the outbox, its functions' parameters,
results and locals, and the `None`s and empty sequences it builds. -/
def Prog.tys (p : Prog) : List Ty :=
  p.records.flatMap (fun r => (r.fields.filter (!r.isGhost ·.1)).map (·.2)) ++
    p.enums.flatMap (fun e => e.variants.flatMap (·.fields.map (·.2))) ++
    [.seq (.enum p.output) p.outbox] ++
    p.fns.flatMap fun f =>
      f.params.map (·.2) ++ (f.result.map fun (t, e) => t :: e.tys).getD [] ++ Stmt.tysAll f.body

/-- The bounded sequences the program uses, each after those in its
elements, in the order a walk of the program first meets them. -/
def Prog.seqs (p : Prog) : List (Ty × Nat) :=
  dedup (p.tys.flatMap Ty.seqs)

/-- The records and enumerations whose `DEFAULT` filling a slot of `t`
needs, looking `k` declarations deep. -/
def defaultsN (p : Prog) : Nat → Ty → List String
  | 0, _ => []
  | k + 1, t =>
    match t with
    | .record r =>
      r :: ((p.record? r).map fun d =>
        (d.fields.filter (!d.isGhost ·.1)).flatMap (defaultsN p k ·.2)).getD []
    | .enum e =>
      e :: ((p.enum? e).bind (·.variants.head?) |>.map fun v => v.fields.flatMap (defaultsN p k ·.2)).getD []
    | .arr u _ => defaultsN p k u
    | _ => []

mutual
/-- The element types of the arrays an expression, typed in `sc`, indexes
at an index that is no constant: those read through `get(i)`, its `None`
replaced by the element's default. -/
def Expr.readElems (sc : Check.Scope) : Expr → List Ty
  | .index a i =>
    let here := match typeOf sc a with
      | .ok (.arr t _) => if UltrastateGraph.Emit.constIndex i then [] else [t]
      | _ => []
    here ++ a.readElems sc ++ i.readElems sc
  | .bool _ | .num _ _ | .var _ | .state | .event | .none_ _ | .empty _ _ => []
  | .field e _ | .not e | .some_ e | .fill e _ | .widen e _ | .narrow e _ | .len e | .last e =>
    e.readElems sc
  | .bin _ a b | .push a b | .take a b | .drop a b | .append a b => a.readElems sc ++ b.readElems sc
  | .ite a b c | .set a b c => a.readElems sc ++ b.readElems sc ++ c.readElems sc
  | .record _ args | .variant _ _ args | .call _ args => Expr.readElemsAll sc args
  | .match_ s arms =>
    s.readElems sc ++ match typeOf sc s with
      | .ok t => Arm.readElemsAll sc t arms
      | .error _ => []

/-- The element types of the arrays expressions index. -/
def Expr.readElemsAll (sc : Check.Scope) : List Expr → List Ty
  | [] => []
  | e :: es => e.readElems sc ++ Expr.readElemsAll sc es

/-- The element types of the arrays the bodies of arms on a value of `t`
index, each body typed with its arm's fields bound. -/
def Arm.readElemsAll (sc : Check.Scope) (t : Ty) : List Arm → List Ty
  | [] => []
  | .mk name bs e :: as =>
    (match Check.bindArm sc t name bs with
     | .ok inner => e.readElems inner
     | .error _ => []) ++ Arm.readElemsAll sc t as
end

/-- The element types of the arrays a place's indexes index. -/
def Place.readElems (sc : Check.Scope) : Place → List Ty
  | .var _ | .state => []
  | .field p _ => p.readElems sc
  | .index p i => p.readElems sc ++ i.readElems sc

mutual
/-- The element types of the arrays a statement's expressions, typed in
`sc`, index at an index that is no constant. -/
def Stmt.readElems (sc : Check.Scope) : Stmt → List Ty
  | .let_ _ _ _ e | .emit e => e.readElems sc
  | .assign p e => p.readElems sc ++ e.readElems sc
  | .ite c yes no => c.readElems sc ++ Stmt.readElemsAll sc yes ++ Stmt.readElemsAll sc no
  | .for_ n d body => Stmt.readElemsAll (sc.bind n (.dom d)) body
  | .ghost body => Stmt.readElemsAll sc body
  | .call _ args => Expr.readElemsAll sc args
  | .match_ s cases =>
    s.readElems sc ++ match typeOf sc s with
      | .ok t => Case.readElemsAll sc t cases
      | .error _ => []

/-- The element types of the arrays statements index, each statement typed
in the scope the statements before it leave. -/
def Stmt.readElemsAll (sc : Check.Scope) : List Stmt → List Ty
  | [] => []
  | s :: ss => s.readElems sc ++ Stmt.readElemsAll ((checkStmt sc s).toOption.getD sc) ss

/-- The element types of the arrays the bodies of cases on a value of `t`
index. -/
def Case.readElemsAll (sc : Check.Scope) (t : Ty) : List Case → List Ty
  | [] => []
  | .mk name bs body :: ks =>
    (match Check.bindArm sc t name bs with
     | .ok inner => Stmt.readElemsAll inner body
     | .error _ => []) ++ Case.readElemsAll sc t ks
end

/-- The element types of the arrays the program's functions index at an
index that is no constant, in their bodies and their results. -/
def Prog.readElems (p : Prog) : List Ty :=
  let before := (List.range p.fns.length).map fun i => p.fns.take i
  (p.fns.zip before).flatMap fun (f, bs) =>
    let sc : Check.Scope := { prog := p, fn := f, before := bs, locals := f.params.map fun (n, t) => (n, t, false) }
    Stmt.readElemsAll sc f.body ++
      (f.result.map fun (_, e) => e.readElems ((checkStmts sc f.body).toOption.getD sc)).getD []

/-- The records and enumerations whose `DEFAULT` the module prints: those
the slots of its sequences need, and those an array read at an index that
is no constant needs. -/
def Prog.defaults (p : Prog) : List String :=
  let fuel (t : Ty) := p.records.length + p.enums.length + t.depth + 1
  dedup ((p.seqs.map (·.1) ++ p.readElems).flatMap fun t => defaultsN p (fuel t) t)

mutual
/-- The domains a `for` runs over. -/
def Stmt.loops : List Stmt → List String
  | [] => []
  | .for_ _ d body :: ss => d :: Stmt.loops body ++ Stmt.loops ss
  | .ite _ yes no :: ss => Stmt.loops yes ++ Stmt.loops no ++ Stmt.loops ss
  | .ghost body :: ss => Stmt.loops body ++ Stmt.loops ss
  | .match_ _ cases :: ss => Case.loops cases ++ Stmt.loops ss
  | _ :: ss => Stmt.loops ss

/-- The domains a `for` in the cases' bodies runs over. -/
def Case.loops : List Case → List String
  | [] => []
  | .mk _ _ body :: ks => Stmt.loops body ++ Case.loops ks
end

end UltrastateGraph.Core

namespace UltrastateGraph.Emit

open UltrastateGraph.Core

/-! ### Names -/

/-- Of things each described and printed under a name, the first two
printed alike: both descriptions and the name. -/
def clash? : List (String × String) → Option (String × String × String)
  | [] => none
  | (d, n) :: rest =>
    match rest.find? (·.2 == n) with
    | some (d', _) => some (d, d', n)
    | none => clash? rest

/-- Refuses things of which two are printed alike, naming both. -/
def refuseClash (what : String) (xs : List (String × String)) : M Unit :=
  match clash? xs with
  | some (a, b, n) => .error s!"{what}{a} and {b} are both printed as `{n}`"
  | none => pure ()

/-- Names that a declaration may not be printed as: `Self`, and the
prelude's names the module uses unqualified, which a declaration of the
module would shadow. -/
def preludeNames : List String := ["Self", "Option", "Some", "None"]

/-- Names that a field, a method or a local may not be printed as, which a
raw identifier cannot escape. -/
def unescapable : List String := ["self", "Self", "super", "crate", "_"]

/-- Refuses a thing printed as a name of `taken`, naming it. -/
def refuseTaken (what : String) (taken : List String) (xs : List (String × String)) : M Unit :=
  match xs.find? (taken.contains ·.2) with
  | some (d, n) => .error s!"{what}{d} is printed as `{n}`, a name the printer reserves"
  | none => pure ()

/-- The program's Rust types, each described and with its Rust name: its
domains, records and enumerations, its bounded sequences and their length
domains, and the outbox. -/
def typeNames (p : Prog) : List (String × String) :=
  p.domains.map (fun d => (s!"domain `{d.name}`", upper d.name)) ++
    p.records.map (fun r => (s!"record `{r.name}`", upper r.name)) ++
    p.enums.map (fun e => (s!"enumeration `{e.name}`", upper e.name)) ++
    p.seqs.map (fun (t, n) => (s!"the sequence `{(Ty.seq t n).show}`", (Ty.seq t n).rust)) ++
    (dedup (p.seqs.map (·.2))).map (fun n => (s!"the length of a sequence of capacity {n}", s!"Len{n}")) ++
    [("the outbox", "Outbox")]

/-- Whether two of a function's local names may be printed as one
identifier: alike, or one as the other with the leading `_` of a local
the code does not read. The identifier, if so. -/
def localsAlike (a b : String) : Option String :=
  if snake a == snake b then some (lower a)
  else if "_" ++ snake a == snake b then some (snake b)
  else if snake a == "_" ++ snake b then some (snake a)
  else none

/-- Refuses a function two of whose distinct locals, parameters, arm
bindings and loop values may be printed as one identifier, or one of
which takes a name the printer reserves: `self` and the others a raw
identifier cannot escape, `event` and `outbox`, which it passes, and
every name ending in `_`, which it gives its own bindings. -/
def checkLocals (f : Fn) : M Unit := do
  let names := dedup (f.params.map (·.1) ++ Stmt.bindsAll f.body ++ (f.result.map (·.2.binds)).getD [])
  for n in names do
    if (reserved ++ unescapable).contains (snake n) || (snake n).endsWith "_" then
      .error s!"function `{f.name}`: the local `{n}` takes a name the printer reserves"
  let rec go : List String → M Unit
    | [] => pure ()
    | a :: rest => do
      for b in rest do
        if let some n := localsAlike a b then
          .error s!"function `{f.name}`: the locals `{a}` and `{b}` are both printed as `{n}`"
      go rest
  go names

/-- Whether the program's Rust names are distinct where Rust needs them
distinct, and none is reserved; the refusal names the clash. -/
def checkNames (p : Prog) : M Unit := do
  let types := typeNames p
  refuseClash "" types
  refuseTaken "" preludeNames types
  for r in p.records do
    let fs := (r.fields.filter (!r.isGhost ·.1)).map fun (f, _) => (s!"field `{f}`", lower f)
    refuseClash s!"record `{r.name}`: " (("its constructor", "new") :: fs)
    refuseTaken s!"record `{r.name}`: " unescapable fs
  for e in p.enums do
    let vs := e.variants.map fun v => (s!"variant `{v.name}`", upper v.name)
    refuseClash s!"enumeration `{e.name}`: " (("its default", "DEFAULT") :: vs)
    refuseTaken s!"enumeration `{e.name}`: " unescapable vs
    for v in e.variants do
      let fs := v.fields.map fun (f, _) => (s!"field `{f}`", lower f)
      refuseClash s!"variant `{e.name}::{v.name}`: " fs
      refuseTaken s!"variant `{e.name}::{v.name}`: " unescapable fs
  let getters := ((p.record? p.state).map fun d =>
    (d.fields.filter (!d.isGhost ·.1)).map fun (f, _) => (s!"the getter of field `{f}`", lower f)).getD []
  let methods := getters ++ p.fns.map fun f => (s!"function `{f.name}`", lower f.name)
  refuseClash "the state's methods: " (("its constructor", "new") :: methods)
  refuseTaken "the state's methods: " unescapable methods
  for f in p.fns do
    checkLocals f

/-! ### The module -/

/-- The license every source file of the workspace carries. -/
def license : List String :=
  ["// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.",
   "//",
   "// Licensed under the Apache License, Version 2.0 (the \"License\").",
   "// SPDX-License-Identifier: Apache-2.0"]

/-- The module's doc comment. -/
def moduleDoc (name : String) : List String :=
  [s!"//! The `Core` program `{name}`, printed by `lake exe emit {name}`: generated, not edited.",
   "//!",
   "//! A domain is a newtype of the narrowest Rust integer that holds it, a record a struct of",
   "//! private fields without its ghost fields, an enumeration an enum with named fields, and",
   "//! each `Seq T N` a struct of `[T; N]` and a length. Every operation is printed in a form",
   "//! that cannot panic, and equals `Core.eval`'s operation whenever the program's obligations",
   "//! (G3) hold."]

/-- The inner attribute after the module's doc comment: the module holds no
`unsafe`, whatever crate includes it. -/
def forbidUnsafe : List String := ["", "#![forbid(unsafe_code)]"]

/-- A checked program with its ghost updates erased, and its items. -/
def moduleParts (name : String) (p0 : Prog) : M (Prog × List (List String)) := do
  match check p0 with
  | .ok () => pure ()
  | .error m => .error s!"`Core.check` refuses `{name}`: {m}"
  let p := p0.erase
  checkNames p
  let loops := dedup (p.fns.flatMap fun f => Stmt.loops f.body)
  for d in loops do
    match p.domain? d with
    | some dom =>
      if dom.span > valuesLimit then
        .error s!"a `for` over domain `{d}`, which spans more than {valuesLimit} integers"
    | none => .error s!"no domain `{d}`"
  let seqs := p.seqs
  let defaults := p.defaults
  let domains ← p.domains.mapM fun d => domainText d s!"From `Core` domain `{d.name}`"
  let lens ← (dedup (seqs.map (·.2))).mapM fun n =>
    domainText (lenDomain n) s!"The length of a `Core` sequence of capacity {n}"
  let records ← p.records.mapM fun r => recordText p r (defaults.contains r.name)
  let enums ← p.enums.mapM fun e => enumText p e (defaults.contains e.name)
  let seqTexts := seqs.map fun (t, n) => seqText p t n
  let outbox :=
    [s!"/// The outbox: the outputs one step emits, at most {p.outbox}.",
     s!"pub type Outbox = {(Ty.seq (.enum p.output) p.outbox).rust};"]
  let before := (List.range p.fns.length).map fun i => p.fns.take i
  let fns ← (p.fns.zip before).mapM fun (f, bs) => fnText p bs f tab
  let impl := if fns.isEmpty then [] else
    [[s!"impl {upper p.state} \{", "\n\n".intercalate (fns.map ("\n".intercalate ·)), "}"]]
  pure (p, domains ++ lens ++ records ++ enums ++ seqTexts ++ [outbox] ++ impl)

/-- The module of a program, its items separated by blank lines. -/
def moduleText (name : String) (p0 : Prog) : M String := do
  let (_, items) ← moduleParts name p0
  pure ("\n".intercalate (license ++ [""] ++ moduleDoc name ++ forbidUnsafe) ++ "\n\n" ++
    "\n\n".intercalate (items.map ("\n".intercalate ·)) ++ "\n")

end UltrastateGraph.Emit
