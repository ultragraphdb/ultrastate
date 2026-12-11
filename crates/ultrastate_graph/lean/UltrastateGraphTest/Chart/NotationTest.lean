-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Notation
import UltrastateGraphTest.Chart.SemanticsTest

/-! Tests of `chart! { … }`: the charts of `SemanticsTest` written in it
are the same terms as their data, each construct expands to the data
written by hand, and each refusal names what is wrong. -/

namespace UltrastateGraphTest.Chart.NotationTest

open UltrastateGraph.Chart

/-! ### The charts of the crate's tests -/

/-- `qhsmtst`, as `tests/utils_tests/charts/qhsmtst.rs` declares it. -/
def qhsmtst : Chart := chart! {
  machine QHsmTst;
  initial -> s2 / top_init;
  state s {
    entry / s_entry;
    exit / s_exit;
    initial -> s11 / s_init;
    I {
      [foo] / s_i;
      [else] pass;
    }
    E -> s11 / s_e;
    TERMINATE / terminate;
  }
  state s1 : s {
    entry / s1_entry;
    exit / s1_exit;
    initial -> s11 / s1_init;
    I / s1_i;
    D {
      [no_foo] -> s / s1_d;
      [else] pass;
    }
    A -> s1 / s1_a;
    B -> s11 / s1_b;
    F -> s211 / s1_f;
    C -> s2 / s1_c;
  }
  state s11 : s1 {
    entry / s11_entry;
    exit / s11_exit;
    H -> s / s11_h;
    D {
      [foo] -> s1 / s11_d;
      [else] pass;
    }
    G -> s211 / s11_g;
  }
  state s2 : s {
    entry / s2_entry;
    exit / s2_exit;
    initial -> s211 / s2_init;
    I {
      [no_foo] / s2_i;
      [else] pass;
    }
    F -> s11 / s2_f;
    C -> s1 / s2_c;
  }
  state s21 : s2 {
    entry / s21_entry;
    exit / s21_exit;
    initial -> s211 / s21_init;
    G -> s1 / s21_g;
    A -> s21 / s21_a;
    B -> s211 / s21_b;
  }
  state s211 : s21 {
    entry / s211_entry;
    exit / s211_exit;
    H -> s / s211_h;
    D -> s21 / s211_d;
  }
}

example : qhsmtst = SemanticsTest.qhsmtst := rfl

/-- The lamp, as `tests/utils_tests/charts/lamp.rs` declares it. -/
def lamp : Chart := chart! {
  machine Light;
  initial -> off;

  state off {
    Switch -> on history;
  }
  state on {
    entry / lit;
    exit / dark;
    initial -> dim;
    history shallow -> bright;
    Switch -> off;
  }
  state dim : on {
    entry / dimmed;
    Turn -> bright;
  }
  state bright : on {
    entry / full;
    -- One row, either signal.
    Turn, Tap -> dim;
  }
}

example : lamp = SemanticsTest.lamp := rfl

/-- The toaster, as `tests/utils_tests/charts/toaster.rs` declares it. -/
def toaster : Chart := chart! {
  machine Toaster;
  initial -> doorClosed;
  state doorClosed {
    entry / door_closed;
    exit / nothing;
    initial -> off;
    history shallow -> off;
    OPEN -> doorOpen;
    TOAST -> toasting;
    BAKE -> baking;
    OFF -> off;
  }
  state heating : doorClosed {
    entry / heater_on;
    exit / heater_off;
    initial -> toasting / heating_init;
  }
  state toasting : heating {
    entry / toasting;
  }
  state baking : heating {
    entry / baking;
  }
  state off : doorClosed {
    entry / toaster_off;
  }
  state doorOpen {
    entry / door_open_lamp_on;
    exit / lamp_off;
    CLOSE -> doorClosed history;
  }
}

example : toaster = SemanticsTest.toaster := rfl

/-- The machine of every kind, as `tests/utils_tests/charts/every.rs`
declares it. -/
def every : Chart := chart! {
  machine Every;
  initial -> s / begin;

  state s {
    entry / s_in;
    exit / s_out;
    initial -> s11 / s_init;
    history deep -> s21;
    E -> t / act;
    K / act;
  }
  state s1 : s {
    entry / s1_in;
    exit / s1_out;
    initial -> s11;
    history shallow -> s12;
    A -> s1 / act;
    B -> s12 / act;
    C -> s / act;
    D -> s21 / act;
  }
  state s11 : s1 {
    entry / s11_in;
    exit / s11_out;
    F / first {
      [never] -> t;
      [holds] {
        [never];
        [else] -> s12 / act;
      }
      [else];
    }
    G;
    H { [never] pass; [holds] / act; [else] pass; }
  }
  state s12 : s1 {
    entry / s12_in;
    exit / s12_out;
    I -> s11;
    L -> s1 history / act;
  }
  state s2 : s {
    entry / s2_in;
    exit / s2_out;
    initial -> s21;
  }
  state s21 : s2 {
    entry / s21_in;
    exit / s21_out;
    F / act;
    L -> s history / act;
  }
  state t {
    entry / t_in;
    exit / t_out;
    I -> s1 history;
    J -> s history / act;
    A, B {
      [holds] / act;
      [else];
    }
    C, D / act;
  }
}

example : every = SemanticsTest.every := rfl

/-! ### Each construct -/

/-- The handlers of the one state of a chart. -/
def handlers (c : Chart) : List Handler :=
  (c.states.head?.map (·.handlers)).getD []

-- The header: the machine's name, and its initial transition with and
-- without an action; a state with nothing in it.
#guard chart! { machine M; initial -> a; state a { } } ==
  { name := "M", initial := { target := "a" }, states := [{ name := "a" }] }
#guard (chart! { machine M; initial -> a / go; state a { } }).initial ==
  { target := "a", action := some "go" }

-- A state's parent; no parent.
#guard (chart! { machine M; initial -> a; state a { } state b : a { } }).states.map (·.parent) ==
  [none, some "a"]

-- `entry`, `exit`, `initial` with and without an action, and both
-- histories.
#guard (chart! { machine M; initial -> a; state a {
    entry / i; exit / o; initial -> b / n; history deep -> b; } }).states ==
  [{ name := "a", entry := some "i", exit := some "o"
     initial := some { target := "b", action := some "n" }
     history := some { memory := .deep, default := "b" } }]
#guard (chart! { machine M; initial -> a; state a { initial -> b; history shallow -> b; } }).states ==
  [{ name := "a", initial := some { target := "b" }
     history := some { memory := .shallow, default := "b" } }]

-- Each outcome: a transition, through history, with an action, both;
-- `/ a;`, `;` and `pass;`; one signal or several.
#guard handlers (chart! { machine M; initial -> a; state a {
    A -> b; B -> b history; C -> b / x; D -> b history / x;
    E / x; F; G pass; H, I, J -> b; } }) ==
  [⟨["A"], .go "b" false none⟩, ⟨["B"], .go "b" true none⟩, ⟨["C"], .go "b" false (some "x")⟩,
   ⟨["D"], .go "b" true (some "x")⟩, ⟨["E"], .stay (some "x")⟩, ⟨["F"], .stay none⟩,
   ⟨["G"], .pass⟩, ⟨["H", "I", "J"], .go "b" false none⟩]

-- A choice: of `[else]` alone, with and without an action before it.
#guard handlers (chart! { machine M; initial -> a; state a { A { [else] pass; } B / x { [else]; } } }) ==
  [⟨["A"], .choice none (.else_ .pass)⟩, ⟨["B"], .choice (some "x") (.else_ (.stay none))⟩]

-- Every outcome in a branch, a branch's choice with an action and one
-- without, nested two deep, in order.
#guard handlers (chart! { machine M; initial -> a; state a {
    A {
      [g] -> b;
      [g] -> b history / x;
      [g] / x;
      [g];
      [g] pass;
      [g] / x { [h] { [k] -> b; [else] pass; } [else] / y; }
      [else] -> b history;
    } } }) ==
  [⟨["A"], .choice none
    (.guard "g" (.go "b" false none)
    (.guard "g" (.go "b" true (some "x"))
    (.guard "g" (.stay (some "x"))
    (.guard "g" (.stay none)
    (.guard "g" .pass
    (.guard "g" (.choice (some "x")
        (.guard "h" (.choice none (.guard "k" (.go "b" false none) (.else_ .pass)))
        (.else_ (.stay (some "y")))))
    (.else_ (.go "b" true none))))))))⟩]

-- A name that is a Lean keyword, in guillemets.
#guard chart! { machine «if»; initial -> «do»; state «do» { «fun» / «at»; } } ==
  { name := "if", initial := { target := "do" }
    states := [{ name := "do", handlers := [⟨["fun"], .stay (some "at")⟩] }] }

/-! ### Refusals -/

/-- error: a choice ends in `[else]`: state `a`, signal `A` -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { A { [g] pass; } } }

/-- error: a choice ends in `[else]`: state `a`, signal `A` -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { A / x { } } }

/-- error: a choice ends in `[else]`: state `a`, signal `A` -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { A { [else] pass; [g] pass; } } }

/-- error: a choice ends in `[else]`: state `a`, signal `A` -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { A { [else] pass; [else]; } } }

-- In a nested choice, the item's first signal.
/-- error: a choice ends in `[else]`: state `b`, signal `B` -/
#guard_msgs in
example : Chart := chart! {
  machine M;
  initial -> a;
  state a { A { [else]; } }
  state b : a { B, C { [g] { [h]; } [else]; } }
}

/-- error: `pass` is one of the notation's words -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { pass; } }

/-- error: `entry` is one of the notation's words -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { entry -> b; } }

/-- error: `initial` is one of the notation's words -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { initial -> b history; } }

/-- error: `deep` is one of the notation's words -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { A { [deep]; [else]; } } }

/-- error: `history` is one of the notation's words -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> history; state a { } }

/-- error: `a.b` is no name; a name is one identifier, without `.` -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { A / a.b; } }

/-- error: `a.b` is no identifier -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { A / «a.b»; } }

/-- error: a history is `shallow` or `deep`, not `full` -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { history full -> b; } }

/-- error: state `a`: its items stand in the order `entry`, `exit`, `initial`, `history`, transitions, each of the first four at most once -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { exit / o; entry / i; } }

/-- error: state `a`: its items stand in the order `entry`, `exit`, `initial`, `history`, transitions, each of the first four at most once -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { entry / i; entry / j; } }

/-- error: state `a`: its items stand in the order `entry`, `exit`, `initial`, `history`, transitions, each of the first four at most once -/
#guard_msgs in
example : Chart := chart! { machine M; initial -> a; state a { A; history deep -> b; } }

end UltrastateGraphTest.Chart.NotationTest
