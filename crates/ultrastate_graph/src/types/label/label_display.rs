// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A label written out.

use crate::{Kind, Label};
use core::fmt;

impl<const N: usize> fmt::Display for Label<'_, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rows = self.graph.rows();
        let at = self.tran.row() as usize;
        let Some(row) = rows.get(at) else {
            return f.write_str("?");
        };
        let owner = rows.get(row.owner as usize).map_or("", |r| r.name);
        match row.kind {
            Kind::State => f.write_str(row.name),
            Kind::Initial if at == 0 => f.write_str("initial"),
            Kind::Initial => write!(f, "{owner}.initial"),
            Kind::History => write!(f, "{owner}.history"),
            Kind::Entry => write!(f, "{owner}.entry"),
            Kind::Exit => write!(f, "{owner}.exit"),
            Kind::Transition | Kind::Choice | Kind::Branch => {
                // The rows of the path: the trigger's, then each guard's.
                let mut path = [at; 16];
                let mut n = 1;
                let mut depth = row.depth;
                let mut i = at;
                while depth > 0 && i > 0 && n < path.len() {
                    i -= 1;
                    if rows[i].depth < depth {
                        depth = rows[i].depth;
                        path[n] = i;
                        n += 1;
                    }
                }
                write!(f, "{owner}.{}", rows[path[n - 1]].name)?;
                for &guard in path[..n - 1].iter().rev() {
                    write!(f, "[{}]", rows[guard].name)?;
                }
                Ok(())
            }
        }
    }
}
