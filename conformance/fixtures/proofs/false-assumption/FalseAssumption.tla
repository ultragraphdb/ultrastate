-------------------------- MODULE FalseAssumption ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* The gate must refuse this module: tla-rs finds its listed assumption false.
\* tlapm proves every obligation.
EXTENDS Naturals

ASSUME Wrong == 1 = 2

THEOREM Same == 1 = 2
BY Wrong
=============================================================================
