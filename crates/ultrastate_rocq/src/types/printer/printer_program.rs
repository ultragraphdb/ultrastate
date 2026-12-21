// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{Piece, Printer, applied, level};
use crate::types::doc::Doc;
use crate::types::ir::{Arith, Arm, Term, Ty};

impl Printer<'_> {
    /// `term` as a program: a truth value is a `bool`.
    pub(crate) fn program(&self, term: &Term) -> Piece {
        match term {
            Term::Int(value) if *value < 0 => Piece {
                doc: Doc::text(&value.to_string()),
                level: level::UNARY,
            },
            Term::Int(value) => Piece::atom(&value.to_string()),
            Term::Bool(value) => Piece::atom(if *value { "true" } else { "false" }),
            Term::Name(name) => Piece::atom(name),
            Term::Str(text) => self.refuse(&format!("the string {text:?} outside an enumeration")),
            Term::LetRef(_) => self.refuse("a LET outside its definition"),
            Term::Let(name, value, body) => self.let_in(name, value, self.program(body)),
            Term::Call(name, args) | Term::Make(name, args) | Term::Tagged(name, args) => {
                self.call(name, args)
            }
            Term::OfState(name, args) => {
                if self.is_proposition(term) {
                    return self.refuse(&format!("the proposition {name} as a value"));
                }
                self.of_state(name, self.programs(args))
            }
            Term::Var(name) => self.of_state(name, Vec::new()),
            Term::Arith(..) | Term::Neg(_) => self.arithmetic(term),
            Term::Lt(..)
            | Term::Le(..)
            | Term::Eq(..)
            | Term::Not(_)
            | Term::And(_)
            | Term::Or(_)
            | Term::Implies(..) => self.truth(term),
            Term::If(c, a, b) => self.if_then_else(c, self.program(a), self.program(b)),
            Term::Match(on, arms, other) => {
                let read = arms.iter().map(|arm| (arm, self.program(&arm.body)));
                self.match_with(
                    on,
                    read.collect(),
                    other.as_deref().map(|other| self.program(other)),
                )
            }
            Term::Field(name, record) => self.call(name, std::slice::from_ref(record)),
            Term::OfMessage(message) => self.call("of_message", std::slice::from_ref(message)),
            Term::Index(function, at) => {
                let function = self.program(function).at(level::APPLICATION);
                applied(function, vec![self.program(at)])
            }
            Term::Lambda(x, body) => self.lambda(x, body),
            Term::Update(function, at, value) => {
                let args = [&**function, &**at, &**value].map(|arg| self.program(arg));
                applied(Doc::text("upd"), args.to_vec())
            }
            Term::Characteristic(_)
            | Term::In(..)
            | Term::Subset(..)
            | Term::All(..)
            | Term::Exists(..)
            | Term::AllOf(..)
            | Term::ExistsOf(..)
            | Term::Choose(..)
            | Term::Card(_)
            | Term::Majority(_) => self.program_of_set(term),
            Term::Sequence(_)
            | Term::Len(_)
            | Term::Concat(..)
            | Term::At(..)
            | Term::SequenceOf(..)
            | Term::Tuple(_)
            | Term::Component(..) => self.collected(term),
        }
    }

    pub(crate) fn programs(&self, terms: &[Term]) -> Vec<Piece> {
        terms.iter().map(|term| self.program(term)).collect()
    }

    fn lambda(&self, x: &str, body: &Term) -> Piece {
        let head = Doc::text(&format!("fun {} =>", Self::binder(x, body)));
        let value = self.program(body).at(level::OPEN);
        Piece::new(
            level::OPEN,
            vec![head, Doc::indent(vec![Doc::Break, value])],
        )
    }

    fn call(&self, name: &str, args: &[impl std::borrow::Borrow<Term>]) -> Piece {
        let args = args.iter().map(|arg| self.program(arg.borrow()));
        applied(Doc::text(name), args.collect())
    }

    /// `a sign b`, each operand of at most the level given with it.
    pub(crate) fn infix(level: u32, sign: &str, a: (Piece, u32), b: (Piece, u32)) -> Piece {
        let sign = Doc::text(&format!(" {sign}"));
        Piece::new(level, vec![a.0.at(a.1), sign, Doc::Break, b.0.at(b.1)])
    }

    fn arithmetic(&self, term: &Term) -> Piece {
        if let Term::Neg(a) = term {
            return Piece::new(
                level::UNARY,
                vec![Doc::text("- "), self.program(a).at(level::ARGUMENT)],
            );
        }
        let Term::Arith(op, a, b) = term else {
            return self.refuse("another term than an integer");
        };
        let (level, sign) = match op {
            Arith::Add => (level::PLUS, "+"),
            Arith::Sub => (level::PLUS, "-"),
            Arith::Mul => (level::TIMES, "*"),
            Arith::Div => (level::TIMES, "/"),
            Arith::Mod => (level::TIMES, "mod"),
        };
        Self::infix(
            level,
            sign,
            (self.program(a), level),
            (self.program(b), level - 1),
        )
    }

    /// A truth value that a connective or a comparison gives, as a `bool`.
    fn truth(&self, term: &Term) -> Piece {
        let below = level::RELATION - 1;
        if let Term::Lt(a, b) = term {
            return Self::infix(
                level::RELATION,
                "<?",
                (self.program(a), below),
                (self.program(b), below),
            );
        }
        if let Term::Le(a, b) = term {
            return Self::infix(
                level::RELATION,
                "<=?",
                (self.program(a), below),
                (self.program(b), below),
            );
        }
        if let Term::Eq(ty, a, b) = term {
            return self.equal(ty, a, b);
        }
        if let Term::Not(a) = term {
            return applied(Doc::text("negb"), vec![self.program(a)]);
        }
        if let Term::Implies(a, b) = term {
            let not = applied(Doc::text("negb"), vec![self.program(a)]);
            return Self::infix(
                level::PLUS,
                "||",
                (not, level::PLUS),
                (self.program(b), level::TIMES),
            );
        }
        if let Term::And(items) = term {
            return self.connected(items, "&&", level::TIMES);
        }
        if let Term::Or(items) = term {
            return self.connected(items, "||", level::PLUS);
        }
        self.refuse("another term than a truth value")
    }

    /// `a && b && c`; in the executable form `a && (b && c)`, as `/\\` groups.
    fn connected(&self, items: &[Term], sign: &str, level: u32) -> Piece {
        let pieces = self.programs(items);
        if self.is_list {
            return self.nested(pieces, sign, level);
        }
        let all = pieces
            .into_iter()
            .map(|piece| piece.at(level - 1))
            .collect();
        Piece::new(level, vec![Doc::joined(all, &format!(" {sign}"))])
    }

    /// `a && (b && c)` of `items`.
    pub(crate) fn right(&self, items: &[Term]) -> Piece {
        self.nested(self.programs(items), "&&", level::TIMES)
    }

    fn nested(&self, mut pieces: Vec<Piece>, sign: &str, level: u32) -> Piece {
        let Some(mut last) = pieces.pop() else {
            return self.refuse("a connective of nothing");
        };
        while let Some(piece) = pieces.pop() {
            last = Self::infix(level, sign, (piece, level - 1), (last, level - 1));
        }
        last
    }

    pub(crate) fn let_in(&self, name: &str, value: &Term, body: Piece) -> Piece {
        let value = self.program(value).at(level::OPEN);
        let head = Doc::group(vec![
            Doc::text(&format!("let {name} :=")),
            Doc::indent(vec![Doc::Break, value]),
            Doc::Break,
            Doc::text("in"),
        ]);
        Piece::new(level::OPEN, vec![head, Doc::Break, body.at(level::OPEN)])
    }

    pub(crate) fn if_then_else(&self, condition: &Term, a: Piece, b: Piece) -> Piece {
        let row = vec![
            Doc::group(vec![
                Doc::text("if "),
                Doc::indent(vec![self.program(condition).at(level::OPEN)]),
            ]),
            Doc::Break,
            Doc::group(vec![
                Doc::text("then "),
                Doc::indent(vec![a.at(level::OPEN)]),
            ]),
            Doc::Break,
            Doc::text("else "),
            b.at(level::OPEN),
        ];
        Piece::new(level::OPEN, row)
    }

    /// `match on with ... end`, of the arms and the text of each.
    pub(crate) fn match_with<T: Mentions>(
        &self,
        on: &Term,
        arms: Vec<(&Arm<T>, Piece)>,
        other: Option<Piece>,
    ) -> Piece {
        let mut row = vec![
            Doc::text("match "),
            self.program(on).at(level::OPEN),
            Doc::text(" with"),
        ];
        for (arm, body) in arms {
            let mut head = format!("| {}", arm.constructor);
            for binder in &arm.binders {
                head.push(' ');
                head.push_str(if arm.body.mentions(binder) {
                    binder
                } else {
                    "_"
                });
            }
            head.push_str(" =>");
            row.push(Doc::Line);
            row.push(Doc::group(vec![
                Doc::text(&head),
                Doc::indent(vec![Doc::Break, body.at(level::OPEN)]),
            ]));
        }
        if let Some(other) = other {
            row.push(Doc::Line);
            row.push(Doc::group(vec![
                Doc::text("| _ =>"),
                Doc::indent(vec![Doc::Break, other.at(level::OPEN)]),
            ]));
        }
        row.push(Doc::Line);
        row.push(Doc::text("end"));
        Piece::new(level::ATOM, row)
    }

    /// Sequences and tuples.
    fn collected(&self, term: &Term) -> Piece {
        if let Term::Sequence(items) = term {
            let items = self
                .programs(items)
                .into_iter()
                .map(|item| item.at(level::OPEN))
                .collect();
            let row = vec![
                Doc::text("["),
                Doc::indent(vec![Doc::joined(items, ";")]),
                Doc::text("]"),
            ];
            return Piece::new(level::ATOM, row);
        }
        if let Term::Tuple(items) = term {
            let items = self
                .programs(items)
                .into_iter()
                .map(|item| item.at(level::OPEN))
                .collect();
            let row = vec![
                Doc::text("("),
                Doc::indent(vec![Doc::joined(items, ",")]),
                Doc::text(")"),
            ];
            return Piece::new(level::ATOM, row);
        }
        if let Term::Len(sequence) = term {
            return self.call("len", std::slice::from_ref(sequence));
        }
        if let Term::Concat(a, b) = term {
            let operands = (
                (self.program(a), level::APPEND - 1),
                (self.program(b), level::APPEND),
            );
            return Self::infix(level::APPEND, "++", operands.0, operands.1);
        }
        if let Term::At(ty, sequence, at) = term {
            let args = vec![self.default(ty), self.program(sequence), self.program(at)];
            return applied(Doc::text("elt"), args);
        }
        if let Term::SequenceOf(x, end, body) = term {
            let function = self.program(&Term::Lambda(x.clone(), body.clone()));
            let range = applied(Doc::text("zr"), vec![Piece::atom("1"), self.program(end)]);
            return applied(Doc::text("map"), vec![function, range]);
        }
        let Term::Component(place, width, tuple) = term else {
            return self.refuse("another term than a sequence or a tuple");
        };
        let mut piece = self.program(tuple);
        for _ in 0..(width - 1 - place).min(width.saturating_sub(1)) {
            piece = applied(Doc::text("fst"), vec![piece]);
        }
        if *place > 0 {
            piece = applied(Doc::text("snd"), vec![piece]);
        }
        piece
    }

    /// A value of the type `ty`, for an index outside a sequence.
    fn default(&self, ty: &Ty) -> Piece {
        if let Ty::Record(name) = ty
            && let Some(record) = self.schema.record(name)
        {
            let fields = record.fields.iter().map(|field| self.default(&field.ty));
            return applied(Doc::text(&record.make), fields.collect());
        }
        if let Ty::Enum(name) = ty
            && let Some((_, first)) = self
                .schema
                .enumeration(name)
                .and_then(|item| item.elements.first())
        {
            return Piece::atom(first);
        }
        if let Ty::Seq(_) = ty {
            return Piece::atom("[]");
        }
        if *ty == Ty::Int || *ty == Ty::Bool {
            return Piece::atom(if *ty == Ty::Int { "0" } else { "false" });
        }
        self.refuse("a sequence whose elements have no default value")
    }
}

/// What can use a variable.
pub(crate) trait Mentions {
    /// Whether the variable `name` occurs.
    fn mentions(&self, name: &str) -> bool;
}

impl Mentions for Term {
    fn mentions(&self, name: &str) -> bool {
        self.any(&|term| matches!(term, Term::Name(found) if found == name))
    }
}

impl Mentions for crate::types::ir::Set {
    fn mentions(&self, name: &str) -> bool {
        self.any(&|term| matches!(term, Term::Name(found) if found == name))
    }
}
