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

test-ci:
	cargo test
	cargo pgrx regress
.PHONY: test-ci

lint:
	cargo clippy --fix --allow-staged --allow-dirty
	cargo fmt --all
.PHONY: lint

lint-ci:
	cargo clippy -- -D warnings
	cargo fmt --all -- --check
.PHONY: lint-ci

DISTRO ?= trixie

release:
	docker build -f ./containers/build.Containerfile --build-arg DISTRO=$(DISTRO) --target artifacts --output type=local,dest=./artifacts/$(DISTRO) .
.PHONY: release
