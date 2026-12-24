SHELL := bash
.ONESHELL:
	.SHELLFLAGS := -eu -o pipefail -c
.DELETE_ON_ERROR:
	MAKEFLAGS += --warn-undefined-variables
	MAKEFLAGS += --no-builtin-rules

test:
	cargo test
	cargo pgrx regress --resetdb
.PHONY: test

lint:
	cargo clippy --fix --allow-staged --allow-dirty
	cargo fmt --all
.PHONY: lint

lint-ci:
	cargo clippy -- -D warnings
	cargo fmt --all -- --check
.PHONY: lint-ci

release:
	docker build -f ./containers/build.Containerfile --target artifacts --output type=local,dest=./artifacts .
.PHONY: release
