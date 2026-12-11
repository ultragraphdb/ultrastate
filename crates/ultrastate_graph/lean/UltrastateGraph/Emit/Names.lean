-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Check

/-!
Rust names for `Core` names and types: functions, fields and locals in
`snake_case`, declarations in `UpperCamelCase`, keywords as raw
identifiers; each type's Rust spelling, and the name of each bounded
sequence's struct and length domain.
-/

namespace UltrastateGraph.Emit

open UltrastateGraph.Core

/-- What the printer gives: a text, or why it refuses the program. -/
abbrev M := Except String

/-- Rust's strict and reserved keywords, which a name escapes as a raw
identifier. -/
def keywords : List String :=
  ["abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
   "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let", "loop",
   "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return", "static",
   "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use", "virtual",
   "where", "while", "yield"]

/-- Names no generated identifier may take: those a raw identifier cannot
escape, and the parameters every generated function may take. -/
def reserved : List String := ["self", "Self", "super", "crate", "_", "event", "outbox"]

/-- `name` in `snake_case`: an underscore before each upper-case letter
that follows a lower-case letter or a digit, every letter lower-cased. -/
def snake (name : String) : String :=
  let cs := name.toList
  let rec go : Option Char → List Char → List Char
    | _, [] => []
    | prev, c :: rest =>
      let sep := c.isUpper && prev.any (fun p => p.isLower || p.isDigit)
      (if sep then ['_', c.toLower] else [c.toLower]) ++ go (some c) rest
  String.ofList (go none cs)

/-- `name` in `UpperCamelCase`: split at underscores, each part with its
first letter upper-cased. -/
def camel (name : String) : String :=
  String.join ((name.splitOn "_").map String.capitalize)

/-- A name as a Rust identifier: a keyword escaped as a raw identifier. -/
def ident (name : String) : String :=
  if keywords.contains name then "r#" ++ name else name

/-- A function's, a field's or a local's Rust identifier. -/
def lower (name : String) : String :=
  ident (snake name)

/-- A declaration's Rust identifier. -/
def upper (name : String) : String :=
  ident (camel name)

/-- A type as part of a generated name: `Seq2Small` for `Seq Small 2`. -/
def _root_.UltrastateGraph.Core.Ty.mangle : Ty → String
  | .bool => "Bool"
  | .int r => r.show.capitalize
  | .dom d | .record d | .enum d => camel d
  | .arr t n => s!"Arr{n}{t.mangle}"
  | .seq t n => s!"Seq{n}{t.mangle}"
  | .opt t => s!"Opt{t.mangle}"

/-- The Rust type a `Core` type is printed as. -/
def _root_.UltrastateGraph.Core.Ty.rust : Ty → String
  | .bool => "bool"
  | .int r => r.show
  | .dom d | .record d | .enum d => upper d
  | .arr t n => s!"[{t.rust}; {n}]"
  | .seq t n => s!"Seq{n}{t.mangle}"
  | .opt t => s!"Option<{t.rust}>"

/-- The length domain of a bounded sequence of capacity `n`: `0 ..= n`. -/
def lenDomain (n : Nat) : Domain :=
  { name := s!"Len{n}", lo := 0, hi := n }

/-- The representation of a sequence's length, as `Core.eval` holds it. -/
def lenRep (n : Nat) : Rep :=
  (Rep.narrowest 0 n).getD .u64

/-- `text`, an integer of `r`, as a `usize`: by `From` where it is lossless
on every target, by `TryFrom` otherwise, a value out of range becoming
`usize::MAX`. -/
def toUsize (r : Rep) (text : String) : String :=
  match r with
  | .u8 | .u16 => s!"usize::from({text})"
  | _ => s!"usize::try_from({text}).unwrap_or(usize::MAX)"

/-- The `NonZero` type of an unsigned representation. -/
def nonZero (r : Rep) : String :=
  s!"core::num::NonZero{r.show.capitalize}"

end UltrastateGraph.Emit
