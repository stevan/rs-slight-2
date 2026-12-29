# make test     the unit tests, the golden tests (t/run.sh), then the
#               mechanical checks (t/checks.py)
# make unit     cargo's tests, and clippy with every warning an error
# make golden   the golden tests alone; JOBS=n runs n at once
# make stress   the golden tests, collecting every 64 steps (D6)
# make oracle   write each .expected from the first rs-slight (D2)
# make checks   the mechanical checks alone
# make models   rerun every model and write its files (never patch them)
# make commits  every commit since origin/main that touches the
#               implementation names a decision or a plan step
# make hooks    install the commit-msg hook that checks that as you commit
# make decisions  build/decisions.html, a browser of the decision log
# make index    docs/INDEX.md, a line per decision and step, for when the
#               documents are too long to read
# make workbench-update  the shared files, workbench/, from the workbench
# make clean    remove build/

test: unit golden checks

unit:
	@cargo test -q --release
	@cargo clippy -q --release --all-targets -- -D warnings

golden:
	@cargo build -q --release
	@./t/run.sh

stress:
	@cargo build -q --release
	@SLIGHT_GC_STRESS=64 ./t/run.sh

oracle: build/oracle/slight
	@python3 t/checks.py oracle --write

build/oracle/slight:
	@./t/oracle.sh

checks: build/oracle/slight
	@python3 t/checks.py

models:
	@python3 t/checks.py models --write

commits:
	@python3 t/checks.py commits

# The path is asked of git, since in a worktree .git is a file, and this
# project may be a directory of a larger repository.
hooks:
	@dir=$$(git rev-parse --git-path hooks) && mkdir -p "$$dir" && \
	printf '#!/bin/sh\nexec python3 "%st/checks.py" commit-msg "$$1" --staged\n' "$$(git rev-parse --show-prefix)" > "$$dir/commit-msg" && \
	chmod +x "$$dir/commit-msg" && echo "installed $$dir/commit-msg"

DEC = workbench/tools/decisions
# The project's other documents, those worth reading beside the log first.
DOCS = $(filter-out docs/DECISIONS.md docs/INDEX.md,$(wildcard docs/LANGUAGE.md docs/DESIGN.md docs/PLAN.md) $(filter-out docs/LANGUAGE.md docs/DESIGN.md docs/PLAN.md,$(wildcard docs/*.md)))
decisions:
	@mkdir -p build
	@python3 $(DEC)/extract.py docs/DECISIONS.md -o build/decisions.json $(foreach f,$(DOCS),--doc $(f))
	@python3 $(DEC)/page.py build/decisions.json -o build/decisions.html --name $(notdir $(CURDIR))

index:
	@python3 workbench/tools/index.py

workbench-update:
	@python3 workbench/tools/sync.py update

clean:
	rm -rf build target

.PHONY: test unit golden stress oracle checks models commits hooks decisions index workbench-update clean
