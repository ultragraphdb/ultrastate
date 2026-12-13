// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

/// Whether the outputs `a` and `b`, computed from the inputs `in_a` and `in_b`, agree as far as
/// the inputs' common part decides: they are equal, or each is its own input passed through,
/// or, for functions over one domain or tuples of one length, they agree part by part.
pub(crate) fn agrees(a: &Value, b: &Value, in_a: &Value, in_b: &Value) -> bool {
    let same = |x: &Value, y: &Value| x.equals(y).unwrap_or(false);
    if same(a, b) || (same(a, in_a) && same(b, in_b)) {
        return true;
    }
    if let (Value::Tuple(ta), Value::Tuple(tb), Value::Tuple(ia), Value::Tuple(ib)) =
        (a, b, in_a, in_b)
    {
        let length = ta.len();
        return [tb.len(), ia.len(), ib.len()] == [length; 3]
            && (0..length).all(|index| {
                match (ta.get(index), tb.get(index), ia.get(index), ib.get(index)) {
                    (Some(pa), Some(pb), Some(pia), Some(pib)) => agrees(pa, pb, pia, pib),
                    (None | Some(_), _, _, _) => false,
                }
            });
    }
    let (Value::Func(fa), Value::Func(fb), Value::Func(ia), Value::Func(ib)) = (a, b, in_a, in_b)
    else {
        return false;
    };
    let length = fa.keys.len();
    if [fb.keys.len(), ia.keys.len(), ib.keys.len()] != [length; 3] {
        return false;
    }
    fa.keys.iter().all(
        |key| match (a.apply(key), b.apply(key), in_a.apply(key), in_b.apply(key)) {
            (Ok(a), Ok(b), Ok(in_a), Ok(in_b)) => agrees(&a, &b, &in_a, &in_b),
            (Err(_) | Ok(_), _, _, _) => false,
        },
    )
}
