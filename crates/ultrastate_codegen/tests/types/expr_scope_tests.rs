// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/types/expr_scope.rs`, compiled into the library: the type is internal.

use std::collections::HashMap;

use tla_tools_resolve::DefId;

use crate::RustType;
use crate::types::expr_scope::ExprScope;

#[test]
fn every_local_in_scope_is_a_name_no_new_local_takes() {
    let scope = ExprScope {
        params: vec![("p".to_owned(), RustType::Bool)],
        lets: vec![(DefId(0), "r".to_owned(), RustType::Bool)],
        vars: HashMap::from([(0, ("self.x".to_owned(), RustType::Bool))]),
        locals: vec!["nodes".to_owned()],
    };
    assert_eq!(scope.names().collect::<Vec<_>>(), ["p", "r", "nodes"]);
    assert_eq!(scope.params().len(), 1);
    assert_eq!(scope.lets().len(), 1);
    assert_eq!(scope.vars().len(), 1);
}
