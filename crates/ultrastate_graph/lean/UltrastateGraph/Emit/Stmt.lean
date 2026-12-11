-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Expr

/-!
The printer of statements and functions: each `Core` statement to lines of
Rust, syntax-directed, and each function to a method of the state's struct.

A function that only reads takes the state as `self` (by reference if it
is larger than 256 bytes); an action takes `&mut self`. A function takes
`event` only if it names the event or calls a function that does
(`takesEvent`), and an action takes `outbox: &mut Outbox` only if it emits
or calls an action that does (`takesOutbox`), so that an entry action,
which no event reaches, takes none. A parameter, a local or a binding the
code does not read is named with a leading `_`, a local is `mut` only if a
later statement assigns to it, and nested `if`s without `else` are joined
by `&&`, as Rust's lints require. An assignment to an element at an index
that is no constant is a block: the value and each such index bound at
once, then the element written through `get_mut`, which borrows the place
only after they are read.
-/

namespace UltrastateGraph.Emit

open UltrastateGraph.Core

/-- One level of indentation. -/
def tab : String := "    "

/-- A place as the left side of an assignment: the place, whether it is a
slot to write through `*`, the indexes that are no constant, and the
`if let` lines that open before it. An element at the `k`-th index that
is no constant is reached as `slot{k}_` through `get_mut(i{k}_)`, whose
`None` G3.2 rules out, `i{k}_` that index bound before; a sequence's
element through its array. -/
def lvalue (c : Ctx) : Place → M (String × Bool × List String × List String)
  | .var n => pure (if c.unread.contains n then "_" ++ snake n else lower n, false, [], [])
  | .state => pure ("*self", false, [], [])
  | .field .state f => pure (s!"self.{lower f}", false, [], [])
  | .field p f => do
    let (base, _, ixs, opens) ← lvalue c p
    pure (s!"{base}.{lower f}", false, ixs, opens)
  | .index p i => do
    let (base, _, ixs, opens) ← lvalue c p
    let ix ← index c i (← pe c i)
    let arr := match ← placeTy c.sc p with
      | .seq _ _ => s!"{base}.items"
      | _ => base
    if constIndex i then pure (s!"{arr}[{ix}]", false, ixs, opens)
    else
      let k := opens.length
      let slot := s!"slot{k}_"
      pure (slot, true, ixs ++ [ix], opens ++ [s!"if let Some({slot}) = {arr}.get_mut(i{k}_) \{"])

/-- The arguments of a call of `g`: the event if `g` takes it, the outbox
if `g` takes it, then each argument as its parameter takes it, by value or
by reference. -/
def callArgs (c : Ctx) (g : Fn) (args : List Expr) : M (List String) := do
  let os ← peAll c args
  let xs ← (g.params.zip (args.zip os)).mapM fun ((_, t), (a, o)) => do
    let x ← coerce c a o t
    pure (if byValue c.prog t then x.1
          else match a with
            | .var n => if c.refs.contains n then lower n else "&" ++ wrap pUnary x
            | _ => "&" ++ wrap pUnary x)
  let ev := if takesEvent c.prog g.name then ["event"] else []
  let out := if takesOutbox c.prog g.name then ["outbox"] else []
  pure (ev ++ out ++ xs)

/-- The lines of an `if` whose conditions are `conds`, joined by `&&`, its
body `yes` and its `else` lines `no`, printed: an `else` holding one `if`
becomes `else if`. -/
def ifLines (ind : String) (conds : List Out) (yes no : List String) (noIsIf : Bool) : List String :=
  let cond := match conds with
    | [o] => o.1
    | _ => " && ".intercalate (conds.map (wrap pAnd))
  let head := s!"{ind}if {cond} \{"
  let tail :=
    if no.isEmpty then [s!"{ind}}"]
    else if noIsIf then
      match no with
      | first :: rest => s!"{ind}} else {first.drop ind.length}" :: rest
      | [] => [s!"{ind}}"]
    else s!"{ind}} else \{" :: no ++ [s!"{ind}}"]
  head :: yes ++ tail

/-- A condition as `ifLines` takes it: in parentheses if a struct literal
stands outside every bracket in it. -/
def condOut (e : Expr) (o : Out) : Out :=
  if e.exterior then (s!"({o.1})", pPost) else o

/-- The name a binding is printed with: its own if the code reads it, with
a leading `_` otherwise. -/
def bindName (used : Bool) (n : String) : String :=
  if used then lower n else "_" ++ snake n

mutual
/-- The lines of statements, in order, at indentation `ind`; `tail` is the
function's result, which a local of the function's body may reach. -/
def pss (c : Ctx) (ind : String) (tail : Option Expr) : List Stmt → M (List String)
  | [] => pure []
  | .let_ n t m e :: ss => do
    let v ← coerce c e (← pe c e) t
    let used := Stmt.namesAny n ss || tail.any (·.names n)
    let mutable := m && Stmt.assignsAny n ss
    let line := s!"{ind}let {if mutable then "mut " else ""}{bindName used n}: {t.rust} = {v.1};"
    let c' := c.bind n t m
    pure (line :: (← pss { c' with unread := if used then c'.unread else n :: c'.unread } ind tail ss))
  | s :: ss => do pure ((← ps c ind s) ++ (← pss c ind tail ss))
  termination_by ss => sizeOf ss

/-- The lines of one statement at indentation `ind`. -/
def ps (c : Ctx) (ind : String) : Stmt → M (List String)
  | .let_ n t _ e => do
    let v ← coerce c e (← pe c e) t
    pure [s!"{ind}let _{snake n}: {t.rust} = {v.1};"]
  | .assign p e => do
    let t ← placeTy c.sc p
    let v ← coerce c e (← pe c e) t
    let (place, slot, ixs, opens) ← lvalue c p
    if opens.isEmpty then return [s!"{ind}{place} = {v.1};"]
    -- The value and the indexes are bound before `get_mut` borrows the
    -- place, as they may read it; in a block, so that no binding shadows
    -- another.
    let names := "v_" :: (List.range ixs.length).map (s!"i{·}_")
    let bind := s!"{ind}{tab}let ({", ".intercalate names}) = ({", ".intercalate (v.1 :: ixs)});"
    let depth := opens.length
    let indent (k : Nat) := ind ++ tab ++ String.join (List.replicate k tab)
    pure ([s!"{ind}\{", bind] ++ (opens.zipIdx.map fun (o, k) => indent k ++ o) ++
      [indent depth ++ s!"{if slot then "*" else ""}{place} = v_;"] ++
      ((List.range depth).reverse.map fun k => indent k ++ "}") ++ [s!"{ind}}"])
  | .ite cnd [inner@(.ite _ _ [])] [] => do
    psIf c ind [condOut cnd (← pe c cnd)] inner
  | .ite cnd yes [s@(.ite _ _ _)] => do
    let yl ← pss c (ind ++ tab) none yes
    pure (ifLines ind [condOut cnd (← pe c cnd)] yl (← ps c ind s) true)
  | .ite cnd yes no => do
    let yl ← pss c (ind ++ tab) none yes
    pure (ifLines ind [condOut cnd (← pe c cnd)] yl (← pss c (ind ++ tab) none no) false)
  | .for_ n d body => do
    let lines ← pss (c.bind n (.dom d)) (ind ++ tab) none body
    pure (s!"{ind}for {bindName (Stmt.namesAny n body) n} in {upper d}::VALUES \{" :: lines ++ [s!"{ind}}"])
  | .emit e => do
    let v ← coerce c e (← pe c e) (.enum c.prog.output)
    pure [s!"{ind}*outbox = outbox.push({v.1});"]
  | .call f args => do
    let g ← c.fn f
    let call := s!"self.{lower f}({", ".intercalate (← callArgs c g args)})"
    match g.result with
    | some (t, _) => pure [s!"{ind}let _: {t.rust} = {call};"]
    | none => pure [s!"{ind}{call};"]
  | .match_ s cases => do
    let t ← c.ty s
    let names ← armNamesOf c t
    let arms ← psCases c (ind ++ tab) t names cases
    pure (s!"{ind}match {scrutinee s (← pe c s)} \{" :: arms ++ [s!"{ind}}"])
  | .ghost _ => pure []
  termination_by s => sizeOf s

/-- The lines of an `if` with no `else` whose condition is `conds` and
the condition of `s`, an `if` itself: one `if` of both, joined by `&&`. -/
def psIf (c : Ctx) (ind : String) (conds : List Out) : Stmt → M (List String)
  | .ite cnd [inner@(.ite _ _ [])] [] => do
    psIf c ind (conds ++ [condOut cnd (← pe c cnd)]) inner
  | .ite cnd yes _ => do
    let yl ← pss c (ind ++ tab) none yes
    pure (ifLines ind (conds ++ [condOut cnd (← pe c cnd)]) yl [] false)
  | _ => .error "an `if` joined to a statement that is no `if`"
  termination_by s => sizeOf s

/-- The arms of a `match` statement on a value of `t`, of `left` the names
no arm before matches. -/
def psCases (c : Ctx) (ind : String) (t : Ty) (left : List String) : List Case → M (List String)
  | [] => pure []
  | .mk name binds body :: rest => do
    let now := newlyMatched left name
    if now.isEmpty then psCases c ind t left rest else
    let sc ← Check.bindArm c.sc t name binds
    let inner : Ctx := { c with sc, refs := c.refs.filter (!binds.contains ·) }
    let pat ← armPattern c t name now binds (Stmt.namesAny · body)
    let lines ← pss inner (ind ++ tab) none body
    let arm := if lines.isEmpty then [s!"{ind}{pat} => \{}"]
      else s!"{ind}{pat} => \{" :: lines ++ [s!"{ind}}"]
    pure (arm ++ (← psCases c ind t (left.filter (!now.contains ·)) rest))
  termination_by ks => sizeOf ks
end

/-- The doc comment lines naming the `Core` definition an item came from,
and the section of the reference it implements, if any. -/
def origin (ind what name : String) (ref : Option String := none) : List String :=
  s!"{ind}/// From `Core` {what} `{name}`." ::
    (ref.map fun r => [s!"{ind}///", s!"{ind}/// Reference: {r}."]).getD []

/-- What the body of `f` is printed in, `before` the functions before it:
its parameters in scope, those larger than 256 bytes by reference. -/
def fnCtx (p : Prog) (before : List Fn) (f : Fn) : Ctx :=
  { prog := p,
    sc := { prog := p, fn := f, before, locals := f.params.map fun (n, t) => (n, t, false) },
    refs := (f.params.filter fun (_, t) => !byValue p t).map (·.1),
    selfValue := f.kind == .reads && byValue p (.record p.state),
    eventRef := !byValue p (.enum p.event) }

/-- What the body of the function named `name` is printed in. -/
def fnCtxOf (p : Prog) (name : String) : M Ctx :=
  match p.fn? name with
  | some f => .ok (fnCtx p (p.fns.takeWhile (·.name != name)) f)
  | none => .error s!"no function `{name}`"

/-- A function of the program as a method of the state's struct, at
indentation `ind`. `before` are the functions before it. -/
def fnText (p : Prog) (before : List Fn) (f : Fn) (ind : String) : M (List String) := do
  let c := fnCtx p before f
  let sc := c.sc
  let selfValue := c.selfValue
  let eventTy := Ty.enum p.event
  let used (n : String) := Stmt.namesAny n f.body || (f.result.map (·.2.names n)).getD false
  let recvText := if f.kind == .action then "&mut self" else if selfValue then "self" else "&self"
  let evParam := if takesEvent p f.name then
      [s!"event: {if byValue p eventTy then "" else "&"}{eventTy.rust}"] else []
  let outParam := if f.kind == .action && takesOutbox p f.name then ["outbox: &mut Outbox"] else []
  let params := f.params.map fun (n, t) =>
    s!"{bindName (used n) n}: {if byValue p t then "" else "&"}{t.rust}"
  let all := recvText :: evParam ++ outParam ++ params
  let ret := match f.result with
    | some (t, _) => s!" -> {t.rust}"
    | none => ""
  -- The function's body: after its parameters, its body's scope is the
  -- scope its result is typed in.
  let body ← pss c (ind ++ tab) (f.result.map (·.2)) f.body
  let after ← match checkStmts sc f.body with
    | .ok s => pure s
    | .error m => .error m
  let tailLines ← match f.result with
    | some (t, e) => do
      let c' : Ctx := { c with sc := after }
      let v ← coerce c' e (← pe c' e) t
      pure [s!"{ind}{tab}{v.1}"]
    | none => pure []
  let inner := body ++ tailLines
  let kind := if f.kind == .action then "action" else "function"
  let expects :=
    (if all.length > 7 then
      [s!"{ind}#[expect(clippy::too_many_arguments, reason = \"one argument for each parameter of the `Core` function\")]"]
     else []) ++
    (if inner.length > 70 then
      [s!"{ind}#[expect(clippy::too_many_lines, reason = \"one line for each line of the `Core` function\")]"]
     else [])
  let sig := s!"{ind}pub fn {lower f.name}({", ".intercalate all}){ret}"
  let lines := if inner.isEmpty then [sig ++ " {}"] else (sig ++ " {") :: inner ++ [s!"{ind}}"]
  pure (origin ind kind f.name f.ref ++ expects ++ lines)

end UltrastateGraph.Emit
