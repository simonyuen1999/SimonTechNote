SHELL := /bin/sh
CARGO ?= cargo

.PHONY: help build build-apps run run-clock run-notes test fmt check clean

help:
	@printf 'Rust Glass workspace\n\n'
	@printf '  make build       Build the launcher and all workspace apps (release)\n'
	@printf '  make build-apps  Build only glass-clock and glass-notes\n'
	@printf '  make run         Run the launcher\n'
	@printf '  make run-clock   Run Glass Clock\n'
	@printf '  make run-notes   Run Glass Notes\n'
	@printf '  make test        Run all workspace tests\n'
	@printf '  make fmt         Format all Rust sources\n'
	@printf '  make check       Check formatting and run clippy\n'
	@printf '  make clean       Remove build artifacts\n'

build:
	$(CARGO) build --release --workspace

build-apps:
	$(CARGO) build --release -p glass-clock -p glass-notes

run: build
	$(CARGO) run --release -p rust-glass-launcher

run-clock:
	$(CARGO) run --release -p glass-clock

run-notes:
	$(CARGO) run --release -p glass-notes

test:
	$(CARGO) test --workspace

fmt:
	$(CARGO) fmt --all

check:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings

clean:
	$(CARGO) clean
