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

## Interactive testing

Run the extension in a local PostgreSQL 19 development instance:

```console
cargo pgrx run pg19
```

This builds and installs the extension, starts the development instance, and
opens an interactive `psql` session where you can try SQL queries. If the
extension is not already enabled in the database, run `CREATE EXTENSION pg_uri_rs;`.
For an existing installation, explicitly apply the migration after installing
the new version's library and SQL files. For example:

```sql
ALTER EXTENSION pg_uri_rs UPDATE TO '0.3.0';
```

This requires an available migration path to version `0.3.0`.
Exit `psql` with `\q`.

## Extension migrations

Changes to SQL-visible objects must include versioned migration scripts in `sql/`
so existing installations can be upgraded with `ALTER EXTENSION ... UPDATE`.
For example, adding a function in 0.3.0 requires:

- `sql/pg_uri_rs--0.2.0--0.3.0.sql` to create it.
- `sql/pg_uri_rs--0.3.0--0.2.0.sql` to reverse the change when downgrade is supported.

pgrx generates fresh-install SQL, not incremental migrations. Compare generated
SQL from both versions and preserve function signatures, argument names, wrapper
symbols, and attributes. Do not use `CASCADE` to silently remove dependent user
objects. If a change cannot be safely reversed, document the downgrade limitation.

Test fresh installation and upgrade/downgrade/upgrade in a disposable database,
checking behavior and dependencies. Confirm migration files are included in the
built packages. SQL downgrade scripts do not roll back installed library binaries.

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
