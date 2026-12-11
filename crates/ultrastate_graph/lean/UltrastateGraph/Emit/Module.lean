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
  (`None` when the relation fails) and a getter for each field; `Ord`
  derived when every field is an integer, which is `Core`'s order;
* an enumeration: an enum with named fields; `Option T`: `Option<T>`;
  `[T; N]`: `[T; N]`;
* `Seq T N`: a struct `SeqNT` of `[T; N]` and a length of the domain
  `LenN`, slots past the length holding `T`'s default, its operations
  total; the outbox: `Outbox`, the sequence of outputs;
* a function: a method of the state's struct (see `Stmt.lean`).

The module contains no `unsafe`, allocates nothing, and calls no `panic!`,
`unwrap`, `expect` or `unreachable!`; the one construct that can panic is
an array's index, which G3.2 keeps in bounds. Items follow the program's
order, sequences in the order a walk of the program first meets them, so
the same program gives the same bytes on every host. The printer refuses a
program `Core.check` refuses, and a program whose Rust names would clash;
the refusal names the program's name that clashes.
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
/-- The locals a statement binds, with the arms' bindings and the loops'
values. -/
def Stmt.binds : Stmt → List String
  | .let_ n _ _ e => n :: e.binds
  | .for_ n _ body => n :: Stmt.bindsAll body
  | .ite c yes no => c.binds ++ Stmt.bindsAll yes ++ Stmt.bindsAll no
  | .ghost body => Stmt.bindsAll body
  | .match_ s cases => s.binds ++ Case.bindsAll cases
  | .emit e | .assign _ e => e.binds
  | .call _ args => args.flatMap Expr.binds

/-- The locals statements bind. -/
def Stmt.bindsAll : List Stmt → List String
  | [] => []
  | s :: ss => s.binds ++ Stmt.bindsAll ss

/-- The locals cases bind. -/
def Case.bindsAll : List Case → List String
  | [] => []
  | .mk _ bs body :: ks => bs ++ Stmt.bindsAll body ++ Case.bindsAll ks

/-- The names the arms of an expression bind. -/
def Expr.binds : Expr → List String
  | .match_ s arms => s.binds ++ Arm.bindsAll arms
  | _ => []

/-- The names arms bind. -/
def Arm.bindsAll : List Arm → List String
  | [] => []
  | .mk _ bs e :: as => bs ++ e.binds ++ Arm.bindsAll as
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

/-- The records and enumerations whose `DEFAULT` the module prints: those
the slots of its sequences need. -/
def Prog.defaults (p : Prog) : List String :=
  dedup (p.seqs.flatMap fun (t, _) => defaultsN p (p.records.length + p.enums.length + t.depth + 1) t)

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

/-- The first name of `ns` that stands twice, if any. -/
def twice? (ns : List String) : Option String :=
  let rec go : List String → List String → Option String
    | _, [] => none
    | seen, n :: rest => if seen.contains n then some n else go (n :: seen) rest
  go [] ns

/-- Whether the program's Rust names are distinct where Rust needs them
distinct, and none is reserved; the refusal names the clash. -/
def checkNames (p : Prog) : M Unit := do
  let types := p.domains.map (upper ·.name) ++ p.records.map (upper ·.name) ++
    p.enums.map (upper ·.name) ++ dedup (p.seqs.flatMap fun (t, n) => [(Ty.seq t n).rust, s!"Len{n}"]) ++
    ["Outbox"]
  if let some n := twice? types then .error s!"two declarations printed as the Rust type `{n}`"
  for r in p.records do
    let fs := (r.fields.filter (!r.isGhost ·.1)).map (lower ·.1)
    if let some n := twice? ("new" :: fs) then .error s!"record `{r.name}`: two members printed as `{n}`"
  for e in p.enums do
    if let some n := twice? (e.variants.map (upper ·.name)) then
      .error s!"enumeration `{e.name}`: two variants printed as `{n}`"
  let getters := ((p.record? p.state).map fun d => (d.fields.filter (!d.isGhost ·.1)).map (lower ·.1)).getD []
  if let some n := twice? ("new" :: getters ++ p.fns.map (lower ·.name)) then
    .error s!"two methods of the state printed as `{n}`"
  for f in p.fns do
    let locals := f.params.map (·.1) ++ Stmt.bindsAll f.body ++ (f.result.map (·.2.binds)).getD []
    for n in locals do
      if (reserved ++ ["a_"]).contains (snake n) then
        .error s!"function `{f.name}`: the local `{n}` takes a name the printer reserves"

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
   "//! that cannot panic, but an array's index, and equals `Core.eval`'s operation whenever the",
   "//! program's obligations (G3) hold."]

/-- The module of a program, its items separated by blank lines. -/
def moduleText (name : String) (p0 : Prog) : M String := do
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
  let items := domains ++ lens ++ records ++ enums ++ seqTexts ++ [outbox] ++ impl
  pure ("\n".intercalate (license ++ [""] ++ moduleDoc name) ++ "\n\n" ++
    "\n\n".intercalate (items.map ("\n".intercalate ·)) ++ "\n")

end UltrastateGraph.Emit
