-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Syntax

/-!
`core! { … }`: a readable syntax for `Core` programs, by Lean macros. A
program expands to the `Prog` of `Syntax.lean` it denotes, constructor by
constructor, so a definition written in it is the same term as one
written as the AST.

A program lists its items, each on its own line, all starting in one
column (a bound or an outbox ends where the next item begins):

* `domain D := lo ..= hi`, with an optional `where p`; `lo` and `hi` are
  Lean terms of type `Int`, so a bound may name a size parameter. A domain
  without one of its bounds is refused.
* `record R { f : T, … }`, with an optional `where p` relating its fields.
* `enum E { V, W { f : T, … }, … }`.
* `state R`, `event E`, `output E`, `outbox k`.
* `reads f(x : T, …) -> T { … }` and `action f(x : T, …) { … }`, the
  arrow and result optional, a `#[ref = "…"]` before either optional.

Types are `bool`, `u8` … `i64`, a declared name, `[T; n]`, `Seq T n` and
`Option T`. Expressions follow Rust's operators and their precedence;
`5u8` is an integer constant of a representation, `(t : u8)` one computed
by the Lean term `t`. A block's statements follow one another, each
optionally ended by `;`. A function with a result ends with the
expression it returns.

A type named by its name is resolved against the program's own
declarations while the program expands: the macro reads every `domain`,
`record` and `enum` of the block first, then expands each name to
`Ty.dom`, `Ty.record` or `Ty.enum`. It refuses a name that none of them
declares, or that names a domain and a record or enumeration, or a record
and an enumeration. Record and variant fields constructed by name are put
in their declared order the same way.
-/

namespace UltrastateGraph.Core

/-! ### Syntax categories -/

/-- A type of `Core`. -/
declare_syntax_cat core_ty (behavior := both)
/-- A term of the predicate language: a variable, a constant, a remainder. -/
declare_syntax_cat core_pterm
/-- A predicate of a domain or a record. -/
declare_syntax_cat core_pred (behavior := both)
/-- An expression. -/
declare_syntax_cat core_expr
/-- The pattern of a `match` arm. -/
declare_syntax_cat core_pat
/-- An arm of a `match`. -/
declare_syntax_cat core_arm
/-- A statement, or an expression standing where a statement may. -/
declare_syntax_cat core_stmt (behavior := both)
/-- An item of a program: a declaration, the program's header, a function. -/
declare_syntax_cat core_item (behavior := both)
/-- A field of a record: `x : T`, `durable x : T` or `ghost x : T`. -/
declare_syntax_cat core_field (behavior := both)

/-! ### Types -/

/-- `bool`, a representation `u8` … `i64`, or a declared domain, record or
enumeration. -/
syntax:max (name := tyName) ident : core_ty
/-- An array: `[T; n]`, `n` a Lean term of type `Nat`. -/
syntax:max (name := tyArr) "[" core_ty "; " term "]" : core_ty
/-- A bounded sequence: `Seq T n`, `n` a Lean term of type `Nat`. -/
syntax:max (name := tySeq) &"Seq" core_ty:max term:max : core_ty
/-- An optional value: `Option T`. -/
syntax:max (name := tyOpt) &"Option" core_ty:max : core_ty
/-- A type in parentheses. -/
syntax:max (name := tyParen) "(" core_ty ")" : core_ty

/-! ### Predicates -/

/-- A variable: `x` in a domain, a field in a record. -/
syntax:max (name := ptVar) ident : core_pterm
/-- A constant. -/
syntax:max (name := ptNum) num : core_pterm
/-- A negative constant: `-5`. -/
syntax:max (name := ptNeg) "-" noWs num : core_pterm
/-- A constant computed by a Lean term: `(t : Int)`. -/
syntax:max (name := ptLean) "(" term " : " &"Int" ")" : core_pterm
/-- The remainder by a constant: `t % 2`. -/
syntax:75 (name := ptRem) core_pterm:75 " % " num : core_pterm
/-- The remainder by a constant computed by a Lean term: `t % (m)`. -/
syntax:75 (name := ptRemLean) core_pterm:75 " % " "(" term ")" : core_pterm

/-- The predicate that always holds. -/
syntax:max (name := pTrue) &"true" : core_pred
/-- `a < b`. -/
syntax:40 (name := pLt) core_pterm " < " core_pterm : core_pred
/-- `a <= b`. -/
syntax:40 (name := pLe) core_pterm " <= " core_pterm : core_pred
/-- `a == b`. -/
syntax:40 (name := pEq) core_pterm " == " core_pterm : core_pred
/-- `a != b`. -/
syntax:40 (name := pNe) core_pterm " != " core_pterm : core_pred
/-- `a >= b`. -/
syntax:40 (name := pGe) core_pterm " >= " core_pterm : core_pred
/-- `a > b`. -/
syntax:40 (name := pGt) core_pterm " > " core_pterm : core_pred
/-- `p && q`. -/
syntax:35 (name := pAnd) core_pred:35 " && " core_pred:36 : core_pred
/-- `p || q`. -/
syntax:30 (name := pOr) core_pred:30 " || " core_pred:31 : core_pred
/-- `!p`. -/
syntax:max (name := pNot) "!" core_pred:max : core_pred
/-- A predicate in parentheses. -/
syntax:max (name := pParen) "(" core_pred ")" : core_pred

/-! ### Expressions

The levels follow Rust's precedence, highest first: field, index and
method call; `!`; `* / %`; `+ -`; `<< >>`; `&`; `^`; `|`; comparisons,
which do not chain; `&&`; `||`; `if … then … else …`. -/

/-- A field of a record constructed by name: `f: e`. -/
syntax coreField := ident ": " core_expr

/-- An integer constant of a representation: `5u8`. -/
syntax:max (name := eNum) num noWs ident : core_expr
/-- A negative integer constant of a representation: `-5i8`. -/
syntax:max (name := eNeg) "-" noWs num noWs ident : core_expr
/-- An integer constant computed by a Lean term: `(t : u8)`. -/
syntax:max (name := eLean) "(" term " : " ident ")" : core_expr
/-- `true`, `false`, `state`, `event`, a local, or a path of fields of one:
`state.log`. -/
syntax:max (name := ePath) ident : core_expr
/-- An expression in parentheses. -/
syntax:max (name := eParen) "(" core_expr ")" : core_expr
/-- A call of a function, `Some(e)`, or a method on a path: `state.log.len()`. -/
syntax:max (name := eCall) ident "(" core_expr,* ")" : core_expr
/-- A record constructed by name, its fields in any order: `R { f: e, … }`.
It parses as a whole or not at all, so the block after `if c` or
`match e` is never read as one. -/
syntax:max (name := eRecord) atomic(ident " { " coreField,+,? " }") : core_expr
/-- A variant without fields: `E::V`. -/
syntax:max (name := eVariant) ident "::" ident : core_expr
/-- A variant constructed by position, `E::V(e, …)`, or a domain's checked
narrowing, `D::new(e)`. -/
syntax:max (name := eVariantArgs) ident "::" ident "(" core_expr,* ")" : core_expr
/-- An integer held in a wider representation: `u16::from(e)`. -/
syntax:max (name := eWiden) ident "::" "from" "(" core_expr ")" : core_expr
/-- A variant constructed by name: `E::V { f: e, … }`; as a whole or not
at all, as a record. -/
syntax:max (name := eVariantFields) atomic(ident "::" ident " { " coreField,+,? " }") : core_expr
/-- No value of a type: `None::<T>`. -/
syntax:max (name := eNone) ident "::" "<" core_ty ">" : core_expr
/-- An empty sequence: `Seq::<T, n>::new()`, `n` a Lean term. -/
syntax:max (name := eEmpty) ident "::" "<" core_ty ", " term:max ">" "::" ident "(" ")" : core_expr
/-- An array of `n` copies of a value: `[e; n]`, `n` a Lean term. -/
syntax:max (name := eFill) "[" core_expr "; " term "]" : core_expr
/-- A field: `e.f`. -/
syntax:max (name := eField) core_expr:max noWs "." noWs ident : core_expr
/-- A method call: `e.len()`, `e.push(v)`, `a.min(b)`. -/
syntax:max (name := eMethod) core_expr:max noWs "." noWs ident "(" core_expr,* ")" : core_expr
/-- An element of an array or a sequence: `e[i]`. -/
syntax:max (name := eIndex) core_expr:max noWs "[" core_expr "]" : core_expr
/-- `!e`. -/
syntax:90 (name := eNot) "!" core_expr:90 : core_expr
/-- `a * b`. -/
syntax:75 (name := eMul) core_expr:75 " * " core_expr:76 : core_expr
/-- `a / b`. -/
syntax:75 (name := eDiv) core_expr:75 " / " core_expr:76 : core_expr
/-- `a % b`. -/
syntax:75 (name := eRem) core_expr:75 " % " core_expr:76 : core_expr
/-- `a + b`. -/
syntax:70 (name := eAdd) core_expr:70 " + " core_expr:71 : core_expr
/-- `a - b`. -/
syntax:70 (name := eSub) core_expr:70 " - " core_expr:71 : core_expr
/-- `a << b`. -/
syntax:65 (name := eShl) core_expr:65 " << " core_expr:66 : core_expr
/-- `a >> b`. -/
syntax:65 (name := eShr) core_expr:65 " >> " core_expr:66 : core_expr
/-- `a & b`. -/
syntax:60 (name := eBand) core_expr:60 " & " core_expr:61 : core_expr
/-- `a ^ b`. -/
syntax:55 (name := eBxor) core_expr:55 " ^ " core_expr:56 : core_expr
/-- `a | b`. -/
syntax:50 (name := eBor) core_expr:50 " | " core_expr:51 : core_expr
/-- `a < b`. -/
syntax:40 (name := eLt) core_expr:41 " < " core_expr:41 : core_expr
/-- `a <= b`. -/
syntax:40 (name := eLe) core_expr:41 " <= " core_expr:41 : core_expr
/-- `a == b`. -/
syntax:40 (name := eEq) core_expr:41 " == " core_expr:41 : core_expr
/-- `a != b`. -/
syntax:40 (name := eNe) core_expr:41 " != " core_expr:41 : core_expr
/-- `a >= b`. -/
syntax:40 (name := eGe) core_expr:41 " >= " core_expr:41 : core_expr
/-- `a > b`. -/
syntax:40 (name := eGt) core_expr:41 " > " core_expr:41 : core_expr
/-- `a && b`. -/
syntax:35 (name := eAnd) core_expr:35 " && " core_expr:36 : core_expr
/-- `a || b`. -/
syntax:30 (name := eOr) core_expr:30 " || " core_expr:31 : core_expr
/-- `if c then a else b`. -/
syntax:20 (name := eIte) "if " core_expr " then " core_expr " else " core_expr : core_expr
/-- `match e { P => …, … }`: in an expression, each arm's body is an
expression; in a statement, a statement or a block. -/
syntax:max (name := eMatch) "match " core_expr " { " (core_arm ","?)* " }" : core_expr

/-- The pattern matching every value. -/
syntax:max (name := patWild) "_" : core_pat
/-- A variant, binding its first fields by position: `V`, `V(a, b)`,
`Some(x)`, `None`. -/
syntax:max (name := patName) ident ("(" ident,* ")")? : core_pat
/-- A variant named with its enumeration: `E::V`, `E::V(a, b)`. -/
syntax:max (name := patPath) ident "::" ident ("(" ident,* ")")? : core_pat

/-! ### Statements -/

/-- A block of statements, each optionally ended by `;`. -/
syntax coreBlock := " { " (core_stmt ";"?)* " }"

/-- An arm whose body is a block. -/
syntax (name := armBlock) core_pat " => " coreBlock : core_arm
/-- An arm whose body is one statement or expression. -/
syntax (name := armOne) core_pat " => " core_stmt : core_arm

/-- `let x : T := e`, or `let mut x : T := e` for a local later statements
assign. -/
syntax (name := sLet) "let " (&"mut")? ident " : " core_ty " := " core_expr : core_stmt
/-- An assignment to a place: a local, the state, a field or an element of
one: `state.log[i] := e`. -/
syntax (name := sAssign) core_expr " := " core_expr : core_stmt
/-- `if c { … }`. -/
syntax (name := sIf) "if " core_expr coreBlock : core_stmt
/-- `if c { … } else { … }`. -/
syntax (name := sIfElse) "if " core_expr coreBlock " else " coreBlock : core_stmt
/-- `if c { … } else if …`. -/
syntax (name := sIfElseIf) "if " core_expr coreBlock " else " core_stmt : core_stmt
/-- `for x in D { … }`: the block once for each value of the domain `D`. -/
syntax (name := sFor) "for " ident " in " ident coreBlock : core_stmt
/-- `emit e`: an output put in the outbox. -/
syntax (name := sEmit) &"emit" core_expr : core_stmt
/-- `ghost { … }`: a ghost update. -/
syntax (name := sGhost) &"ghost" coreBlock : core_stmt
/-- An expression: a call of an action, a `match`, or a function's result. -/
syntax (name := sExpr) core_expr : core_stmt

/-! ### Items -/

/-- A field or a parameter: `x : T`. -/
syntax coreParam := ident " : " core_ty
/-- A variant, with its fields: `V`, `V { f : T, … }`. -/
syntax coreVariant := ident (" { " coreParam,*,? " }")?
/-- The section of the reference a function implements. -/
syntax coreRef := "#[" &"ref" " = " str "]"

/-- A domain with its bounds, `lo ..= hi`, and an optional predicate of
`x`. A missing bound is parsed, to be refused with its name. -/
syntax (name := iDomain) withPosition(&"domain" ident " := " (colGt term)? " ..= " (colGt term)?
  (" where " core_pred)?) : core_item
/-- A domain written as `.. hi`, `..` or `lo..hi`, parsed to be refused. -/
syntax (name := iDomainOpen) withPosition(&"domain" ident " := " (colGt term)? " .. " (colGt term)?
  (" where " core_pred)?) : core_item
/-- A domain written without `..=`, parsed to be refused. Lean reads
`lo ..` and `lo .. hi` as an application of `lo` to `..`, so these forms
arrive here. -/
syntax (name := iDomainBare) withPosition(&"domain" ident " := " (colGt term)?
  (" where " core_pred)?) : core_item
/-- A field kept across a crash, or not. -/
syntax (name := fPlain) coreParam : core_field
/-- A field kept across a crash. -/
syntax (name := fDurable) &"durable" coreParam : core_field
/-- A field kept for proofs only. -/
syntax (name := fGhost) &"ghost" coreParam : core_field
/-- A record, its fields, and an optional relation between them. -/
syntax (name := iRecord) &"record" ident " { " core_field,*,? " }" (" where " core_pred)? : core_item
/-- An enumeration and its variants. -/
syntax (name := iEnum) &"enum" ident " { " coreVariant,*,? " }" : core_item
/-- The record of the program's state. -/
syntax (name := iState) &"state" ident : core_item
/-- The enumeration of the program's events. -/
syntax (name := iEvent) &"event" ident : core_item
/-- The enumeration of the program's outputs. -/
syntax (name := iOutput) &"output" ident : core_item
/-- How many outputs one step may emit, a Lean term of type `Nat`. -/
syntax (name := iOutbox) withPosition(&"outbox" colGt term) : core_item
/-- A function that only reads. -/
syntax (name := iReads) (coreRef)? &"reads" ident "(" coreParam,* ")" (" -> " core_ty)? coreBlock :
  core_item
/-- An action: a function that may also assign to the state and emit. -/
syntax (name := iAction) (coreRef)? &"action" ident "(" coreParam,* ")" (" -> " core_ty)? coreBlock :
  core_item

/-- A program: its declarations, its header and its functions, in order. -/
syntax (name := coreProg) "core! " " { " core_item* " }" : term

/-! ### Expansion -/

/-- The names a program declares: its domains, its records with their
fields, its enumerations with their variants and their fields, each in
order. -/
structure Decls where
  domains : List String := []
  records : List (String × List String) := []
  enums : List (String × List (String × List String)) := []

/-- The string parts of a name, outermost first. -/
def nameParts : Lean.Name → List String
  | .str p s => nameParts p ++ [s]
  | .num p _ => nameParts p
  | .anonymous => []

/-- The parts of a path written as one identifier: `state.log` is
`["state", "log"]`. -/
def pathOf (id : Lean.Syntax) : List String :=
  nameParts id.getId.eraseMacroScopes

/-- The name an identifier writes, as one string. -/
def nameOf (id : Lean.Syntax) : String :=
  id.getId.eraseMacroScopes.toString (escape := false)

/-- A string as a Lean term. -/
def strTerm (s : String) : Lean.Term :=
  Lean.quote s

/-- The constructor of the representation Rust writes as `s`. -/
def repCtor? : String → Option Lean.Name
  | "u8" => some ``Rep.u8 | "u16" => some ``Rep.u16
  | "u32" => some ``Rep.u32 | "u64" => some ``Rep.u64
  | "i8" => some ``Rep.i8 | "i16" => some ``Rep.i16
  | "i32" => some ``Rep.i32 | "i64" => some ``Rep.i64
  | _ => none

/-- The representation an identifier names, or a refusal at it. -/
def repOf (id : Lean.Syntax) : Lean.MacroM Lean.Term :=
  match repCtor? (nameOf id) with
  | some r => pure (Lean.mkCIdent r)
  | none => Lean.Macro.throwErrorAt id s!"`{nameOf id}` is no representation; write one of u8 … i64"

/-- The constructor of the comparison a predicate rule writes. -/
def cmpOf? (k : Lean.SyntaxNodeKind) : Option Lean.Name :=
  if k == ``pLt then some ``Cmp.lt else if k == ``pLe then some ``Cmp.le
  else if k == ``pEq then some ``Cmp.eq else if k == ``pNe then some ``Cmp.ne
  else if k == ``pGe then some ``Cmp.ge else if k == ``pGt then some ``Cmp.gt
  else none

/-- The constructor of the operator a binary expression rule writes. -/
def binOf? (k : Lean.SyntaxNodeKind) : Option Lean.Name :=
  [(``eMul, ``BinOp.mul), (``eDiv, ``BinOp.div), (``eRem, ``BinOp.rem),
   (``eAdd, ``BinOp.add), (``eSub, ``BinOp.sub), (``eShl, ``BinOp.shl),
   (``eShr, ``BinOp.shr), (``eBand, ``BinOp.band), (``eBxor, ``BinOp.bxor),
   (``eBor, ``BinOp.bor), (``eLt, ``BinOp.lt), (``eLe, ``BinOp.le),
   (``eEq, ``BinOp.eq), (``eNe, ``BinOp.ne), (``eGe, ``BinOp.ge),
   (``eGt, ``BinOp.gt), (``eAnd, ``BinOp.and), (``eOr, ``BinOp.or)].lookup k

/-- A list of terms as a Lean list. -/
def listTerm (xs : Array Lean.Term) : Lean.MacroM Lean.Term :=
  `([$xs,*])

namespace Decls

variable (d : Decls)

/-- Whether `n` names a record. -/
def isRecord (n : String) : Bool := d.records.any (·.1 == n)

/-- The variants of the enumeration `n`, if it is one. -/
def variants? (n : String) : Option (List (String × List String)) := d.enums.lookup n

/-- The type a declared name denotes, or a refusal at the identifier. -/
def tyOf (id : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let n := nameOf id
  let dom := d.domains.contains n
  let rec_ := d.isRecord n
  let enum := (d.variants? n).isSome
  if dom && (rec_ || enum) then
    Lean.Macro.throwErrorAt id s!"`{n}` names both a domain and a record or enumeration"
  else if dom then `(Ty.dom $(strTerm n))
  else if rec_ && enum then
    Lean.Macro.throwErrorAt id s!"`{n}` names both a record and an enumeration"
  else if rec_ then `(Ty.record $(strTerm n))
  else if enum then `(Ty.enum $(strTerm n))
  else Lean.Macro.throwErrorAt id s!"no domain, record or enumeration `{n}`"

/-- The fields of the variant `v` of the enumeration `e`, or a refusal at
`at_`. -/
def variantFields (at_ : Lean.Syntax) (e v : String) : Lean.MacroM (List String) :=
  match d.variants? e with
  | none => Lean.Macro.throwErrorAt at_ s!"no enumeration `{e}`"
  | some vs =>
    match vs.lookup v with
    | some fs => pure fs
    | none => Lean.Macro.throwErrorAt at_ s!"no variant `{v}` in enumeration `{e}`"

end Decls

/-- A type. -/
partial def expTy (d : Decls) (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let k := stx.getKind
  if k == ``tyName then
    let n := nameOf stx[0]
    if n == "bool" then `(Ty.bool)
    else match repCtor? n with
      | some r => `(Ty.int $(Lean.mkCIdent r))
      | none => d.tyOf stx[0]
  else if k == ``tyArr then
    `(Ty.arr $(← expTy d stx[1]) $(⟨stx[3]⟩))
  else if k == ``tySeq then
    `(Ty.seq $(← expTy d stx[1]) $(⟨stx[2]⟩))
  else if k == ``tyOpt then
    `(Ty.opt $(← expTy d stx[1]))
  else if k == ``tyParen then expTy d stx[1]
  else Lean.Macro.throwUnsupported

/-- A term of the predicate language. -/
partial def expPTerm (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let k := stx.getKind
  if k == ``ptVar then `(Term.var $(strTerm (nameOf stx[0])))
  else if k == ``ptNum then `(Term.lit $(⟨stx[0]⟩))
  else if k == ``ptNeg then `(Term.lit (-$(⟨stx[1]⟩)))
  else if k == ``ptLean then `(Term.lit $(⟨stx[1]⟩))
  else if k == ``ptRem then `(Term.rem $(← expPTerm stx[0]) $(⟨stx[2]⟩))
  else if k == ``ptRemLean then `(Term.rem $(← expPTerm stx[0]) $(⟨stx[3]⟩))
  else Lean.Macro.throwUnsupported

/-- A predicate. -/
partial def expPred (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let k := stx.getKind
  if k == ``pTrue then `(Pred.true_)
  else if let some c := cmpOf? k then
    `(Pred.cmp $(Lean.mkCIdent c) $(← expPTerm stx[0]) $(← expPTerm stx[2]))
  else if k == ``pAnd then `(Pred.and $(← expPred stx[0]) $(← expPred stx[2]))
  else if k == ``pOr then `(Pred.or $(← expPred stx[0]) $(← expPred stx[2]))
  else if k == ``pNot then `(Pred.not $(← expPred stx[1]))
  else if k == ``pParen then expPred stx[1]
  else Lean.Macro.throwUnsupported

/-- The arguments of fields constructed by name, in the order `fs`
declares them; refused at `at_` if one is missing, unknown or given
twice. -/
def byName (at_ : Lean.Syntax) (what : String) (fs : List String)
    (named : Array (String × Lean.Syntax)) : Lean.MacroM (Array Lean.Syntax) := do
  for (f, s) in named do
    if !fs.contains f then Lean.Macro.throwErrorAt s s!"no field `{f}` in {what}"
    if (named.filter (·.1 == f)).size > 1 then
      Lean.Macro.throwErrorAt s s!"field `{f}` of {what} given twice"
  fs.toArray.mapM fun f =>
    match named.find? (·.1 == f) with
    | some (_, e) => pure e
    | none => Lean.Macro.throwErrorAt at_ s!"field `{f}` of {what} missing"

/-- The name and the expression of each field constructed by name. -/
def namedFields (fields : Lean.Syntax) : Array (String × Lean.Syntax) :=
  fields.getSepArgs.map fun f => (nameOf f[0], f[2])

/-- The variant name and the names it binds of a pattern. -/
def patOf (d : Decls) (stx : Lean.Syntax) : Lean.MacroM (String × List String) := do
  let k := stx.getKind
  let binds (opt : Lean.Syntax) : List String :=
    if opt.getNumArgs == 0 then [] else (opt[1].getSepArgs.map nameOf).toList
  if k == ``patWild then pure ("_", [])
  else if k == ``patName then pure (nameOf stx[0], binds stx[1])
  else if k == ``patPath then
    let e := nameOf stx[0]
    let v := nameOf stx[2]
    discard <| d.variantFields stx e v
    pure (v, binds stx[3])
  else Lean.Macro.throwUnsupported

mutual
/-- An expression. -/
partial def expExpr (d : Decls) (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let k := stx.getKind
  if k == ``eNum then `(Expr.num $(⟨stx[0]⟩) $(← repOf stx[1]))
  else if k == ``eNeg then `(Expr.num (-$(⟨stx[1]⟩)) $(← repOf stx[2]))
  else if k == ``eLean then `(Expr.num $(⟨stx[1]⟩) $(← repOf stx[3]))
  else if k == ``ePath then
    match pathOf stx[0] with
    | ["true"] => `(Expr.bool true)
    | ["false"] => `(Expr.bool false)
    | p => expPath p
  else if k == ``eParen then expExpr d stx[1]
  else if k == ``eCall then
    let args ← stx[2].getSepArgs.mapM (expExpr d)
    match pathOf stx[0] with
    | ["Some"] =>
      if h : args.size = 1 then `(Expr.some_ $(args[0])) else
      Lean.Macro.throwErrorAt stx "`Some` takes one argument"
    | [f] => `(Expr.call $(strTerm f) $(← listTerm args))
    | p => method stx (← expPath p.dropLast) (p.getLast!) args
  else if k == ``eRecord then
    let r := nameOf stx[0]
    match d.records.lookup r with
    | none => Lean.Macro.throwErrorAt stx[0] s!"no record `{r}`"
    | some fs =>
      let args ← byName stx s!"record `{r}`" fs (namedFields stx[2])
      `(Expr.record $(strTerm r) $(← listTerm (← args.mapM (expExpr d))))
  else if k == ``eVariant then
    let e := nameOf stx[0]
    let v := nameOf stx[2]
    discard <| d.variantFields stx e v
    `(Expr.variant $(strTerm e) $(strTerm v) [])
  else if k == ``eVariantArgs then
    let e := nameOf stx[0]
    let v := nameOf stx[2]
    let args ← stx[4].getSepArgs.mapM (expExpr d)
    if d.domains.contains e && v == "new" then
      if h : args.size = 1 then `(Expr.narrow $(args[0]) $(strTerm e)) else
      Lean.Macro.throwErrorAt stx s!"`{e}::new` takes one argument"
    else
      discard <| d.variantFields stx e v
      `(Expr.variant $(strTerm e) $(strTerm v) $(← listTerm args))
  else if k == ``eVariantFields then
    let e := nameOf stx[0]
    let v := nameOf stx[2]
    let fs ← d.variantFields stx e v
    let args ← byName stx s!"variant `{v}`" fs (namedFields stx[4])
    `(Expr.variant $(strTerm e) $(strTerm v) $(← listTerm (← args.mapM (expExpr d))))
  else if k == ``eWiden then
    `(Expr.widen $(← expExpr d stx[4]) $(← repOf stx[0]))
  else if k == ``eNone then
    if nameOf stx[0] != "None" then Lean.Macro.throwErrorAt stx[0] "write `None::<T>`" else
    `(Expr.none_ $(← expTy d stx[3]))
  else if k == ``eEmpty then
    if nameOf stx[0] != "Seq" || nameOf stx[8] != "new" then
      Lean.Macro.throwErrorAt stx "write `Seq::<T, n>::new()`"
    else `(Expr.empty $(← expTy d stx[3]) $(⟨stx[5]⟩))
  else if k == ``eFill then
    `(Expr.fill $(← expExpr d stx[1]) $(⟨stx[3]⟩))
  else if k == ``eField then
    `(Expr.field $(← expExpr d stx[0]) $(strTerm (nameOf stx[2])))
  else if k == ``eMethod then
    let args ← stx[4].getSepArgs.mapM (expExpr d)
    method stx (← expExpr d stx[0]) (nameOf stx[2]) args
  else if k == ``eIndex then
    `(Expr.index $(← expExpr d stx[0]) $(← expExpr d stx[2]))
  else if k == ``eNot then `(Expr.not $(← expExpr d stx[1]))
  else if let some op := binOf? k then
    `(Expr.bin $(Lean.mkCIdent op) $(← expExpr d stx[0]) $(← expExpr d stx[2]))
  else if k == ``eIte then
    `(Expr.ite $(← expExpr d stx[1]) $(← expExpr d stx[3]) $(← expExpr d stx[5]))
  else if k == ``eMatch then
    let arms ← stx[3].getArgs.mapM fun a => expArm d a[0]
    `(Expr.match_ $(← expExpr d stx[1]) $(← listTerm arms))
  else Lean.Macro.throwErrorAt stx "this is no expression"

/-- A path of fields from `state`, `event` or a local. -/
partial def expPath : List String → Lean.MacroM Lean.Term
  | [] => Lean.Macro.throwError "an empty path"
  | [x] =>
    if x == "state" then `(Expr.state)
    else if x == "event" then `(Expr.event)
    else `(Expr.var $(strTerm x))
  | p => do `(Expr.field $(← expPath p.dropLast) $(strTerm p.getLast!))

/-- A method on the value `b`: a sequence operation, `min` or `max`. -/
partial def method (stx : Lean.Syntax) (b : Lean.Term) (m : String) (args : Array Lean.Term) :
    Lean.MacroM Lean.Term :=
  match m, args with
  | "len", #[] => `(Expr.len $b)
  | "last", #[] => `(Expr.last $b)
  | "push", #[v] => `(Expr.push $b $v)
  | "take", #[k] => `(Expr.take $b $k)
  | "drop", #[k] => `(Expr.drop $b $k)
  | "append", #[t] => `(Expr.append $b $t)
  | "set", #[i, v] => `(Expr.set $b $i $v)
  | "min", #[a] => `(Expr.bin BinOp.min $b $a)
  | "max", #[a] => `(Expr.bin BinOp.max $b $a)
  | _, _ => Lean.Macro.throwErrorAt stx
    s!"no method `{m}` of {args.size} arguments; the methods are len(), last(), push(v), take(k), drop(k), append(s), set(i, v), min(b), max(b)"

/-- An arm of a `match` expression: its body is an expression. -/
partial def expArm (d : Decls) (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let (n, binds) ← patOf d stx[0]
  if stx.getKind == ``armOne && stx[2].getKind == ``sExpr then
    `(Arm.mk $(strTerm n) $(← listTerm (binds.toArray.map strTerm)) $(← expExpr d stx[2][0]))
  else Lean.Macro.throwErrorAt stx[2] "an arm of a `match` expression is an expression"
end

/-- A place a statement assigns to. -/
partial def expPlace (d : Decls) (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let k := stx.getKind
  let rec path : List String → Lean.MacroM Lean.Term
    | [] => Lean.Macro.throwError "an empty path"
    | [x] => if x == "state" then `(Place.state) else `(Place.var $(strTerm x))
    | p => do `(Place.field $(← path p.dropLast) $(strTerm p.getLast!))
  if k == ``ePath then path (pathOf stx[0])
  else if k == ``eParen then expPlace d stx[1]
  else if k == ``eField then
    `(Place.field $(← expPlace d stx[0]) $(strTerm (nameOf stx[2])))
  else if k == ``eIndex then
    `(Place.index $(← expPlace d stx[0]) $(← expExpr d stx[2]))
  else Lean.Macro.throwErrorAt stx "no place to assign to: a local, the state, a field or an element"

mutual
/-- A statement. -/
partial def expStmt (d : Decls) (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let k := stx.getKind
  if k == ``sLet then
    let mutable : Lean.Term ← if stx[1].getNumArgs == 0 then `(false) else `(true)
    `(Stmt.let_ $(strTerm (nameOf stx[2])) $(← expTy d stx[4]) $mutable $(← expExpr d stx[6]))
  else if k == ``sAssign then
    `(Stmt.assign $(← expPlace d stx[0]) $(← expExpr d stx[2]))
  else if k == ``sIf then
    `(Stmt.ite $(← expExpr d stx[1]) $(← expBlock d stx[2]) [])
  else if k == ``sIfElse then
    `(Stmt.ite $(← expExpr d stx[1]) $(← expBlock d stx[2]) $(← expBlock d stx[4]))
  else if k == ``sIfElseIf then
    let k' := stx[4].getKind
    if k' != ``sIf && k' != ``sIfElse && k' != ``sIfElseIf then
      Lean.Macro.throwErrorAt stx[4] "`else` takes a block or an `if`"
    `(Stmt.ite $(← expExpr d stx[1]) $(← expBlock d stx[2]) [$(← expStmt d stx[4])])
  else if k == ``sFor then
    let dom := nameOf stx[3]
    if !d.domains.contains dom then Lean.Macro.throwErrorAt stx[3] s!"no domain `{dom}`"
    `(Stmt.for_ $(strTerm (nameOf stx[1])) $(strTerm dom) $(← expBlock d stx[4]))
  else if k == ``sEmit then `(Stmt.emit $(← expExpr d stx[1]))
  else if k == ``sGhost then `(Stmt.ghost $(← expBlock d stx[1]))
  else if k == ``sExpr then
    let e := stx[0]
    let ek := e.getKind
    if ek == ``eCall then
      match pathOf e[0] with
      | [f] =>
        if f == "Some" then Lean.Macro.throwErrorAt e "`Some(e)` is no statement" else
        let args ← e[2].getSepArgs.mapM (expExpr d)
        `(Stmt.call $(strTerm f) $(← listTerm args))
      | _ => Lean.Macro.throwErrorAt e "a method call is no statement"
    else if ek == ``eMatch then
      let cases ← e[3].getArgs.mapM fun a => expCase d a[0]
      `(Stmt.match_ $(← expExpr d e[1]) $(← listTerm cases))
    else Lean.Macro.throwErrorAt e "an expression is no statement; a call of an action or a `match` is"
  else Lean.Macro.throwErrorAt stx "this is no statement"

/-- The statements of a block, as a Lean list. -/
partial def expBlock (d : Decls) (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  listTerm (← stx[1].getArgs.mapM fun s => expStmt d s[0])

/-- An arm of a `match` statement: its body is a block or one statement. -/
partial def expCase (d : Decls) (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let (n, binds) ← patOf d stx[0]
  let body ← if stx.getKind == ``armBlock then expBlock d stx[2]
    else do `([$(← expStmt d stx[2])])
  `(Case.mk $(strTerm n) $(← listTerm (binds.toArray.map strTerm)) $body)
end

/-- The names and types of fields or parameters. -/
def expParams (d : Decls) (ps : Array Lean.Syntax) : Lean.MacroM Lean.Term := do
  listTerm (← ps.mapM fun p => do `(($(strTerm (nameOf p[0])), $(← expTy d p[2]))))

/-- The `x : T` of a record's field, marked or not. -/
def fieldParam (f : Lean.Syntax) : Lean.Syntax :=
  if f.getKind == ``fPlain then f[0] else f[1]

/-- A function: `kind` is `FnKind.reads` or `FnKind.action`. Its block's
last item is its result if it declares a result type. -/
def expFn (d : Decls) (stx : Lean.Syntax) (kind : Lean.Name) : Lean.MacroM Lean.Term := do
  let name := strTerm (nameOf stx[2])
  let params ← expParams d stx[4].getSepArgs
  let items := stx[7][1].getArgs.map (·[0])
  let ref : Lean.Term ← if stx[0].getNumArgs == 0 then `(none)
    else `(some $(⟨stx[0][0][3]⟩))
  let (stmts, result) ← do
    if stx[6].getNumArgs == 0 then
      pure (items, ← `(none))
    else
      let some last := items.back?
        | Lean.Macro.throwErrorAt stx[7] "a function with a result ends with the expression it returns"
      if last.getKind != ``sExpr then
        Lean.Macro.throwErrorAt last "a function with a result ends with the expression it returns"
      let ty ← expTy d stx[6][1]
      let e ← expExpr d last[0]
      pure (items.pop, ← `(some ($ty, $e)))
  let body ← listTerm (← stmts.mapM (expStmt d))
  `(({ name := $name, kind := $(Lean.mkCIdent kind), params := $params, body := $body,
       result := $result, ref := $ref } : Fn))

/-- The refusal of a domain written without `..=`: `lo ..`, `lo .. hi`,
which Lean reads as `lo` applied to `..` and perhaps `hi`, or `lo`. -/
def refuseBare (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let n := nameOf stx[1]
  let lo := stx[3]
  if lo.getNumArgs == 0 then
    Lean.Macro.throwErrorAt stx s!"domain `{n}` has no lower bound; every domain is bounded below and above"
  let t := lo[0]
  if t.getKind == `Lean.Parser.Term.app then
    let args := t[1].getArgs
    match args.findIdx? (·.getKind == `Lean.Parser.Term.ellipsis) with
    | some i =>
      if i + 1 == args.size then
        Lean.Macro.throwErrorAt stx s!"domain `{n}` has no upper bound; every domain is bounded below and above"
      else
        Lean.Macro.throwErrorAt stx s!"domain `{n}` is an exclusive range; write its bounds as `lo ..= hi`"
    | none => pure ()
  Lean.Macro.throwErrorAt stx s!"domain `{n}` has no range; write its bounds as `lo ..= hi`"

/-- A domain, or the refusal of a missing bound. -/
def expDomain (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let n := nameOf stx[1]
  if stx.getKind == ``iDomainBare then refuseBare stx else
  if stx[3].getNumArgs == 0 then
    Lean.Macro.throwErrorAt stx s!"domain `{n}` has no lower bound; every domain is bounded below and above"
  if stx[5].getNumArgs == 0 then
    Lean.Macro.throwErrorAt stx s!"domain `{n}` has no upper bound; every domain is bounded below and above"
  if stx.getKind == ``iDomainOpen then
    Lean.Macro.throwErrorAt stx s!"domain `{n}` is an exclusive range; write its bounds as `lo ..= hi`"
  let pred ← if stx[6].getNumArgs == 0 then `(Pred.true_) else expPred stx[6][1]
  `(({ name := $(strTerm n), lo := $(⟨stx[3][0]⟩), hi := $(⟨stx[5][0]⟩), pred := $pred } : Domain))

/-- The names an item declares, added to `d`; a name of a built-in type is
refused. -/
def declare (d : Decls) (stx : Lean.Syntax) : Lean.MacroM Decls := do
  let k := stx.getKind
  let builtin (id : Lean.Syntax) : Lean.MacroM String := do
    let n := nameOf id
    if n == "bool" || (repCtor? n).isSome then
      Lean.Macro.throwErrorAt id s!"`{n}` is a built-in type"
    pure n
  if k == ``iDomain || k == ``iDomainOpen || k == ``iDomainBare then
    pure { d with domains := d.domains ++ [← builtin stx[1]] }
  else if k == ``iRecord then
    let fs := stx[3].getSepArgs.toList.map fun f => nameOf (fieldParam f)[0]
    pure { d with records := d.records ++ [(← builtin stx[1], fs)] }
  else if k == ``iEnum then
    let vs := stx[3].getSepArgs.toList.map fun v =>
      (nameOf v[0], if v[1].getNumArgs == 0 then [] else v[1][1].getSepArgs.toList.map (nameOf ·[0]))
    pure { d with enums := d.enums ++ [(← builtin stx[1], vs)] }
  else pure d

/-- The one item of a kind a program has, or a refusal at `at_`. -/
def theOne (at_ : Lean.Syntax) (items : Array Lean.Syntax) (k : Lean.SyntaxNodeKind) (what : String) :
    Lean.MacroM Lean.Syntax :=
  match items.filter (·.getKind == k) with
  | #[i] => pure i
  | #[] => Lean.Macro.throwErrorAt at_ s!"a program declares its {what}"
  | is => Lean.Macro.throwErrorAt is[1]! s!"a program declares its {what} once"

/-- A program. -/
def expProg (stx : Lean.Syntax) : Lean.MacroM Lean.Term := do
  let items := stx[2].getArgs
  let d ← items.foldlM declare {}
  let domains ← (items.filter fun i =>
    i.getKind == ``iDomain || i.getKind == ``iDomainOpen || i.getKind == ``iDomainBare).mapM expDomain
  let records ← (items.filter (·.getKind == ``iRecord)).mapM fun i => do
    let rel ← if i[5].getNumArgs == 0 then `(Pred.true_) else expPred i[5][1]
    let fields := i[3].getSepArgs
    let marked (k : Lean.SyntaxNodeKind) : Lean.MacroM Lean.Term :=
      listTerm ((fields.filter (·.getKind == k)).map fun f => strTerm (nameOf (fieldParam f)[0]))
    `(({ name := $(strTerm (nameOf i[1])), fields := $(← expParams d (fields.map fieldParam)),
         rel := $rel, durable := $(← marked ``fDurable), ghost := $(← marked ``fGhost) } : RecDecl))
  let enums ← (items.filter (·.getKind == ``iEnum)).mapM fun i => do
    let vs ← i[3].getSepArgs.mapM fun v => do
      let fs ← if v[1].getNumArgs == 0 then `([]) else expParams d v[1][1].getSepArgs
      `(({ name := $(strTerm (nameOf v[0])), fields := $fs } : Variant))
    `(({ name := $(strTerm (nameOf i[1])), variants := $(← listTerm vs) } : EnumDecl))
  let fns ← items.filterMapM fun i =>
    if i.getKind == ``iReads then some <$> expFn d i ``FnKind.reads
    else if i.getKind == ``iAction then some <$> expFn d i ``FnKind.action
    else pure none
  let state ← theOne stx items ``iState "state"
  let event ← theOne stx items ``iEvent "event"
  let output ← theOne stx items ``iOutput "output"
  let outbox ← theOne stx items ``iOutbox "outbox"
  `(({ domains := $(← listTerm domains), records := $(← listTerm records),
       enums := $(← listTerm enums), state := $(strTerm (nameOf state[1])),
       event := $(strTerm (nameOf event[1])), output := $(strTerm (nameOf output[1])),
       outbox := $(⟨outbox[1]⟩), fns := $(← listTerm fns) } : Prog))

/-- `core! { … }` expands to the `Prog` it writes. -/
@[macro coreProg] def expandCoreProg : Lean.Macro := fun stx => do
  return (← expProg stx).raw

end UltrastateGraph.Core
