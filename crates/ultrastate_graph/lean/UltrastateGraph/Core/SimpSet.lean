-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import Lean

/-!
The simp set `core_eval`: the definitions `Core.eval` unfolds into, which
`core_denote` rewrites with. Registered here, apart from its use, as Lean
requires.
-/

register_simp_attr core_eval
