-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Pred

/-! Tests of the predicate language. -/

namespace UltrastateGraphTest.Core.PredTest

open UltrastateGraph.Core

/-- `x % 2 = 1`. -/
def odd : Pred := .cmp .eq (.rem (.var "x") 2) (.lit 1)

-- The remainder is Rust's: truncated toward zero, so -7 % 2 is -1.
#guard (Term.rem (.lit (-7)) 2).eval (fun _ => 0) == -1
#guard odd.eval (fun _ => 3) && !odd.eval (fun _ => 4) && !odd.eval (fun _ => -3)
#guard (Pred.and odd (.not (.cmp .gt (.var "x") (.lit 5)))).eval (fun _ => 5)
#guard (Pred.or odd (.cmp .le (.var "x") (.lit 0))).eval (fun _ => -2)
#guard (Pred.cmp .ne (.var "a") (.var "b")).vars == ["a", "b"]
#guard (Pred.cmp .eq (.rem (.var "x") 0) (.lit 0)).remByZero
#guard !odd.remByZero

end UltrastateGraphTest.Core.PredTest
