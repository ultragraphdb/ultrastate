// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

// `printer_arith_tests`, `printer_bound_tests`, `printer_except_tests`, `printer_expr_tests`,
// `printer_instance_tests`, `printer_let_closure_tests`, `printer_let_tests`,
// `printer_names_tests`, `printer_quant_tests` and `printer_seq_tests` are test targets of their
// own (`Cargo.toml`): each process holds the model of its fixture.

#[cfg(test)]
mod printer_subset_tests;
#[cfg(test)]
mod printer_tests;
