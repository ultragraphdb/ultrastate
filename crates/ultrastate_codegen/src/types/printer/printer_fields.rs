// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The types of a value's parts: what a field holds where it is read, and the type of a record
//! once a part is replaced.

use tla_tools_resolve::{DefId, ExceptKey, Expr};

use super::Printer;
use crate::{GenError, RustType, TypeField};

impl Printer<'_> {
    /// The type of the field `name` among `fields`.
    pub(super) fn field_type(
        &self,
        fields: &[TypeField],
        name: &str,
    ) -> Result<RustType, GenError> {
        fields
            .iter()
            .find(|f| f.name() == name)
            .map(|f| f.ty().clone())
            .ok_or_else(|| GenError::unsupported(format!("the missing field {name}"), None))
    }

    /// The type of the part of a value of type `base` that `path` selects.
    pub(crate) fn path_ty(
        &self,
        base: &RustType,
        path: &[ExceptKey],
    ) -> Result<RustType, GenError> {
        let Some((key, rest)) = path.split_first() else {
            return Ok(base.clone());
        };
        let part = match (key, base) {
            (ExceptKey::Field(f), RustType::Struct(name, wider)) => match wider.get(f.as_str()) {
                Some(ty) => ty.clone(),
                None => self.field_type(self.table.struct_fields(name)?, f.as_str())?,
            },
            (ExceptKey::Apply(_), RustType::Array(_, element) | RustType::Seq(_, _, element)) => {
                (**element).clone()
            }
            (ExceptKey::Field(_) | ExceptKey::Apply(_), other) => {
                return Err(GenError::unsupported(
                    format!("an EXCEPT path into {other:?}"),
                    None,
                ));
            }
        };
        self.path_ty(&part, rest)
    }

    /// The type of a value of type `base` once the part `path` selects holds a value of type
    /// `new`. A field then holds those and the values of its declared type, an entry of a function
    /// or sequence those and the ones it held.
    pub(crate) fn with_part(
        &self,
        base: &RustType,
        path: &[ExceptKey],
        new: &RustType,
    ) -> Result<RustType, GenError> {
        let Some((key, rest)) = path.split_first() else {
            return base.merge(new);
        };
        match (key, base) {
            (ExceptKey::Field(f), RustType::Struct(name, wider)) => {
                let declared = self.field_type(self.table.struct_fields(name)?, f.as_str())?;
                let held = wider.get(f.as_str()).filter(|_| !rest.is_empty());
                let part = self.with_part(held.unwrap_or(&declared), rest, new)?;
                let mut wider = wider.clone();
                let _previous = if part == declared && !self.table.is_built_in(name) {
                    wider.remove(f.as_str())
                } else {
                    wider.insert(f.as_str().to_owned(), part)
                };
                Ok(RustType::Struct(name.clone(), wider))
            }
            (ExceptKey::Apply(_), RustType::Array(len, element)) => Ok(RustType::Array(
                *len,
                Box::new(self.with_part(element, rest, new)?),
            )),
            (ExceptKey::Apply(_), RustType::Seq(name, n, element)) => Ok(RustType::Seq(
                name.clone(),
                *n,
                Box::new(self.with_part(element, rest, new)?),
            )),
            (ExceptKey::Field(_) | ExceptKey::Apply(_), other) => Err(GenError::unsupported(
                format!("an EXCEPT path into {other:?}"),
                None,
            )),
        }
    }

    /// Refuses `expr`, a value of type `ty`, as the operand of `use_of`, when a bitset struct in
    /// it may lack an element `expr` adds: the operation would not see that element. Such a set
    /// is only stored or sent, which the obligations or the type invariant prove to be within
    /// the struct's domain, or joined to a set that is.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] at `expr`.
    pub(super) fn check_whole(
        &self,
        ctx: DefId,
        expr: &Expr,
        ty: &RustType,
        use_of: &str,
    ) -> Result<(), GenError> {
        if ty.may_lack() {
            return Err(self.refuse(
                ctx,
                expr,
                &format!(
                    "{use_of} a set built of elements that may lie outside its type's: a bitset \
                     leaves them out, which only a set stored or sent allows"
                ),
            ));
        }
        Ok(())
    }
}
