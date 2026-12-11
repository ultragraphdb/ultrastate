-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Notation
import UltrastateGraphTest.Utils.Counter
import UltrastateGraphTest.Utils.History
import UltrastateGraphTest.Core.FamilyTest
import Lean.Elab.Command

/-! Tests of `core! { … }`: each construct expands to the AST written by
hand, and each refusal names what is wrong. -/

namespace UltrastateGraphTest.Core.NotationTest

open UltrastateGraph.Core
open UltrastateGraphTest.Utils.Counter (state tick vote add after)

/-! ### The fixture -/

/-- `Counter.prog`, written in the notation. -/
def counter : Prog := core! {
  domain Small := 0 ..= 9
  domain Node := 0 ..= 2
  record S { n : Small, votes : [bool; 3], log : Seq Small 2, lo : Small, hi : Small } where lo <= hi
  enum Ev { Tick, Vote { who : Node }, Add { v : Small } }
  enum Out { Quorum, Done { n : Small } }
  state S
  event Ev
  output Out
  outbox 1
  -- How many nodes voted: a count kept in a local the loop assigns.
  reads count() -> u8 {
    let mut c : u8 := 0u8
    for i in Node {
      if state.votes[i] { c := c + 1u8 }
    }
    c
  }
  action tick() { state.n := state.n + 1u8 }
  action vote(who : Node) {
    state.votes[who] := true
    if count() >= 2u8 { emit Out::Quorum }
  }
  action add(v : Small) { state.log := state.log.push(v) }
  -- The relation may break between two assignments, and holds at the end.
  action raise() { state.lo := 5u8; state.hi := 7u8 }
  action raiseLo() { state.lo := 5u8 }
  -- The log's first entry is 1, read only if there is one.
  reads firstIsOne() -> bool { state.log.len() > 0u8 && state.log[0u8] == 1u8 }
  action handle() {
    match event {
      Tick => tick()
      Vote(who) => vote(who)
      Add(v) => add(v)
    }
  }
}

-- The same term as the AST written by hand, and the same printed form.
example : counter = UltrastateGraphTest.Utils.Counter.prog := rfl
#guard toString (repr counter) == toString (repr UltrastateGraphTest.Utils.Counter.prog)

-- `Core.check` accepts it, and it runs as the fixture does.
example : counter.checks = true := by decide
#guard after counter "handle" (state 0) tick == some (state 1)
#guard after counter "handle" (state 0 [true, false, false]) (vote 2) ==
  some (state 0 [true, false, true])
#guard (eval counter "handle" (state 0 [true, false, false]) (vote 2)).toOption.map (·.out.length)
  == some 1
#guard after counter "handle" (state 0 (log := [4])) (add 5) == some (state 0 (log := [4, 5]))
#guard (eval counter "firstIsOne" (state 0 (log := [1])) tick).toOption.map (·.result)
  == some (some (Val.bool true))

/-! ### Size parameters -/

/-- `FamilyTest.cluster`'s program of size `n`, written in the notation:
its bounds and lengths are Lean terms of `n`. -/
def cluster (n : Int) : Prog := core! {
  domain Node := 0 ..= n - 1
  record S { votes : [bool; n.toNat] }
  enum Ev { Vote { who : Node } }
  enum Out { Quorum }
  state S
  event Ev
  output Out
  outbox 1
  action vote() { match event { Vote(who) => { state.votes[who] := true } } }
}

example (n : Int) : cluster n = FamilyTest.cluster.prog n := rfl
example : (FamilyTest.cluster.size.values.all fun n => (cluster n).checks) = true := by decide

/-! ### Declarations and types -/

/-- A program of every declaration and type. -/
def decls : Prog := core! {
  domain Small := 0 ..= 9
  domain Odd := 1 ..= 7 where x % 2 == 1
  domain Few := -4 ..= 4 where !(x == 0) && (x < -1 || x >= (2 : Int)) && x % (1 + 2) != 0
  domain Any := 0 ..= 3 where true
  record P { a : Small, b : Small } where a <= b
  record S {
    flag : bool, w : u16, i : i64, odd : Odd, p : P, e : Ev,
    arr : [bool; 2 + 1], log : Seq (Option Small) 4, opt : Option (Seq Small 2),
  }
  enum Ev { Tick, Put { v : Small, w : Small, } }
  state S
  event Ev
  output Ev
  outbox 2 * 2
}

#guard toString (repr decls.domains) == toString (repr ([
  { name := "Small", lo := 0, hi := 9 },
  { name := "Odd", lo := 1, hi := 7, pred := .cmp .eq (.rem (.var "x") 2) (.lit 1) },
  { name := "Few", lo := -4, hi := 4,
    pred := .and (.and (.not (.cmp .eq (.var "x") (.lit 0)))
                       (.or (.cmp .lt (.var "x") (.lit (-1))) (.cmp .ge (.var "x") (.lit 2))))
                 (.cmp .ne (.rem (.var "x") 3) (.lit 0)) },
  { name := "Any", lo := 0, hi := 3 }] : List Domain))
#guard toString (repr decls.records) == toString (repr ([
  { name := "P", fields := [("a", .dom "Small"), ("b", .dom "Small")],
    rel := .cmp .le (.var "a") (.var "b") },
  { name := "S", fields := [("flag", .bool), ("w", .int .u16), ("i", .int .i64), ("odd", .dom "Odd"),
                            ("p", .record "P"), ("e", .enum "Ev"), ("arr", .arr .bool 3),
                            ("log", .seq (.opt (.dom "Small")) 4), ("opt", .opt (.seq (.dom "Small") 2))] }]
  : List RecDecl))
#guard toString (repr decls.enums) == toString (repr ([
  { name := "Ev", variants := [{ name := "Tick" },
                              { name := "Put", fields := [("v", .dom "Small"), ("w", .dom "Small")] }] }]
  : List EnumDecl))
#guard decls.state == "S" && decls.event == "Ev" && decls.output == "Ev" && decls.outbox == 4
#guard decls.fns.isEmpty
example : decls.checks = true := by decide

/-! ### Expressions -/

/-- A program with a function for each kind of expression. -/
def exprs : Prog := core! {
  domain Small := 0 ..= 9
  domain Wide := 0 ..= 300
  record P { a : Small, b : Small }
  record S { n : Small, flags : [bool; 3], log : Seq Small 4, opt : Option Small, p : P, w : Wide }
  enum Ev { Tick, Put { v : Small, w : Small } }
  state S
  event Ev
  output Ev
  outbox 1
  reads num() -> u8 { 5u8 }
  reads negative() -> i8 { -5i8 }
  reads lean() -> u16 { (2 * 150 : u16) }
  reads bools() -> bool { state.flags[0u8] && !state.flags[1u8] }
  reads arith() -> u8 { 1u8 + 2u8 * 3u8 - 8u8 / 2u8 % 3u8 }
  reads bits() -> u8 { 1u8 | 2u8 ^ 3u8 & 4u8 << 1u8 >> 2u8 }
  reads logic() -> bool {
    state.n < 2u8 && state.p.a <= 3u8 || state.p.b == 3u8 && state.n != 2u8 ||
      state.w >= 4u16 && state.p.a > 4u8
  }
  reads paren() -> u8 { (1u8 + 2u8) * 3u8 }
  reads path() -> Small { state.p.a }
  reads field() -> Small { (state.p).b }
  reads index() -> bool { state.flags[1u8] }
  reads minMax() -> u8 { state.n.min(3u8).max(state.p.a) }
  reads seq() -> Seq Small 4 {
    state.log.push(1u8).take(3u8).drop(1u8).append(Seq::<Small, 4>::new()).set(0u8, 2u8)
  }
  reads last() -> Small { state.log.last() }
  reads len() -> u8 { state.log.len() }
  reads isEmpty() -> bool { state.log.len() == 0u8 }
  reads record() -> Small { P { b: 3u8, a: 1u8 }.a }
  reads put() -> Ev { Ev::Put(1u8, 2u8) }
  reads putNamed() -> Ev { Ev::Put { w: 2u8, v: 1u8 } }
  reads tick() -> Ev { Ev::Tick }
  reads none() -> Option Small { None::<Small> }
  reads some() -> Option u8 { Some(3u8) }
  reads narrow() -> Option Small { Small::new(state.w) }
  reads widen() -> u16 { u16::from(state.n) }
  reads fill() -> [bool; 3] { [false; 3] }
  reads ite() -> u8 { if state.n == 0u8 then 1u8 else 2u8 }
  reads arg(x : Small, y : u8) -> u8 { x + y }
  reads call() -> u8 { arg(2u8, 3u8) }
  reads matchEv() -> u8 { match event { Tick => 0u8, Put(v) => v + 0u8, } }
  reads matchOpt() -> u8 { match state.opt { Some(x) => x + 1u8, None => 0u8 } }
  reads matchPath() -> u8 { match event { Ev::Put(v, w) => v + w, _ => 2u8 } }
}

/-- The result `f` of `exprs` returns, printed. -/
def resultOf (f : String) : String :=
  toString (repr ((exprs.fn? f).bind (·.result)))

/-- A result of type `t`, printed as `resultOf` prints it. -/
def expect (t : Ty) (e : Expr) : String :=
  toString (repr (some (t, e)))

/-- An integer constant of a representation. -/
def num (x : Int) (r : Rep := .u8) : Expr := .num x r

/-- `state.f`. -/
def st (f : String) : Expr := .field .state f

#guard resultOf "num" == expect (.int .u8) (num 5)
#guard resultOf "negative" == expect (.int .i8) (num (-5) .i8)
#guard resultOf "lean" == expect (.int .u16) (num 300 .u16)
#guard resultOf "bools" == expect .bool
  (.bin .and (.index (st "flags") (num 0)) (.not (.index (st "flags") (num 1))))
-- `*`, `/` and `%` bind tighter than `+` and `-`; each is left-associative.
#guard resultOf "arith" == expect (.int .u8)
  (.bin .sub (.bin .add (num 1) (.bin .mul (num 2) (num 3))) (.bin .rem (.bin .div (num 8) (num 2)) (num 3)))
-- Rust's order: `<<` `>>`, then `&`, then `^`, then `|`.
#guard resultOf "bits" == expect (.int .u8)
  (.bin .bor (num 1) (.bin .bxor (num 2) (.bin .band (num 3) (.bin .shr (.bin .shl (num 4) (num 1)) (num 2)))))
-- Comparisons bind tighter than `&&`, `&&` tighter than `||`.
#guard resultOf "logic" == expect .bool
  (.bin .or (.bin .or (.bin .and (.bin .lt (st "n") (num 2)) (.bin .le (.field (st "p") "a") (num 3)))
                      (.bin .and (.bin .eq (.field (st "p") "b") (num 3)) (.bin .ne (st "n") (num 2))))
            (.bin .and (.bin .ge (st "w") (num 4 .u16)) (.bin .gt (.field (st "p") "a") (num 4))))
#guard resultOf "paren" == expect (.int .u8) (.bin .mul (.bin .add (num 1) (num 2)) (num 3))
#guard resultOf "path" == expect (.dom "Small") (.field (st "p") "a")
#guard resultOf "field" == expect (.dom "Small") (.field (st "p") "b")
#guard resultOf "index" == expect .bool (.index (st "flags") (num 1))
#guard resultOf "minMax" == expect (.int .u8) (.bin .max (.bin .min (st "n") (num 3)) (.field (st "p") "a"))
#guard resultOf "seq" == expect (.seq (.dom "Small") 4)
  (.set (.append (.drop (.take (.push (st "log") (num 1)) (num 3)) (num 1)) (.empty (.dom "Small") 4))
    (num 0) (num 2))
#guard resultOf "last" == expect (.dom "Small") (.last (st "log"))
#guard resultOf "len" == expect (.int .u8) (.len (st "log"))
#guard resultOf "isEmpty" == expect .bool (.bin .eq (.len (st "log")) (num 0))
-- Fields constructed by name are put in the order the record declares.
#guard resultOf "record" == expect (.dom "Small") (.field (.record "P" [num 1, num 3]) "a")
#guard resultOf "put" == expect (.enum "Ev") (.variant "Ev" "Put" [num 1, num 2])
-- Fields constructed by name are put in the order the variant declares.
#guard resultOf "putNamed" == expect (.enum "Ev") (.variant "Ev" "Put" [num 1, num 2])
#guard resultOf "tick" == expect (.enum "Ev") (.variant "Ev" "Tick" [])
#guard resultOf "none" == expect (.opt (.dom "Small")) (.none_ (.dom "Small"))
#guard resultOf "some" == expect (.opt (.int .u8)) (.some_ (num 3))
#guard resultOf "narrow" == expect (.opt (.dom "Small")) (.narrow (st "w") "Small")
#guard resultOf "widen" == expect (.int .u16) (.widen (st "n") .u16)
#guard resultOf "fill" == expect (.arr .bool 3) (.fill (.bool false) 3)
#guard resultOf "ite" == expect (.int .u8) (.ite (.bin .eq (st "n") (num 0)) (num 1) (num 2))
#guard resultOf "arg" == expect (.int .u8) (.bin .add (.var "x") (.var "y"))
#guard toString (repr ((exprs.fn? "arg").map (·.params))) ==
  toString (repr (some [("x", Ty.dom "Small"), ("y", Ty.int .u8)]))
#guard resultOf "call" == expect (.int .u8) (.call "arg" [num 2, num 3])
#guard resultOf "matchEv" == expect (.int .u8)
  (.match_ .event [.mk "Tick" [] (num 0), .mk "Put" ["v"] (.bin .add (.var "v") (num 0))])
#guard resultOf "matchOpt" == expect (.int .u8)
  (.match_ (st "opt") [.mk "Some" ["x"] (.bin .add (.var "x") (num 1)), .mk "None" [] (num 0)])
#guard resultOf "matchPath" == expect (.int .u8)
  (.match_ .event [.mk "Put" ["v", "w"] (.bin .add (.var "v") (.var "w")), .mk "_" [] (num 2)])
-- Each function is one that only reads, with an empty body.
#guard exprs.fns.all fun f => f.kind == .reads && f.body.isEmpty && f.ref.isNone
example : exprs.checks = true := by decide

/-! ### Statements -/

/-- A program with an action for each kind of statement. -/
def stmts : Prog := core! {
  domain Small := 0 ..= 9
  record P { a : Small, b : Small }
  record S { n : Small, flags : [bool; 3], log : Seq Small 4, p : P }
  enum Ev { Tick, Put { v : Small, w : Small } }
  enum Out { Done { n : Small } }
  state S
  event Ev
  output Out
  outbox 10
  action bump() { state.n := state.n + 1u8 }
  action locals(k : Small) {
    let a : u8 := 1u8
    let mut b : u8 := 2u8; b := a
    state.n := k; state.p.a := k; (state.p).b := k
    state.flags[0u8] := true; state.log[0u8] := k
  }
  action branches() {
    if state.n == 0u8 { bump() }
    if state.n == 1u8 { bump() } else { bump(); bump() }
    if state.n == 2u8 { bump() } else if state.n == 3u8 { bump(); bump() } else { }
  }
  action loop() { for i in Small { emit Out::Done(i) } }
  #[ref = "Raft §5.3"]
  action cases() {
    match event {
      Tick => { bump(); bump() },
      Put(v, w) => state.n := v
      _ => { }
    }
  }
  reads withBody() -> u8 { let x : u8 := 1u8; x }
}

/-- The body of `f` in `stmts`, printed. -/
def bodyOf (f : String) : String :=
  toString (repr ((stmts.fn? f).map (·.body)))

/-- A body, printed as `bodyOf` prints it. -/
def expectBody (b : List Stmt) : String :=
  toString (repr (some b))

#guard bodyOf "locals" == expectBody [
  .let_ "a" (.int .u8) false (num 1), .let_ "b" (.int .u8) true (num 2), .assign (.var "b") (.var "a"),
  .assign (.field .state "n") (.var "k"), .assign (.field (.field .state "p") "a") (.var "k"),
  .assign (.field (.field .state "p") "b") (.var "k"),
  .assign (.index (.field .state "flags") (num 0)) (.bool true),
  .assign (.index (.field .state "log") (num 0)) (.var "k")]
#guard bodyOf "branches" == expectBody [
  .ite (.bin .eq (st "n") (num 0)) [.call "bump" []] [],
  .ite (.bin .eq (st "n") (num 1)) [.call "bump" []] [.call "bump" [], .call "bump" []],
  .ite (.bin .eq (st "n") (num 2)) [.call "bump" []]
    [.ite (.bin .eq (st "n") (num 3)) [.call "bump" [], .call "bump" []] []]]
#guard bodyOf "loop" == expectBody [.for_ "i" "Small" [.emit (.variant "Out" "Done" [.var "i"])]]
#guard bodyOf "cases" == expectBody [
  .match_ .event [.mk "Tick" [] [.call "bump" [], .call "bump" []],
                  .mk "Put" ["v", "w"] [.assign (.field .state "n") (.var "v")], .mk "_" [] []]]
#guard (stmts.fn? "cases").bind (·.ref) == some "Raft §5.3"
#guard bodyOf "withBody" == expectBody [.let_ "x" (.int .u8) false (num 1)]
#guard toString (repr ((stmts.fn? "withBody").bind (·.result))) == expect (.int .u8) (.var "x")
#guard (stmts.fns.map (·.kind)) == [.action, .action, .action, .action, .action, .reads]
example : stmts.checks = true := by decide

/-! ### Refusals -/

/-- error: domain `D` has no upper bound; every domain is bounded below and above -/
#guard_msgs in
example : Prog := core! {
  domain D := 0 ..=
  domain E := 0 ..= 1
  record S { d : D }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
}

/-- error: domain `D` has no upper bound; every domain is bounded below and above -/
#guard_msgs in
example : Prog := core! {
  domain D := 0 ..
  record S { d : D }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
}

/-- error: domain `D` has no lower bound; every domain is bounded below and above -/
#guard_msgs in
example : Prog := core! {
  domain D := ..= 9
  record S { d : D }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
}

/-- error: domain `D` is an exclusive range; write its bounds as `lo ..= hi` -/
#guard_msgs in
example : Prog := core! {
  domain D := 0 .. 9
  record S { d : D }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
}

/-- error: domain `D` has no lower bound; every domain is bounded below and above -/
#guard_msgs in
example : Prog := core! {
  domain D := .. 9
  record S { d : D }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
}

/-- error: domain `D` has no range; write its bounds as `lo ..= hi` -/
#guard_msgs in
example : Prog := core! {
  domain D := 5
  record S { d : D }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
}

/-- error: no domain, record or enumeration `Missing` -/
#guard_msgs in
example : Prog := core! {
  record S { d : Missing }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
}

/-- error: `X` names both a domain and a record or enumeration -/
#guard_msgs in
example : Prog := core! {
  domain X := 0 ..= 1
  record X { d : X }
  enum Ev { Tick }
  state X
  event Ev
  output Ev
  outbox 1
}

/-- error: `X` names both a record and an enumeration -/
#guard_msgs in
example : Prog := core! {
  record X { d : bool }
  enum X { Tick }
  record S { x : X }
  state S
  event X
  output X
  outbox 1
}

/-- error: `u8` is a built-in type -/
#guard_msgs in
example : Prog := core! {
  domain u8 := 0 ..= 1
  record S { d : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
}

/-- error: field `b` of record `P` missing -/
#guard_msgs in
example : Prog := core! {
  record P { a : bool, b : bool }
  record S { p : P }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  reads f() -> P { P { a: true } }
}

/-- error: no field `c` in record `P` -/
#guard_msgs in
example : Prog := core! {
  record P { a : bool }
  record S { p : P }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  reads f() -> P { P { a: true, c: true } }
}

/-- error: field `a` of variant `Put` given twice -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Put { a : bool } }
  state S
  event Ev
  output Ev
  outbox 1
  reads f() -> Ev { Ev::Put { a: true, a: false } }
}

/-- error: no variant `Stop` in enumeration `Ev` -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  reads f() -> Ev { Ev::Stop }
}

/-- error: no enumeration `Nope` -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  action f() { match event { Nope::Tick => { } } }
}

/-- error: no domain `Ev` -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  action f() { for i in Ev { } }
}

/-- error: `u9` is no representation; write one of u8 … i64 -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  reads f() -> u8 { 1u9 }
}

/--
error: no method `size` of 0 arguments; the methods are len(), last(), push(v), take(k), drop(k), append(s), set(i, v), min(b), max(b)
-/
#guard_msgs in
example : Prog := core! {
  record S { log : Seq bool 2 }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  reads f() -> u8 { state.log.size() }
}

/-- error: an expression is no statement; a call of an action or a `match` is -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  action f() { state.p }
}

/-- error: a function with a result ends with the expression it returns -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  reads f() -> bool { let x : bool := true }
}

/-- error: an arm of a `match` expression is an expression -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  reads f() -> bool { match event { Tick => { } } }
}

/-- error: no place to assign to: a local, the state, a field or an element -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
  outbox 1
  action f() { Some(true) := true }
}

/-- error: a program declares its outbox -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  event Ev
  output Ev
}

/-- error: a program declares its state once -/
#guard_msgs in
example : Prog := core! {
  record S { p : bool }
  enum Ev { Tick }
  state S
  state S
  event Ev
  output Ev
  outbox 1
}

/-! ### Parsing -/

/-- Whether `s` parses as a whole as the syntax category `cat`. -/
def parses (cat : Lean.Name) (s : String) : Lean.Elab.Command.CommandElabM Bool := do
  return (Lean.Parser.runParserCategory (← Lean.getEnv) cat s).isOk

-- Comparisons do not chain; a record is not read in place of the block
-- after a condition.
run_cmd do
  unless ← parses `core_expr "a < b" do throwError "a comparison"
  if ← parses `core_expr "a < b < c" then throwError "a chained comparison"
  if ← parses `core_expr "a == b != c" then throwError "a chained equality"
  unless ← parses `core_stmt "if ok { x := 1u8 }" do throwError "a block after a condition"
  unless ← parses `core_stmt "match e { V => x := 1u8 }" do throwError "a block after a scrutinee"
  unless ← parses `core_expr "S { x: 1u8 }" do throwError "a record"

/-! ### Durable and ghost fields, and ghost updates -/

/-- `History.prog`, written in the notation. -/
def history : Prog := core! {
  domain Small := 0 ..= 9
  record S { durable n : Small, ghost sent : Seq Small 2 }
  enum Ev { Add { v : Small } }
  enum Out { Sum { n : Small } }
  state S
  event Ev
  output Out
  outbox 1
  action add(v : Small) {
    state.n := v
    ghost {
      let mut k : Small := v
      k := v
      state.sent := state.sent.push(k)
    }
    emit Out::Sum(state.n)
  }
  action handle() {
    match event { Add(v) => add(v) }
  }
}

example : history = UltrastateGraphTest.Utils.History.prog := rfl

-- A field named as a marker is a plain field.
#guard (core! {
  record R { ghost : bool, durable : bool }
  enum E { A }
  state R
  event E
  output E
  outbox 0
}).records.map (fun r => (r.fields.map (·.1), r.durable, r.ghost)) == [(["ghost", "durable"], [], [])]

end UltrastateGraphTest.Core.NotationTest
