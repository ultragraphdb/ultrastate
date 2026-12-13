// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The printer's integer operators against `tla-rs`, over every operand value of up to 16 bits,
//! compiled as the dev profile (debug assertions, overflow checks) and as the release profile.
//! The process holds the model of the arithmetic fixture.
#![cfg(test)]

use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use tla_tools_value::Value;
use ultrastate_codegen::{IntRange, Printer, RustType, TypeTable};
use ultrastate_tla::TlaModel;

/// An operator, its table in the fixture, and its operands' values.
struct Case {
    op: &'static str,
    table: &'static str,
    operands: &'static [(i64, i64)],
}

const BYTE: (i64, i64) = (-128, 127);
const DIVISOR: (i64, i64) = (1, 255);
const WIDE: (i64, i64) = (-32768, 32767);

const CASES: [Case; 14] = [
    Case {
        op: "Add",
        table: "AddT",
        operands: &[BYTE, BYTE],
    },
    Case {
        op: "Sub",
        table: "SubT",
        operands: &[BYTE, BYTE],
    },
    Case {
        op: "Mul",
        table: "MulT",
        operands: &[BYTE, BYTE],
    },
    Case {
        op: "Rem",
        table: "RemT",
        operands: &[BYTE, DIVISOR],
    },
    Case {
        op: "Div",
        table: "DivT",
        operands: &[BYTE, DIVISOR],
    },
    Case {
        op: "Less",
        table: "LessT",
        operands: &[BYTE, BYTE],
    },
    Case {
        op: "AtMost",
        table: "AtMostT",
        operands: &[BYTE, BYTE],
    },
    Case {
        op: "More",
        table: "MoreT",
        operands: &[BYTE, BYTE],
    },
    Case {
        op: "AtLeast",
        table: "AtLeastT",
        operands: &[BYTE, BYTE],
    },
    Case {
        op: "Max",
        table: "MaxT",
        operands: &[BYTE, BYTE],
    },
    Case {
        op: "Neg",
        table: "NegT",
        operands: &[WIDE],
    },
    Case {
        op: "Mod7",
        table: "Mod7T",
        operands: &[WIDE],
    },
    Case {
        op: "Half",
        table: "HalfT",
        operands: &[WIDE],
    },
    Case {
        op: "Poly",
        table: "PolyT",
        operands: &[WIDE],
    },
];

fn model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    let config = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/Arith.cfg");
    MODEL.get_or_init(|| TlaModel::load(&config).unwrap())
}

/// A value as both sides print it.
fn text(value: &Value) -> String {
    value
        .as_int()
        .map_or_else(|| value.as_bool().unwrap().to_string(), |i| i.to_string())
}

/// The values of the function `value`, a tuple or another function, in ascending arguments.
fn func_values(value: &Value) -> Vec<Value> {
    let value = value.materialize().unwrap();
    if let Value::Tuple(items) = &value {
        items.to_vec()
    } else if let Value::Func(func) = &value {
        func.values.to_vec()
    } else {
        panic!("{value} is not a function")
    }
}

/// The values of the table `name`, a function of one or two arguments, in ascending operands.
fn expected(name: &str) -> String {
    let def = model().module().definition(name).unwrap();
    let mut out = String::new();
    for value in func_values(&model().eval_definition(def).unwrap()) {
        if value.as_int().is_some() || value.as_bool().is_some() {
            writeln!(out, "{}", text(&value)).unwrap();
        } else {
            for v in func_values(&value) {
                writeln!(out, "{}", text(&v)).unwrap();
            }
        }
    }
    out
}

/// A program printing each case's table, one value per line.
fn program() -> String {
    let model = model();
    let mut printer = Printer::new(model, TypeTable::read(model).unwrap()).unwrap();
    let mut main = String::from(
        "fn main() {\n    use std::io::Write;\n    let mut o = std::io::BufWriter::new(std::io::stdout());\n",
    );
    for case in &CASES {
        let params: Vec<RustType> = case
            .operands
            .iter()
            .map(|(lo, hi)| RustType::Int(IntRange::new(*lo, *hi)))
            .collect();
        let (name, _) = printer.print_definition(case.op, &params).unwrap();
        let loops = match case.operands {
            [(alo, ahi), (blo, bhi)] => format!(
                "    for a in {alo}..={ahi} {{ for b in {blo}..={bhi} {{ writeln!(o, \"{{}}\", {name}(a, b)).unwrap(); }} }}\n"
            ),
            [(lo, hi)] => format!(
                "    for a in {lo}..={hi} {{ writeln!(o, \"{{}}\", {name}(a)).unwrap(); }}\n"
            ),
            _ => unreachable!(),
        };
        main.push_str(&format!(
            "    writeln!(o, \"{}\").unwrap();\n{loops}",
            case.table
        ));
    }
    main.push_str("}\n");
    let mut code: String = printer
        .functions()
        .iter()
        .map(|f| f.code().to_owned() + "\n")
        .collect();
    for (_, helper) in printer.helpers(&code, 8) {
        code.push_str(&helper);
    }
    format!("#![allow(dead_code)]\n{code}\n{main}")
}

fn run(source: &PathBuf, flags: &[&str], exe: &str) -> String {
    let dir = source.parent().unwrap();
    let output = Command::new("rustc")
        .current_dir(dir)
        .args(["--edition", "2021", "-o", exe])
        .args(flags)
        .arg(source)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(dir.join(exe)).output().unwrap();
    assert!(
        run.status.success(),
        "{exe}: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap()
}

#[test]
fn the_printed_operators_compute_what_tla_rs_computes() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ultrastate_codegen/semantics");
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("arith.rs");
    std::fs::write(&source, program()).unwrap();
    let mut want = String::new();
    for case in &CASES {
        want.push_str(case.table);
        want.push('\n');
        want.push_str(&expected(case.table));
    }
    let dev = run(
        &source,
        &[
            "-C",
            "opt-level=0",
            "-C",
            "debug-assertions=on",
            "-C",
            "overflow-checks=on",
        ],
        "arith_dev",
    );
    assert!(dev == want, "dev differs from tla-rs");
    let release = run(
        &source,
        &[
            "-C",
            "opt-level=3",
            "-C",
            "debug-assertions=off",
            "-C",
            "overflow-checks=off",
        ],
        "arith_release",
    );
    assert!(release == want, "release differs from tla-rs");
    assert_eq!(
        want.lines().count(),
        14 + 8 * 65536 + 2 * 256 * 255 + 4 * 65536
    );
}
