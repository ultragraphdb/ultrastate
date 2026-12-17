# overview 

The vision: generate the core of an algorithm or protocol as Rust from a machine-verified specification, so that the Rust code is correct because it is equivalent to the verified specification. This moves the effort to the design stage, where a change is cheap.

The second stage tests the generated crate exhaustively: `ultrastate_sweep` explores every reachable state within the declared input bounds, and `ultrastate_statechart`'s coverage shows which of the state machine's transitions the exploration took. This catches what the specification cannot see, such as stack overflows or exhausted recursion.


## Building and Running

The project uses `make` to simplify the execution of common development tasks. The `makefile` in the root of the project
defines the following commands:

* `make build`: Builds the entire mono-repo
* `make test`: Tests the entire mono-repo (Slow)
* `make check-receipts`: Compares each receipt and proof record with the files it names (Fast; runs no check)
* `make fix`: Fixes linting issues as reported by `clippy`, and fails on any left, as CI does.
* `make format`: Formats all code according to the `cargo fmt` style.

### Code Conventions

- Memory is allocated during construction. Nothing allocates on the data path after setup.
- Files stay under roughly 400 lines; split by responsibility before that
- Every source file carries the Apache 2.0 header (`scripts/license-headers.py`)

## Development Conventions

Building and testing a specific crate is preferred over building the entire project.
Use the following commands by default.

`cargo build -p crate_name`

`cargo test -p crate_name`

After a major code change, format and lint the entire code base:

`make format && make fix`

Only when an entire change set has been completed, you run:

`make format && make fix` Format and fix lints

`make build`: Builds the entire mono-repo

`make test`: Tests the entire mono-repo

To rebuild and test the entire repo before pushing to GitHub. 

## Code documentation

1) Document what the code does; never its history or justification;
2) Use clear and exact language
3) Verify each statement against the actual code
4) Explain only non-obvios aspects or decisions.
5) Keep it conscise, and correct.

Use @docs/ParamedicEditing.md as editing guide for clarity. 

## Code testing

You aim for close to one hundred percent test coverage of all added or edited code files.
The only exception is if, for some reason, some code is impossible to reach. Then you skip testing that dead code.

### Closing a hole in a check

When a check accepts an error it should refuse:

1. Plant the error in a test and see it pass the check.
2. Correct the check until it refuses the error.
3. List the error in `conformance/refused/`: `checks.txt` for the checks behind a receipt, `proofs.txt` for the
   proof gate, `gate.txt` for the conformance gate.

A receipt names the SHA-256 of its list, so the new line makes stale every receipt that the weaker check wrote.

### Mutation testing

`scripts/mutants.sh` runs `cargo mutants`, which changes one expression at a time and re-runs
the tests. A mutant no test objects to is a decision nothing pins. It answers the question coverage
cannot.

Point it at code where a wrong constant or a flipped comparison yields a plausible number rather
than a crash: numeric kernels, tolerance gates, index arithmetic. 

Equivalent mutants — changes that cannot alter behaviour — belong in `.cargo/mutants.toml`, each
with the measurement that settles it rather than an assertion that it is fine. A survivor not
listed there is a real gap.

Those entries are regular expressions matched against text that is itself full of regex
metacharacters, and getting one wrong is silent both ways: an unescaped `+` or `*` matches nothing,
an unescaped `||` matches everything, and `cargo mutants` reports neither. Escape them, and confirm
the entry did what it claims with the `comm` check the file carries.

An entry must also match no *more* than it argues for, which the same check shows. A pattern like
`replace + with * in <function>` reads as one mutation and matches every `+` in that function,
index arithmetic included. Two such entries once hid 32 mutants the suite was killing in order to
excuse 5 it could not. Prefer a pattern that resolves to a single mutant; where none exists,
describe the equivalence in prose and leave the mutant in the report.

Never ever fix any test to make a broken or incorrect API pass a bogus test. Never.

If you encounter a severe bug that requires refactoring beyond the first level implementation, and you suspect a large blast radius of breaking changes, ask the user how to proceed.

If you can derive a cleaner or better architecture, please do so and refactor downstream tests. This is okay. However, do not compromise any architecture for test compatibility, because remember, test exists to decide if the API is correct or not. If the API changes, so do the tests to veify that the new architectue is correct.

## Code structure

Each crate adheres to the following base structure

src/errors/mod.rs  # contains each error type in a separate file
src/traits/mod.rs # contains each trait in a separate file
src/type/mod.rs # contains each type in a separate file

## One type, one Rust module.

For very small types (total implementation in less than 25 lines), the type is stored in file named as snail_case of the type name. For example:

src/types/small_type.rs

For more complex types, the type is stored a folder module for example,
the type Uncertain is stored in:

src/types/uncertain/mod.rs

The mod.rs contains the type definition and constructors.

When the type implements multiple traits, each trait is stored within
a file named after the implementing trait or trait group. For example,
when implementing PartialEq and Debug for type Uncertain, these would be in
files:

src/types/uncertain/uncertain_debug.rs
src/types/uncertain/uncertain_part_eq.rs

## Optional src folders
src/extensions/mod.rs # contains type extensions i.e. a default impl for a trait
src/utils/mod.rs # contains utils

## Test structure

Every single test files must be registered to the correspoding mod file and that module must be registered with its higher up module. ensure the corrext #[cfg(test)] annotation is set for each registeres test file.

The tests folder replicates the exact src folder structure, for for example:

tests/errors/mod.r  # contains tests for each error type in a separate file
tests/traits/mod.rs # Optional contains tests for each  trait in a separate file
tests/type/mod.rs # contains tests for each  type in a separate file

Test files replicate the source file name with an appended _tests. For example,
a source file

`src/errors/normal_error/normal_error.rs`

is matched with the test file under the tests folder:

`test/errors/normal_error/normal_error_tests.rs`

Shared utils used for testing are actually stored in the src tree under:

`src/utils_tests/mod.rs # contains utils`


The usage of a prelude file is prohibited.

## Code export

* All public errors, traits, and errors are exported from src/lib.rs
* internal modules remain private at the root level.

## Code import

When importing from a crate, always import directly from the root level, for example:

`use ultrastate::{ProcessAnalysis, ProcessResultFormatter};`

## Code conventions

Field visibility:
* Public types: All fields will be private, and access will be provided through
  constructors, getters, and setters as appropriate.
* Private types: Public fields may be used, provided they do not
  leak outside their narrowly defined scope.

Static Dispatch:
* Use static dispatch
* Avoid usage of dyn, trait objects, and dynamic dispatch
