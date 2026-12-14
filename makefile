#
# SPDX-License-Identifier: Apache-2.0
# Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
#

# Make will use bash instead of sh
SHELL := /usr/bin/env bash

.PHONY: help
help:
	@echo ''
	@echo '    make build   	Builds the code base incrementally (fast) for dev.'
	@echo '    make check-generated	Checks the generated crates against their hashes; also regenerates'
	@echo '                     	and compares them if ULTRASTATE_GENERATOR names the generator.'
	@echo '    make check-synod	Builds the Synod check crate in release and runs step agreement and equal'
	@echo '                     	successor sets on every reachable state of the cluster (minutes);'
	@echo '                     	THREADS=<n> sets the threads, every core without it.'
	@echo '    make check-synod-bug	Generates the Synod priest with Buggy = TRUE into a scratch folder and'
	@echo '                     	holds it to the spec with Buggy = FALSE; fails unless step agreement'
	@echo '                     	and equal successor sets both fail within 20,000 states.'
	@echo '    make conformance	Reruns the models of conformance/expected.tsv with tla-rs (TLA_RS names it)'
	@echo '                     	and compares them with TLC'"'"'s recorded results.'
	@echo '    make count   	Count LoC across the project.'
	@echo '    make fix   		Fixes linting issues as reported by clippy.'
	@echo '    make format   	Formats all code according to cargo fmt style.'
	@echo '    make fuzz   		Fuzzes every target for 60 s each (scripts/fuzz.sh --seconds N TARGET ... for more).'
	@echo '    make update   	Update rust, pulls from git remote.'
	@echo '    make test   	Tests across all crates.'


.PHONY: build
build:
	@source scripts/build.sh

.PHONY: check-generated
check-generated:
	@scripts/check-generated.py

.PHONY: check-synod
check-synod:
	@cargo build --release -p paxos_single_check
	@for mode in steps edges; do \
		scripts/watchdog.py --cap-mb 2000 --seconds 1800 -- \
			cargo run --release -q -p paxos_single_check -- "$$mode" \
			$(if $(THREADS),--threads=$(THREADS)) || exit 1; \
	done

.PHONY: check-synod-bug
check-synod-bug:
	@out=$$(cargo test --release -p ultrastate_codegen --test check_crate_fixtures_tests \
		check_crate_bug_control 2>&1); status=$$?; echo "$$out"; \
	[ $$status -eq 0 ] && echo "$$out" | grep -q '^test result: ok\. 3 passed'

.PHONY: conformance
conformance:
	@scripts/conformance-gate.py

.PHONY: count
count:
	@source scripts/count.sh

.PHONY: fix
fix:
	@source scripts/fix.sh

.PHONY: format
format:
	@source scripts/format.sh

.PHONY: update
update:
	@source scripts/update.sh

.PHONY: test
test:
	@source scripts/test.sh

.PHONY: fuzz
fuzz:
	@scripts/fuzz.sh
