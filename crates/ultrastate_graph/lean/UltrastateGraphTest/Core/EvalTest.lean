-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.Counter
import UltrastateGraphTest.Utils.History
import UltrastateGraphTest.Core.NotationTest

/-! Tests of `Core.eval`: each construct's meaning, and each fault. -/

namespace UltrastateGraphTest.Core.EvalTest

open UltrastateGraph.Core
open UltrastateGraphTest.Utils.Counter

-- An event dispatched by a match, to an action that calls another.
#guard after prog "handle" (state 0) tick == some (state 1)
-- The kernel reduces a call, so a proof may compute one.
example : (eval prog "tick" (state 9) tick).toOption.isNone = true := by decide

-- A value assigned outside its domain (G3.5).
#guard fault prog "handle" (state 9) tick == some (.domain "tick")

-- A count kept in a local a loop assigns; an output emitted on the second
-- vote, and none on the first.
#guard (eval prog "handle" (state 0) (vote 0)).toOption.map (·.out.length) == some 0
#guard (eval prog "handle" (state 0 [true, false, false]) (vote 2)).toOption.map (·.out.length) == some 1
#guard (eval prog "count" (state 0 [true, true, true]) tick).toOption.map (·.result)
  == some (some (Val.int 3 .u8))

-- A sequence pushed to its capacity, and once past it (G3.6).
#guard after prog "handle" (state 0 (log := [4])) (add 5) == some (state 0 (log := [4, 5]))
#guard fault prog "handle" (state 0 (log := [4, 5])) (add 6) == some (.capacity "add")

-- A relation may break between assignments, and must hold at the end.
#guard (after prog "raise" (state 0) tick).isSome
#guard fault prog "raiseLo" (state 0) tick == some (.domain "raiseLo")

-- `&&` reads its right side only if its left holds: no index fault.
#guard (eval prog "firstIsOne" (state 0) tick).toOption.map (·.result) == some (some (Val.bool false))
#guard (eval prog "firstIsOne" (state 0 (log := [1])) tick).toOption.map (·.result)
  == some (some (Val.bool true))

/-- A function that only reads, returning `e` as an integer of `r`. -/
def value (r : Rep) (e : Expr) : Fn := { name := "value", result := some (.int r, e) }

/-- The result of `value`, or its fault. -/
def run (r : Rep) (e : Expr) : Except Fault (Option Val) :=
  (eval (withFn (value r e)) "value" (state 0) tick).map (·.result)

/-- The integer `value` returns, if it returns one. -/
def int? (r : Rep) (e : Expr) : Option Val :=
  ((run r e).toOption).bind id

#guard int? .u8 (.bin .add (n8 200) (n8 55)) == some (.int 255 .u8)
-- An integer outside its representation (G3.1).
#guard run .u8 (.bin .add (n8 200) (n8 56)) matches .error (.overflow "value")
#guard run .u8 (.bin .sub (n8 0) (n8 1)) matches .error (.overflow "value")
-- A divisor of zero (G3.3); `/` and `%` truncate.
#guard run .u8 (.bin .div (n8 7) (n8 0)) matches .error (.divZero "value")
#guard run .u8 (.bin .rem (n8 7) (n8 0)) matches .error (.divZero "value")
#guard int? .u8 (.bin .div (n8 7) (n8 2)) == some (.int 3 .u8)
-- A shift as wide as its operand (G3.4); one that pushes a bit out
-- overflows (G3.1); a right shift of a negative number floors.
#guard run .u8 (.bin .shl (n8 1) (n8 8)) matches .error (.shift "value")
#guard run .u8 (.bin .shl (n8 128) (n8 1)) matches .error (.overflow "value")
#guard int? .i8 (.bin .shr (.num (-3) .i8) (n8 1)) == some (.int (-2) .i8)
-- An index outside its array (G3.2).
#guard run .u8 (.ite (.index (st "votes") (n8 3)) (n8 1) (n8 0)) matches .error (.index "value")
-- Integers of two representations are refused.
#guard run .u8 (.bin .add (n8 1) (.num 1 .u16)) matches .error (.type_ "value" _)
-- A narrowing gives an option, a widening the same integer.
#guard (eval (withFn { name := "n", result := some (.opt (.dom "Small"), .narrow (n8 12) "Small") })
  "n" (state 0) tick).toOption.map (·.result) == some (some (.opt none))
#guard (eval (withFn { name := "n", result := some (.opt (.dom "Small"), .narrow (n8 7) "Small") })
  "n" (state 0) tick).toOption.map (·.result) == some (some (.opt (some (.int 7 .u8))))
#guard int? .u16 (.widen (n8 7) .u16) == some (.int 7 .u16)

-- A match with no arm for its value (G3.7).
#guard fault (withFn { name := "m", kind := .action, body := [.match_ .event [.mk "Vote" [] []]] })
  "m" (state 0) tick == some (.noArm "m")

-- A call reaches only a function before the caller.
#guard fault { prog with fns := [{ name := "first", kind := .action, body := [.call "second" []] },
                                 { name := "second", kind := .action }] }
  "first" (state 0) tick matches some (.type_ "first" _)

-- The outbox holds what one step may emit, and no more (G3.6).
#guard fault (withFn { name := "twice", kind := .action,
                       body := [.emit (.variant "Out" "Quorum" []), .emit (.variant "Out" "Quorum" [])] })
  "twice" (state 0) tick == some (.capacity "twice")

/-- `prog` with a record of a term and an index, as Raft compares logs. -/
def withPos (f : Fn) : Prog :=
  { prog with records := prog.records ++ [{ name := "Pos", fields := [("term", small), ("index", small)] }],
              fns := prog.fns ++ [f] }

/-- A position. -/
def pos (term index : Int) : Expr := .record "Pos" [n8 term, n8 index]

/-- Whether `op` holds of two positions. -/
def compare (op : BinOp) (a b : Expr) : Option Val :=
  ((eval (withPos { name := "cmp", result := some (.bool, .bin op a b) }) "cmp" (state 0) tick).toOption).bind
    (·.result)

-- Records of integer fields compare field by field, the first first.
#guard compare .lt (pos 2 5) (pos 3 0) == some (.bool true)
#guard compare .lt (pos 3 1) (pos 3 2) == some (.bool true)
#guard compare .lt (pos 3 2) (pos 3 2) == some (.bool false)
#guard compare .le (pos 3 2) (pos 3 2) == some (.bool true)
#guard compare .ge (pos 3 0) (pos 2 9) == some (.bool true)
#guard compare .eq (pos 3 2) (pos 3 2) == some (.bool true)
#guard compare .ne (pos 3 2) (pos 2 3) == some (.bool true)

section Ghost

open UltrastateGraphTest.Utils

/-- The outcome of adding `v` to the history `sent`. -/
def added (v : Int) (sent : List Int) : Outcome :=
  ⟨History.state v (sent ++ [v]), [.variant "Sum" [.int v .u8]], none⟩

-- A ghost update runs like a block: the history records each value added.
#guard (eval History.prog "handle" (History.state 0) (History.add 3)).toOption == some (added 3 [])
#guard (eval History.prog "handle" (History.state 3 [3]) (History.add 5)).toOption == some (added 5 [3])

-- A fault in a ghost update is a ghost fault: the history past its
-- capacity.
#guard fault History.prog "handle" (History.state 5 [3, 5]) (History.add 1) == some (.ghost (.capacity "add"))

-- A record's ghost fields are not looked into: a state whose ghost field
-- holds no value of its type is a state.
#guard (eval (History.withFn { name := "total", result := some (History.small, History.st "n") }) "total"
    (.record "S" [.int 4 .u8, .bool true]) (History.add 0)).toOption.map (·.result) ==
  some (some (.int 4 .u8))

-- Records compare on their fields that are no ghost fields.
#guard (eval (History.withFn { name := "same", params := [("o", .record "S")],
                               result := some (.bool, .bin .eq .state (.var "o")) }) "same"
    (History.state 1 [3]) (History.add 0) [History.state 1 [4]]).toOption.map (·.result) ==
  some (some (.bool true))

end Ghost

section Operations

open UltrastateGraphTest.Core.NotationTest (exprs)

/-- A state of `exprs`: `n` 2, flags, a log of 7 and 8, an option of 4,
a pair, and 300. -/
def st0 : Val := .record "S" [.int 2 .u8, .arr [.bool false, .bool true, .bool false],
  .seq 4 [.int 7 .u8, .int 8 .u8], .opt (some (.int 4 .u8)), .record "P" [.int 1 .u8, .int 2 .u8], .int 300 .u16]

/-- An event of `exprs`: `Put` of 3 and 4. -/
def put34 : Val := .variant "Put" [.int 3 .u8, .int 4 .u8]

/-- The result of `exprs`'s function `f` from `st0` and `put34`. -/
def result (f : String) : Option Val :=
  ((eval exprs f st0 put34).toOption).bind (·.result)

-- Each operator with Rust's precedence and meaning.
#guard result "arith" == some (.int 6 .u8)
#guard result "bits" == some (.int 1 .u8)
#guard result "minMax" == some (.int 2 .u8)
-- `push`, `take`, `drop`, `append` and `set` in a chain: [7, 8] to [2, 1].
#guard result "seq" == some (.seq 4 [.int 2 .u8, .int 1 .u8])
#guard result "last" == some (.int 8 .u8)
#guard result "len" == some (.int 2 .u8)
#guard result "narrow" == some (.opt none)
#guard result "widen" == some (.int 2 .u16)
-- `match` on an event, on an option, and by path with a wildcard.
#guard result "matchEv" == some (.int 3 .u8)
#guard result "matchOpt" == some (.int 5 .u8)
#guard result "matchPath" == some (.int 7 .u8)
#guard result "record" == some (.int 1 .u8)
#guard result "ite" == some (.int 2 .u8)
#guard result "call" == some (.int 5 .u8)

/-- `exprs` with one more function, `q`, whose result is `e`. -/
def seqOf (e : Expr) : Prog :=
  { exprs with fns := exprs.fns ++ [{ name := "q", result := some (.seq (.dom "Small") 4, e) }] }

/-- `q`'s result, if it ends without a fault. -/
def q (e : Expr) : Option Val :=
  (eval (seqOf e) "q" st0 put34).toOption.bind (·.result)

/-- The fault `q` stops with, if any. -/
def qFault (e : Expr) : Option Fault :=
  fault (seqOf e) "q" st0 put34

/-- `state.log`. -/
def log : Expr := .field .state "log"

-- Sequence operations at their edges: `take` and `drop` within the length,
-- `append` within the capacity, `set` within the length (G3.6, G3.2).
#guard qFault (.take log (.num 3 .u8)) == some (.capacity "q")
#guard q (.drop log (.num 2 .u8)) == some (.seq 4 [])
#guard q (.append log log) == some (.seq 4 [.int 7 .u8, .int 8 .u8, .int 7 .u8, .int 8 .u8])
#guard qFault (.append (.append log log) log) == some (.capacity "q")
#guard qFault (.set log (.num 2 .u8) (.num 1 .u8)) == some (.index "q")

/-- A function whose result is `op` of the `i8`s `x` and `y`. -/
def signed (op : BinOp) (x y : Int) : Option Val :=
  match eval (withFn { name := "b", result := some (.int .i8, .bin op (.num x .i8) (.num y .i8)) })
      "b" (state 0) tick with
  | .ok o => o.result
  | .error _ => none

-- `&`, `|` and `^` of signed integers, on their two's complement as Rust's.
#guard signed .band (-1) 5 == some (.int 5 .i8)
#guard signed .bor (-6) 1 == some (.int (-5) .i8)
#guard signed .bxor (-1) 1 == some (.int (-2) .i8)
#guard signed .band (-128) (-1) == some (.int (-128) .i8)

end Operations

section Relation

/-- `prog` with record `B`, `lo <= hi`, and a function that breaks the
relation of a local `B` by assigning one field. -/
def relProg : Prog := { prog with
  records := prog.records ++ [{ name := "B", fields := [("lo", small), ("hi", small)],
                                 rel := .cmp .le (.var "lo") (.var "hi") }]
  fns := prog.fns ++ [
    { name := "broken", result := some (.bool, .bin .gt (.field (.var "b") "lo") (.field (.var "b") "hi")),
      body := [.let_ "b" (.record "B") true (.record "B" [n8 1, n8 3]),
               .assign (.field (.var "b") "lo") (n8 9)] },
    { name := "kept", result := some (.bool, .bin .le (.field (.var "b") "lo") (.field (.var "b") "hi")),
      body := [.let_ "b" (.record "B") true (.record "B" [n8 1, n8 3]),
               .assign (.field (.var "b") "lo") (n8 2)] }] }

-- A field of a local record assigned so that its relation breaks faults
-- (G3.5); one that keeps it does not.
#guard relProg.checks
#guard fault relProg "broken" (state 0) tick == some (.domain "broken")
#guard ((eval relProg "kept" (state 0) tick).toOption.bind (·.result)) == some (.bool true)

end Relation

end UltrastateGraphTest.Core.EvalTest
