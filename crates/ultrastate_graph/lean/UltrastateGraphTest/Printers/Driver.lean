-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Machine
import UltrastateGraph.Emit.Analysis

/-!
The driver of a generated module, which the printers' checks run its cases
through: a Rust module that reads and writes each type of the module as
the cases' tokens (`Codec`), and calls each constructor and function by its
`Core` name (`Driver`), and a machine's `start` and `dispatch`. Both
traits are the harness's, `lean/printers/harness.rs`.

The driver is a child module of the generated module, so that it can build
a machine's configuration, whose fields are private, from any leaf and
memory. It names the module's items as the printer names them, so a name
the printer gets wrong fails to compile; it calls nothing but `new`, the
getters, a sequence's `EMPTY`, `push`, `length` and `get`, the functions,
`start`, `dispatch` and `GRAPH.label`.
-/

namespace UltrastateGraphTest.Printers

open UltrastateGraph.Core
open UltrastateGraph.Emit

/-- An argument of type `t` read from the tokens, passed by value or by
reference as the printer passes it. -/
def argText (p : Prog) (t : Ty) : String :=
  if byValue p t then "Codec::dec(t)?" else "&Codec::dec(t)?"

/-- `Codec` for a domain: its integer. -/
def domainCodec (d : Domain) : List String :=
  [s!"impl Codec for {upper d.name} \{",
   "    fn dec(t: &mut Toks<'_>) -> Option<Self> {",
   "        Self::new(t.int()?)",
   "    }",
   "",
   "    fn enc(&self, o: &mut Vec<String>) {",
   "        self.get().enc(o);",
   "    }",
   "}"]

/-- `Codec` for a record: its fields that are no ghost fields, read
through `new` and written through the getters. -/
def recordCodec (p : Prog) (d : RecDecl) : List String :=
  let fields := d.fields.filter (!d.isGhost ·.1)
  [s!"impl Codec for {upper d.name} \{",
   "    fn dec(t: &mut Toks<'_>) -> Option<Self> {",
   s!"        Self::new({", ".intercalate (fields.map (argText p ·.2))})",
   "    }",
   "",
   "    fn enc(&self, o: &mut Vec<String>) {"] ++
  fields.map (fun (f, _) => s!"        self.{lower f}().enc(o);") ++
  ["    }", "}"]

/-- `Codec` for an enumeration: its variant's position, then its fields. -/
def enumCodec (d : EnumDecl) : List String :=
  let n := upper d.name
  let decs := d.variants.zipIdx.map fun (v, i) =>
    if v.fields.isEmpty then s!"            {i} => Some(Self::{upper v.name}),"
    else s!"            {i} => Some(Self::{upper v.name} \{ {", ".intercalate (v.fields.map fun (f, _) => s!"{lower f}: Codec::dec(t)?")} }),"
  let encs := d.variants.zipIdx.flatMap fun (v, i) =>
    if v.fields.isEmpty then [s!"            Self::{upper v.name} => {i}usize.enc(o),"]
    else [s!"            Self::{upper v.name} \{ {", ".intercalate (v.fields.map (lower ·.1))} } => \{",
          s!"                {i}usize.enc(o);"] ++
         v.fields.map (fun (f, _) => s!"                {lower f}.enc(o);") ++ ["            }"]
  [s!"impl Codec for {n} \{",
   "    fn dec(t: &mut Toks<'_>) -> Option<Self> {",
   "        match t.int::<usize>()? {"] ++ decs ++
  ["            _ => None,",
   "        }",
   "    }",
   "",
   "    fn enc(&self, o: &mut Vec<String>) {",
   "        match self {"] ++ encs ++
  ["        }", "    }", "}"]

/-- `Codec` for a bounded sequence: its length, then its values, read
through `EMPTY` and `push` and written through `length` and `get`. -/
def seqCodec (p : Prog) (t : Ty) (n : Nat) : List String :=
  let push := if byValue p t then "s.push(v)" else "s.push(&v)"
  [s!"impl Codec for {(Ty.seq t n).rust} \{",
   "    fn dec(t: &mut Toks<'_>) -> Option<Self> {",
   "        let n: usize = t.int()?;",
   "        let mut s = Self::EMPTY;",
   "        for _ in 0..n {",
   s!"            let v: {t.rust} = Codec::dec(t)?;",
   s!"            s = {push};",
   "        }",
   "        (usize::try_from(s.length()).ok()? == n).then_some(s)",
   "    }",
   "",
   "    fn enc(&self, o: &mut Vec<String>) {",
   "        let n = usize::try_from(self.length()).unwrap_or(usize::MAX);",
   "        n.enc(o);",
   "        for i in 0..n {",
   "            match self.get(i) {",
   "                Some(v) => v.enc(o),",
   "                None => o.push(String::from(\"?\")),",
   "            }",
   "        }",
   "    }",
   "}"]

/-- The call of function `f` in `Driver::call`, its result written to `r`. -/
def callArm (p : Prog) (f : Fn) : String :=
  let ev := if takesEvent p f.name then
      [if byValue p (.enum p.event) then "event" else "&event"] else []
  let ob := if f.kind == .action && takesOutbox p f.name then ["&mut outbox"] else []
  let args := ev ++ ob ++ f.params.map (argText p ·.2)
  s!"            \"{f.name}\" => s.{lower f.name}({", ".intercalate args}).enc(&mut r),"

/-- `Codec` for an enum of chart states `ss` printed as `ty`: the state's
position in `ss`. -/
def stateCodec (ty : String) (ss : List String) : List String :=
  [s!"impl Codec for {ty} \{",
   "    fn dec(t: &mut Toks<'_>) -> Option<Self> {",
   "        match t.int::<usize>()? {"] ++
  ss.zipIdx.map (fun (s, i) => s!"            {i} => Some(Self::{stateVariant s}),") ++
  ["            _ => None,",
   "        }",
   "    }",
   "",
   "    fn enc(&self, o: &mut Vec<String>) {",
   "        match self {"] ++
  ss.zipIdx.map (fun (s, i) => s!"            Self::{stateVariant s} => {i}usize.enc(o),") ++
  ["        }", "    }", "}"]

/-- `Codec` for the configuration of chart `c`: its leaf, then what each
state with history remembers; read into its private fields, written
through its getters. -/
def configCodec (c : UltrastateGraph.Chart.Chart) : List String :=
  let hs := historyStates c
  [s!"impl Codec for {upper c.name} \{",
   "    fn dec(t: &mut Toks<'_>) -> Option<Self> {",
   "        let leaf = Codec::dec(t)?;"] ++
  hs.map (fun h => s!"        let {memoryField h} = Codec::dec(t)?;") ++
  [s!"        Some(Self \{ leaf{String.join (hs.map (", " ++ memoryField ·))} })",
   "    }",
   "",
   "    fn enc(&self, o: &mut Vec<String>) {",
   "        self.leaf().enc(o);"] ++
  hs.map (fun h => s!"        self.{memoryField h}().enc(o);") ++
  ["    }", "}"]

/-- The codecs of machine `m`'s chart: its leaves, what each state with
history remembers, and its configuration. -/
def chartCodecs (m : UltrastateGraph.Chart.Machine) : List (List String) :=
  let c := m.chart
  stateCodec "Leaf" (leaves c) :: (historyStates c).map (fun h => stateCodec (memoryType h) (c.candidates h)) ++
    [configCodec c]

/-- `Driver::start` and `Driver::dispatch` of machine `m`, printed from the
erased program `p`. -/
def chartDriver (p : Prog) (m : UltrastateGraph.Chart.Machine) : List String :=
  let name := upper m.chart.name
  let event := if byValue p (.enum p.event) then "event" else "&event"
  ["",
   "    fn start(s: &mut Self::State) -> Option<(Vec<String>, Vec<String>)> {",
   "        let mut outbox = Outbox::EMPTY;",
   s!"        let c = {name}::start(s, &mut outbox);",
   "        Some((tokens(&c), tokens(&outbox)))",
   "    }",
   "",
   "    fn dispatch(s: &mut Self::State, t: &mut Toks<'_>) -> Option<(String, Vec<String>, Vec<String>)> {",
   s!"        let mut c: {name} = Codec::dec(t)?;",
   s!"        let event: {upper p.event} = Codec::dec(t)?;",
   "        let mut outbox = Outbox::EMPTY;",
   s!"        let tran = c.dispatch(s, {event}, &mut outbox);",
   "        let label = tran.map_or_else(|| String::from(\"-\"), |r| GRAPH.label(r).to_string());",
   "        Some((label, tokens(&c), tokens(&outbox)))",
   "    }"]

/-- The driver of the module `name` printed from the erased program `p`,
with `start` and `dispatch` if it is machine `m`'s. -/
def driverText (name : String) (p : Prog) (m? : Option UltrastateGraph.Chart.Machine := none) : String :=
  let lens := (dedup (p.seqs.map (·.2))).map lenDomain
  let codecs := (p.domains ++ lens).map domainCodec ++ p.records.map (recordCodec p) ++
    p.enums.map enumCodec ++ p.seqs.map (fun (t, n) => seqCodec p t n) ++
    ((m?.map chartCodecs).getD [])
  let ctorArms := (p.domains ++ lens).map (fun d => s!"            \"{d.name}\" => made({upper d.name}::new(t.int()?)),") ++
    p.records.map fun d =>
      let fields := d.fields.filter (!d.isGhost ·.1)
      s!"            \"{d.name}\" => made({upper d.name}::new({", ".intercalate (fields.map (argText p ·.2))})),"
  let driver :=
    [s!"/// The constructors and the functions of `{name}`, by their `Core` names{if m?.isSome then ", and its chart" else ""}.",
     "pub struct Checks;",
     "",
     "impl Driver for Checks {",
     s!"    type State = {upper p.state};",
     "",
     "    fn construct(name: &str, t: &mut Toks<'_>) -> Option<Vec<String>> {",
     "        Some(match name {"] ++ ctorArms ++
    ["            _ => return None,",
     "        })",
     "    }",
     "",
     "    fn call(name: &str, s: &mut Self::State, t: &mut Toks<'_>) -> Option<(Vec<String>, Vec<String>)> {",
     s!"        let event: {upper p.event} = Codec::dec(t)?;",
     "        let mut outbox = Outbox::EMPTY;",
     "        let mut r = Vec::new();",
     "        match name {"] ++ p.fns.map (callArm p) ++
    ["            _ => return None,",
     "        }",
     "        let mut o = Vec::new();",
     "        outbox.enc(&mut o);",
     "        Some((o, r))",
     "    }"] ++ ((m?.map (chartDriver p)).getD []) ++
    ["}"]
  let header :=
    ["// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.",
     "//",
     "// Licensed under the Apache License, Version 2.0 (the \"License\").",
     "// SPDX-License-Identifier: Apache-2.0",
     "",
     s!"//! The driver of the generated module `{name}`, printed by `lake exe cases --driver {name}`:",
     "//! each of its types read and written as the cases' tokens, each constructor and function",
     "//! called by its `Core` name, a machine's `start` and `dispatch` on any configuration.",
     "//! A child module of the generated module, which declares it.",
     "#![allow(unused_variables, unused_mut, reason = \"a module whose functions take no event or outbox\")]",
     "",
     s!"use crate::harness::\{made, {if m?.isSome then "tokens, " else ""}Codec, Driver, Toks};",
     "use super::*;"]
  "\n".intercalate header ++ "\n\n" ++ "\n\n".intercalate ((codecs ++ [driver]).map ("\n".intercalate ·)) ++ "\n"

end UltrastateGraphTest.Printers
