-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.Counter
import UltrastateGraphTest.Utils.History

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

end UltrastateGraphTest.Core.EvalTest
