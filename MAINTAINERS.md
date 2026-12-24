# Maintainer guide

## Creating a new release

### Prepare the release commit

1. Update `[package].version` in `Cargo.toml` to the intended release version.
   Use a new version for each release; do not reuse an existing release tag.
2. Refresh `Cargo.lock` to reflect the package version change, and review the diff.
3. Run `make lint-ci` and `make test` in the development container.
4. Commit the version change and any other release changes through the normal
   pull request process. Merge them before tagging.
5. Check out the intended release commit and ensure the working tree is clean.
   Confirm that the version in the committed `Cargo.toml` matches your local file.

### Create and push the tag

Run from the repository root with Bash, Git, and Python 3.11 or newer:

```console
bash scripts/release.sh
```

The script reads `[package].version` from `Cargo.toml` using
`scripts/package_version.py`, displays the current commit, creates an annotated
`v<version>` tag on that commit, and pushes the tag to `origin`.
For example, version `0.1.0` produces tag `v0.1.0`.

**The script pushes immediately, without a confirmation prompt.** It does not
check for uncommitted changes, commit files, or update the version for you.
You need permission to create tags matching the repository's `v*` ruleset.

### Review the workflow and draft

A new `v*` tag push triggers `.github/workflows/ci.yml`:

1. Verify that the tag exactly matches `v` plus the `Cargo.toml` package version.
   A mismatch fails CI and prevents the release build.
2. Run lint checks and tests using `containers/dev.Containerfile`.
3. Call `.github/workflows/release.yml` to build packages using
   `containers/build.Containerfile` on native amd64 and arm64 runners.
4. Create a **draft prerelease** containing the `.deb` files for both
   architectures. Asset names include the package name, version, and architecture.

Check the Actions run, then inspect the draft on the repository's Releases page.
Confirm that the expected PostgreSQL packages exist for both architectures.
The workflow does not publish the draft automatically.

When ready, add release notes and publish the draft, keeping **pre-release**
enabled. Do not promote it to a stable release.

If repository release immutability is enabled, publishing locks the release's
assets and associated tag. Draft assets remain editable until publication.

### Failed runs

Re-run failed jobs only when no source changes are needed. If a fix requires a
new commit, prepare a new package version and tag; do not move an existing tag.
Release creation fails if a release already exists for the tag; it does not
overwrite existing release assets.
