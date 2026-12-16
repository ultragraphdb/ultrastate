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
	@echo '    make ci-synod	The Synod example as each push runs it (ci.yml): its crates regenerated and'
	@echo '                     	compared, the bug control, alpha, step agreement on every pair, equal'
	@echo '                     	successor sets on the first 300,000 states, and the scripted runs.'
	@echo '    make check-synod	Builds the Synod check crate in release and runs step agreement and equal'
	@echo '                     	successor sets on every reachable state of the cluster (minutes);'
	@echo '                     	THREADS=<n> sets the threads, every core without it.'
	@echo '    make check-synod-bug	Generates the Synod priest with Buggy = TRUE into a scratch folder and'
	@echo '                     	holds it to the spec with Buggy = FALSE; fails unless step agreement'
	@echo '                     	and equal successor sets both fail within 20,000 states.'
	@echo '    make receipt-synod	Runs the bug control, then every check of the Synod receipt (tla-rs on the'
	@echo '                     	cluster spec, alpha, the obligations, step agreement, equal successor sets)'
	@echo '                     	and writes out/paxos_single.receipt.md if all pass; THREADS=<n> as above.'
	@echo '    make verify-receipt-synod	The same runs; fails unless the committed receipt agrees above "Run".'
	@echo '    make receipt-synod-larger	The same checks on crates generated with a third decree; writes'
	@echo '                     	out/paxos_single_larger.receipt.md if all pass.'
	@echo '    make verify-receipt-synod-larger	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make receipt-multi-paxos	The same checks on the Multi-Paxos crates; writes out/paxos_multi.receipt.md.'
	@echo '    make verify-receipt-multi-paxos	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make receipt-vsr	The same checks on the Viewstamped Replication crates; writes out/vsr.receipt.md.'
	@echo '    make verify-receipt-vsr	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make receipt-vsr-log	The same checks, without a bug control, on crates generated with a'
	@echo '                     	log of two entries; writes out/vsr_log.receipt.md.'
	@echo '    make verify-receipt-vsr-log	The same runs; fails unless that receipt agrees above "Run".'
	@echo '    make check-vsr-paper	Explores Viewstamped Replication with the recovery the paper publishes;'
	@echo '                     	fails unless a committed operation is lost.'
	@echo '    make check-vsr-views	Explores Viewstamped Replication over two view changes after a recovery.'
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

.PHONY: ci-synod
ci-synod: check-synod-bug
	@cargo build --release -p ultrastate_codegen --bin gen
	@ULTRASTATE_GENERATOR="$${CARGO_TARGET_DIR:-target}/release/gen" \
		scripts/check-generated.py examples/paxos/paxos_single
	@cargo build --release -p paxos_single_check
	@for mode in alpha obligation_steps steps "edges --max_states=300000"; do \
		scripts/watchdog.py --cap-mb 2000 --seconds 300 -- \
			cargo run --release -q -p paxos_single_check -- $$mode \
			$(if $(THREADS),--threads=$(THREADS)) || exit 1; \
	done
	@cargo test --release -p paxos_single_scripted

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

# The check binary of the bug control, which `check-synod-bug` builds.
SYNOD_CONTROL = $${CARGO_TARGET_DIR:-target}/tmp/check_crates_target/release/paxos_bug_check

.PHONY: receipt-synod
receipt-synod: check-synod-bug
	@cargo build --release -p paxos_single_check
	@scripts/watchdog.py --cap-mb 8000 --seconds 3600 -- \
		cargo run --release -q -p paxos_single_check -- receipt --control="$(SYNOD_CONTROL)" \
		$(if $(THREADS),--threads=$(THREADS)) $(if $(VERIFY),--verify)

.PHONY: verify-receipt-synod
verify-receipt-synod:
	@$(MAKE) --no-print-directory receipt-synod VERIFY=1

# The receipt of an example: $(call receipt,folder,name,flags).
define receipt
	@cargo build --release -p ultrastate_codegen --bin gen
	@ULTRASTATE_GENERATOR="$${CARGO_TARGET_DIR:-target}/release/gen" \
		scripts/example-receipt.py $(1) $(2) $(3) \
		$(if $(THREADS),--threads=$(THREADS)) $(if $(VERIFY),--verify)
endef

.PHONY: receipt-synod-larger
receipt-synod-larger:
	$(call receipt,examples/paxos/paxos_single,paxos_single_larger,--control=MCSynodClusterLargerBuggy.cfg --config=MCSynodClusterLarger.cfg --seconds=9000)

.PHONY: verify-receipt-synod-larger
verify-receipt-synod-larger:
	@$(MAKE) --no-print-directory receipt-synod-larger VERIFY=1

.PHONY: receipt-multi-paxos
receipt-multi-paxos:
	$(call receipt,examples/paxos/paxos_multi,paxos_multi,--control=MCParliamentClusterBuggy.cfg --seconds=9000)

.PHONY: verify-receipt-multi-paxos
verify-receipt-multi-paxos:
	@$(MAKE) --no-print-directory receipt-multi-paxos VERIFY=1

.PHONY: receipt-vsr
receipt-vsr:
	$(call receipt,examples/vsr,vsr,--control=MCVsrClusterBuggy.cfg --seconds=9000)

.PHONY: verify-receipt-vsr
verify-receipt-vsr:
	@$(MAKE) --no-print-directory receipt-vsr VERIFY=1

.PHONY: receipt-vsr-log
receipt-vsr-log:
	$(call receipt,examples/vsr,vsr_log,--config=MCVsrClusterLog.cfg)

.PHONY: verify-receipt-vsr-log
verify-receipt-vsr-log:
	@$(MAKE) --no-print-directory receipt-vsr-log VERIFY=1

# Every state of a further model of an example: $(call explore,folder,name,config,flags).
define explore
	@cargo build --release -p ultrastate_codegen --bin gen
	@ULTRASTATE_GENERATOR="$${CARGO_TARGET_DIR:-target}/release/gen" \
		scripts/example-explore.py $(1) $(2) $(3) $(4) $(if $(THREADS),--threads=$(THREADS))
endef

.PHONY: check-vsr-paper
check-vsr-paper:
	$(call explore,examples/vsr,vsr_paper,MCVsrClusterPaper.cfg,--violates=CommittedSurvives)

.PHONY: check-vsr-views
check-vsr-views:
	$(call explore,examples/vsr,vsr_views,MCVsrClusterViews.cfg)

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
