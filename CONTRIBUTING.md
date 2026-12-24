# How to contribute

1. Clone this repository (or fork it).
2. Create a new, short lived [feature
   branch](https://www.atlassian.com/git/tutorials/comparing-workflows/feature-branch-workflow)
3. Commit your changes.
4. Push your branch.
5. Open new pull request

## Commit messages and pull request titles

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)
for commit messages and pull request titles. PR titles are checked automatically.
Release notes are generated from Conventional Commit messages.

Examples:

```text
feat: add URI operator
fix(parser): reject invalid port
feat!: change URI normalization
```

## Dev Container

This repo provides you a [dev container](https://containers.dev/). Consider
using it to get Rust, the system dependencies, cargo-pgrx, and PostgreSQL 19.
The container definition is in `containers/dev.Containerfile`.

In VSCode, install the Dev Containers extension and run **Dev Containers:
Reopen in Container**. Run the development commands below from the repository
root inside the container.

## VSCode Extensions

If using VSCode these extensions are worth having:

1. [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers)
2. [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
3. [EditorConfig](https://marketplace.visualstudio.com/items?itemName=EditorConfig.EditorConfig)

## Tests

Run the Rust tests and PostgreSQL regression tests:

```console
make test
```

This runs `cargo test` followed by `cargo pgrx regress --resetdb`. The regression
test command resets its test database; do not point it at a database containing
data you need to keep.

To run the CI test commands without the explicit database reset:

```console
make test-ci
```

This runs `cargo test` followed by `cargo pgrx regress`, without `--resetdb`.

## Lint and formatting

Apply Clippy fixes and format the code:

```console
make lint
```

Run the CI checks without modifying source files:

```console
make lint-ci
```

The CI target treats Clippy warnings as errors and checks formatting.
