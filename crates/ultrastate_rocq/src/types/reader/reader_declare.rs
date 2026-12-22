// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefId, Expr, ExprKind};

use super::{Frame, Read, Reader};
use crate::types::ir::{Set, Term, Ty, UnionTy};
use crate::types::schema::{Constructor, Enumeration, Field, Record};

/// The sets of a record set's fields, by name.
type Fields<'e> = Vec<(&'e str, &'e Expr)>;

impl Reader<'_> {
    /// The type that the definition `def`, whose body is `body`, gives a name to, if it is a set
    /// of strings, of records, or of records told apart by `tag`.
    pub(crate) fn declared(&mut self, def: DefId, body: &Expr) -> Read<Option<Set>> {
        let frame = Frame::new(
            def,
            self.module.spec().def(def).frame_size,
            Vec::new(),
            None,
        );
        let parts = united(body);
        if let [ExprKind::SetEnum(items)] =
            parts.iter().map(|part| &part.kind).collect::<Vec<_>>()[..]
        {
            let texts: Option<Vec<&str>> = items.iter().map(string).collect();
            return Ok(texts
                .filter(|texts| !texts.is_empty())
                .map(|texts| self.enumeration(def, &texts)));
        }
        let mut records: Vec<Fields<'_>> = Vec::new();
        let mut others: Vec<&Expr> = Vec::new();
        for part in parts {
            if let ExprKind::RecordSet(fields) = &part.kind {
                records.push(
                    fields
                        .iter()
                        .map(|(name, set)| (name.as_str(), set))
                        .collect(),
                );
            } else {
                others.push(part);
            }
        }
        let Some(first) = records.first() else {
            return Ok(None);
        };
        if first.iter().any(|(name, _)| *name == "tag") {
            return self.tagged(def, &records, &others, &frame).map(Some);
        }
        if records.len() > 1 {
            return Err(self.refuse_def(def, "a union of records without a tag"));
        }
        self.recorded(def, first, &others, &frame).map(Some)
    }

    /// The enumeration of the strings `texts` that `def` names.
    fn enumeration(&mut self, def: DefId, texts: &[&str]) -> Set {
        let wanted = self.module.definition_name(def).to_owned();
        let name = self.names.global(&wanted, &format!("{wanted}_strings"));
        let mut elements: Vec<(String, String)> = Vec::new();
        for text in texts {
            if elements.iter().any(|(known, _)| known == text) {
                continue;
            }
            let constructor = capitalized(text);
            let other = format!("{name}{constructor}");
            let is_defined = self.module.definition(&constructor).is_some();
            let constructor = self.names.constructor(&constructor, &other, is_defined);
            elements.push(((*text).to_owned(), constructor));
        }
        self.schema.enumerations.push(Enumeration {
            name: name.clone(),
            elements,
        });
        Set::Enum(name)
    }

    /// The record type of the fields `fields` that `def` names, with the values `others` beside.
    fn recorded(
        &mut self,
        def: DefId,
        fields: &Fields<'_>,
        others: &[&Expr],
        frame: &Frame,
    ) -> Read<Set> {
        let wanted = self.module.definition_name(def).to_owned();
        let mut sets = Vec::new();
        for (name, expr) in fields {
            let set = self.set(expr, frame)?;
            self.check_elements(&set, expr, frame)?;
            sets.push(((*name).to_owned(), set));
        }
        let name = self.names.global(&wanted, &format!("{wanted}_record"));
        let mut read = Vec::new();
        for (field, set) in sets {
            let projection = self.names.global(&field, &format!("{name}_{field}"));
            let ty = set.element();
            read.push(Field {
                name: field,
                projection,
                set,
                ty,
            });
        }
        let make = format!("mk{name}");
        self.schema.records.push(Record {
            name: name.clone(),
            make,
            fields: read,
            others: Vec::new(),
        });
        let ty = Ty::Record(name.clone());
        let mut values = Vec::new();
        for other in others {
            let Set::Values(found, _) = self.value_set(other, frame, &ty)? else {
                return Err(self.refuse(
                    frame,
                    other,
                    "a set of records beside that of a record type",
                ));
            };
            values.extend(found);
        }
        if let Some(record) = self
            .schema
            .records
            .iter_mut()
            .find(|record| record.name == name)
        {
            record.others = values;
        }
        Ok(Set::Record(name))
    }

    /// `expr`, a set of values of the type `ty`.
    fn value_set(&mut self, expr: &Expr, frame: &Frame, ty: &Ty) -> Read<Set> {
        let ExprKind::SetEnum(items) = &expr.kind else {
            return self.set(expr, frame);
        };
        let values: Read<Vec<Term>> = items
            .iter()
            .map(|item| self.typed(item, frame, ty))
            .collect();
        Ok(Set::Values(values?, ty.clone()))
    }

    /// The constructors of the record sets `records`, each told apart by its `tag`.
    fn tagged(
        &mut self,
        def: DefId,
        records: &[Fields<'_>],
        others: &[&Expr],
        frame: &Frame,
    ) -> Read<Set> {
        let union = if self.module.definition_name(def) == "Message" {
            UnionTy::Message
        } else if self.events == Some(def) {
            UnionTy::Event
        } else {
            let what = "a union of records told apart by tag beside Message and the local events";
            return Err(self.refuse_def(def, what));
        };
        let mut names = Vec::new();
        for record in records {
            let tag = record
                .iter()
                .find(|(name, _)| *name == "tag")
                .map(|(_, set)| *set);
            let texts = tag.and_then(strings);
            let Some(texts) = texts else {
                return Err(self.refuse_def(def, "a record set whose tag is not a set of strings"));
            };
            let mut fields = Vec::new();
            for (name, expr) in record.iter().filter(|(name, _)| *name != "tag") {
                let set = self.set(expr, frame)?;
                self.check_elements(&set, expr, frame)?;
                if union == UnionTy::Message && self.schema.has_function(&set.element()) {
                    let what = "a message with a field that holds a function or a set";
                    return Err(self.refuse(frame, expr, what));
                }
                fields.push(((*name).to_owned(), set));
            }
            for text in texts {
                if self.schema.of(union).any(|known| known.tag == text) {
                    return Err(self.refuse_def(def, &format!("the tag {text:?} twice")));
                }
                let constructor = capitalized(text);
                let other = format!("{constructor}_{union:?}");
                let is_defined = self.module.definition(&constructor).is_some();
                let name = self.names.constructor(&constructor, &other, is_defined);
                names.push(name.clone());
                let fields = fields.clone();
                self.schema.constructors.push(Constructor {
                    union,
                    tag: text.to_owned(),
                    name,
                    fields,
                    is_arrival: false,
                });
            }
        }
        let mut set = Set::Cases(union, names);
        for other in others {
            set = Set::union(set, self.set(other, frame)?);
        }
        Ok(set)
    }

    /// Adds the arrival of each message to the events.
    pub(crate) fn add_arrivals(&mut self) -> Read<()> {
        let messages: Vec<Constructor> = self.schema.of(UnionTy::Message).cloned().collect();
        for message in messages {
            if self
                .schema
                .of(UnionTy::Event)
                .any(|event| event.tag == message.tag)
            {
                let what = format!(
                    "the tag {:?} of a message and of a local event",
                    message.tag
                );
                return Err(crate::RocqError::new(&what, None));
            }
            let wanted = format!("Ev{}", message.name);
            let name = self.names.global(&wanted, &format!("{wanted}_"));
            self.schema.constructors.push(Constructor {
                union: UnionTy::Event,
                name,
                is_arrival: true,
                ..message
            });
        }
        Ok(())
    }
}

/// The operands of a `\cup`, in order.
fn united(expr: &Expr) -> Vec<&Expr> {
    if let ExprKind::Builtin {
        op: Builtin::Cup,
        args,
    } = &expr.kind
    {
        args.iter().flat_map(united).collect()
    } else {
        vec![expr]
    }
}

/// The strings of `{"a", ...}`.
fn strings(expr: &Expr) -> Option<Vec<&str>> {
    if let ExprKind::SetEnum(items) = &expr.kind {
        items.iter().map(string).collect()
    } else {
        None
    }
}

fn string(expr: &Expr) -> Option<&str> {
    if let ExprKind::Str(text) = &expr.kind {
        Some(text.as_str())
    } else {
        None
    }
}

/// `text` as the name of a constructor: a capital letter first, and no sign a name cannot have.
fn capitalized(text: &str) -> String {
    let signs = text
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' });
    let mut name: String = signs.collect();
    if let Some(first) = name.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    if name.starts_with(|c: char| c.is_ascii_uppercase()) {
        name
    } else {
        format!("T{name}")
    }
}
