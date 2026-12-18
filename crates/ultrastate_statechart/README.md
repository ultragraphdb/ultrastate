# ultrastate_statechart

Hierarchical state machines declared once, in Rust. `statechart!` takes a
declaration in which each line states one fact (a state and its parent,
an entry or exit action, an initial transition, history, a transition, a
choice) and gives the machine's dispatch as static `match`es, a constant
graph of its rows, counters of what a run took, and its drawing as text
in the Linear Statechart Notation (M. Samek, 2026).

[`docs/ultrastate_statechart.md`](../../docs/ultrastate_statechart.md) describes the
declaration, what a machine does with an event, what the compiler
refuses, how to read and review the drawing, coverage, the QModel export,
and what is not supported.

## Acknowledgements

The drawing follows the Linear Statechart Notation by Miro Samek,
Quantum Leaps: "State Machine Modeling for the AI Era: The Linear
Statechart Notation", preprint, 2026,
[doi:10.5281/zenodo.24519410](https://doi.org/10.5281/zenodo.24519410),
licensed CC BY 4.0; a copy is in
[`paper/`](paper/Samek-2026-Linear-Statechart-Notation.pdf). Quantum
Leaps' [ai-statechart](https://github.com/QuantumLeaps/ai-statechart)
shows the notation in an interactive demo. Rows, rails, lanes and
folding come from that work.
