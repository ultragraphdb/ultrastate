-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.Counter
import UltrastateGraphTest.Utils.History

/-! Tests of `Core.check`: what it accepts, and each refusal, by its words. -/

namespace UltrastateGraphTest.Core.CheckTest

open UltrastateGraph.Core
open UltrastateGraphTest.Utils.Counter

/-- Why `Core.check` refuses a program, or none. -/
def refusal (p : Prog) : Option String :=
  match check p with
  | .error m => some m
  | .ok () => none

#guard prog.checks
example : prog.checks = true := by decide

/-- A state with a field of an enumeration's type. -/
def enumField : Prog := {
  domains := [{ name := "Small", lo := 0, hi := 9 }]
  records := [{ name := "R", fields := [("x", .dom "Small")] }, { name := "S", fields := [("last", .enum "Out")] }]
  enums := [{ name := "Ev", variants := [{ name := "Tick" }] }, { name := "Out", variants := [{ name := "Done" }] }]
  state := "S", event := "Ev", output := "Out", outbox := 1
  fns := [{ name := "oops", kind := .action,
            body := [.assign (.field .state "last") (.record "R" [n8 1])] }] }

-- A record assigned to a field of an enumeration's type: refused, naming
-- the function and the field.
#guard refusal enumField ==
  some "function `oops`: the value assigned to `state.last` is R, where Out must stand"

-- A function that only reads neither assigns to the state nor emits.
#guard refusal (withFn { name := "r", body := [.assign (.field .state "n") (n8 1)] }) ==
  some "function `r`: assigns to the state in a function that only reads"
#guard refusal (withFn { name := "r", body := [.emit (.variant "Out" "Quorum" [])] }) ==
  some "function `r`: emits in a function that only reads"
#guard refusal (withFn { name := "x", result := some (.int .u8, .call "tick" []) }) ==
  some "function `x`: calls action `tick` in an expression"

-- A call reaches only a function before the caller: nothing recurses.
#guard refusal { prog with fns := [{ name := "a", kind := .action, body := [.call "b" []] },
                                   { name := "b", kind := .action }] } ==
  some "function `a`: calls `b`, which is no function before it"
#guard refusal { prog with fns := [{ name := "a", kind := .action, body := [.call "a" []] }] } ==
  some "function `a`: calls `a`, which is no function before it"

-- Every match has an arm for each value (G3.7).
#guard refusal (withFn { name := "m", kind := .action, body := [.match_ .event [.mk "Tick" [] []]] }) ==
  some "function `m`: a match on Ev without an arm for every value"
#guard refusal (withFn { name := "m", kind := .action, body := [.match_ .event [.mk "Tick" [] [], .mk "_" [] []]] })
  == none

-- An integer operator takes operands of one representation; `/` and `%`
-- take unsigned ones.
#guard refusal (withFn { name := "x", result := some (.int .u8, .bin .add (n8 1) (.num 1 .u16)) }) ==
  some "function `x`: `+` of u8 and u16, two representations"
#guard refusal (withFn { name := "x", result := some (.int .i8, .bin .div (.num 1 .i8) (.num 1 .i8)) }) ==
  some "function `x`: `/` of signed integers"
#guard refusal (withFn { name := "x", result := some (.int .u8, .num 256 .u8) }) ==
  some "function `x`: 256 does not fit u8"

-- A local is assigned only if it is mutable.
#guard refusal (withFn { name := "x", kind := .action,
                         body := [.let_ "c" (.int .u8) false (n8 0), .assign (.var "c") (n8 1)] }) ==
  some "function `x`: assigns to `c`, which is not mutable"

-- Records and enumerations name one another without a cycle.
#guard refusal { prog with records := prog.records ++
    [{ name := "A", fields := [("b", .record "B")] }, { name := "B", fields := [("a", .opt (.record "A"))] }] } ==
  some "records and enumerations that name one another in a cycle"

-- A relation names integer fields only.
#guard refusal { prog with records := [{ name := "S", fields := [("votes", .arr .bool 3)],
                                         rel := .cmp .le (.var "votes") (.lit 1) }] } ==
  some "record `S`: its relation names a variable that is no integer field"

-- A type's name names one declaration: no domain shares it with a record.
#guard refusal { prog with domains := prog.domains ++ [{ name := "S", lo := 0, hi := 1 }] } ==
  some "domain `S` shares its name with a record or enumeration"

-- A domain refused is a program refused.
#guard refusal { prog with domains := prog.domains ++ [{ name := "Bad", lo := 2, hi := 1 }] } ==
  some "domain `Bad`: its upper bound 1 is below its lower bound 2"

-- Records compare only if every field is an integer.
#guard refusal (withFn { name := "c", result := some (.bool, .bin .lt .state .state) }) ==
  some "function `c`: a comparison of S, whose fields are not all integers"

section Ghost

open UltrastateGraphTest.Utils
open UltrastateGraphTest.Utils.History (stateRec)

/-- `History.prog` with an action of `body` at the end. -/
def ghostAct (body : List Stmt) : Prog :=
  History.withFn { name := "g", kind := .action, body }

/-- `History`'s state record with `n` a ghost field its relation names. -/
def ghostInRel : RecDecl :=
  { stateRec with durable := [], ghost := ["n", "sent"], rel := .cmp .le (.var "n") (.lit 9) }

-- A ghost field read and assigned in a ghost update, through a local of
-- its own: accepted.
#guard History.prog.checks
example : History.prog.checks = true := by decide

-- A ghost field read outside a ghost update: refused, naming the function
-- and the field.
#guard refusal (ghostAct [.let_ "x" (.seq small 2) false (History.st "sent")]) ==
  some "function `g`: reads ghost field `sent` outside a ghost update"
#guard refusal (History.withFn { name := "peek", result := some (.seq small 2, History.st "sent") }) ==
  some "function `peek`: reads ghost field `sent` outside a ghost update"

-- A ghost field assigned outside a ghost update, or a record with one
-- built there.
#guard refusal (ghostAct [.assign (.field .state "sent") (.empty small 2)]) ==
  some "function `g`: assigns ghost field `sent` outside a ghost update"
#guard refusal (ghostAct [.assign .state (.record "S" [n8 0, .empty small 2])]) ==
  some "function `g`: builds `S`, whose field `sent` is ghost, outside a ghost update"

-- A ghost update assigns only ghost fields and its own locals, emits
-- nothing and calls no action.
#guard refusal (ghostAct [.ghost [.assign (.field .state "n") (n8 1)]]) ==
  some "function `g`: a ghost update assigns `state.n`, which is no ghost field and no local of its own"
#guard refusal (ghostAct [.let_ "c" small true (n8 0), .ghost [.assign (.var "c") (n8 1)]]) ==
  some "function `g`: a ghost update assigns `c`, which is no ghost field and no local of its own"
#guard refusal (ghostAct [.ghost [.emit (.variant "Out" "Sum" [n8 1])]]) ==
  some "function `g`: a ghost update emits"
#guard refusal (ghostAct [.ghost [.call "add" [n8 1]]]) ==
  some "function `g`: a ghost update calls action `add`"

-- Durable and ghost fields are fields of their record, none both; a
-- relation names no ghost field; a name ghost in one record is ghost in
-- every other.
#guard refusal { History.prog with records := [{ stateRec with ghost := ["x"] }] } ==
  some "record `S`: declares `x` ghost, which is no field of it"
#guard refusal { History.prog with records := [{ stateRec with durable := ["x"] }] } ==
  some "record `S`: declares `x` durable, which is no field of it"
#guard refusal { History.prog with records := [{ stateRec with durable := ["n", "sent"] }] } ==
  some "record `S`: field `sent` is both durable and ghost"
#guard refusal { History.prog with records := [ghostInRel] } ==
  some "record `S`: its relation names ghost field `n`"
#guard refusal { History.prog with records := [stateRec, { name := "R", fields := [("sent", small)] }] } ==
  some "record `R`: field `sent` is ghost in another record, and not in this one"

-- Records compare on their fields that are no ghost fields.
#guard refusal (History.withFn { name := "c", result := some (.bool, .bin .eq .state .state) }) == none

/-- A read of `sent` outside a ghost update. -/
def readsSent : String := "function `g`: reads ghost field `sent` outside a ghost update"

/-- An assignment of `state.n` inside a ghost update. -/
def assignsN : String :=
  "function `g`: a ghost update assigns `state.n`, which is no ghost field and no local of its own"

/-- The last element of `sent`. -/
def lastSent : Expr := .last (History.st "sent")

-- A ghost field read in a condition, a loop, a case, an arm, an argument
-- or an output: refused.
#guard refusal (ghostAct [.ite (.bin .gt (.len (History.st "sent")) (n8 0)) [] []]) == some readsSent
#guard refusal (ghostAct [.for_ "i" "Small" [.assign (.field .state "n") (.index (History.st "sent") (.var "i"))]]) ==
  some readsSent
#guard refusal (ghostAct [.match_ .event [.mk "Add" ["v"] [.assign (.field .state "n") lastSent]]]) ==
  some readsSent
#guard refusal (ghostAct [.assign (.field .state "n") (.match_ .event [.mk "_" [] lastSent])]) == some readsSent
#guard refusal (ghostAct [.call "add" [lastSent]]) == some readsSent
#guard refusal (ghostAct [.emit (.variant "Out" "Sum" [lastSent])]) == some readsSent

-- A ghost update nested in a branch, in another ghost update, or holding a
-- `match` or a loop, keeps to its rules.
#guard refusal (ghostAct [.ite (.bool true) [.ghost [.assign (.field .state "n") (n8 1)]] []]) == some assignsN
#guard refusal (ghostAct [.ghost [.ghost [.assign (.field .state "n") (n8 1)]]]) == some assignsN
#guard refusal (ghostAct [.ghost [.match_ .event [.mk "Add" ["v"] [.assign (.field .state "n") (.var "v")]]]]) ==
  some assignsN
#guard refusal (ghostAct [.ghost [.for_ "i" "Small" [.emit (.variant "Out" "Sum" [n8 1])]]]) ==
  some "function `g`: a ghost update emits"

-- A local of a ghost update's block is gone after it.
#guard refusal (ghostAct [.ghost [.ite (.bool true) [.let_ "x" small true (n8 1)] [], .assign (.var "x") (n8 2)]]) ==
  some "function `g`: no local `x`"

-- A function's result that reads a ghost field.
#guard refusal (History.withFn { name := "res", kind := .action, result := some (small, lastSent) }) ==
  some "function `res`: reads ghost field `sent` outside a ghost update"

end Ghost

section Declared

-- A type written in a `let`, a `None` or an empty sequence names only
-- declared types.
#guard refusal (withFn { name := "x", kind := .action, body := [.let_ "o" (.opt (.record "Nope")) false (.none_ (.record "S"))] }) ==
  some "function `x`: local `o`: no record `Nope`"
#guard refusal (withFn { name := "x", result := some (.opt small, .none_ (.dom "Nope")) }) ==
  some "function `x`: `None`: no domain `Nope`"
#guard refusal (withFn { name := "x", result := some (.seq small 2, .empty (.enum "Nope") 2) }) ==
  some "function `x`: an empty sequence: no enumeration `Nope`"

-- `&`, `|` and `^` of signed integers are typed; `/` and `%` are not.
#guard refusal (withFn { name := "x", result := some (.int .i8, .bin .band (.num 1 .i8) (.num 1 .i8)) }) == none
#guard refusal (withFn { name := "x", result := some (.int .i8, .bin .div (.num 1 .i8) (.num 1 .i8)) }) ==
  some "function `x`: `/` of signed integers"

-- An arithmetic operator on records is refused as such, not as a comparison.
#guard refusal (withFn { name := "x", result := some (.record "S", .bin .add .state .state) }) ==
  some "function `x`: `+` of records"

end Declared

end UltrastateGraphTest.Core.CheckTest
