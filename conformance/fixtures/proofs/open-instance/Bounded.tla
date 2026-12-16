------------------------------ MODULE Bounded -------------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* A theorem under an assumption about a constant.
EXTENDS Naturals

CONSTANT C

ASSUME Positive == C \in Nat /\ C > 0

THEOREM NotZero == C # 0
BY Positive
=============================================================================
