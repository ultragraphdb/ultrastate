----------------------- MODULE UnevaluatedAssumption ------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* The gate must refuse this module: no model evaluates its listed assumption.
\* tlapm proves every obligation.
EXTENDS Naturals

ASSUME Wrong == 1 = 2

THEOREM Same == 1 = 2
BY Wrong
=============================================================================
