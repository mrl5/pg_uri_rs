# Maintainers

| Maintainer | Responsibilities |
| --- | --- |
| [@mrl5](https://github.com/mrl5) | Reviews, releases, vulnerability management and project direction |

For general questions, use GitHub issues. For security reports, follow
[SECURITY.md](SECURITY.md).

## Running CI on pull requests

Pull request checks run on demand when the `run-ci` label is applied.

1. Create the `run-ci` repository label if it does not already exist.
2. Review the pull request before triggering execution of its code.
3. Apply `run-ci` to the pull request, then monitor the CI run in Actions.

The workflow checks the pull request's merge commit, running lint checks and
tests in the development container. It skips tag-version verification and does
not build or create a release. Fork pull requests may also require GitHub Actions
approval before execution.

Opening a pull request or pushing new commits does not automatically run CI.
To request another run, including after new commits, remove and reapply `run-ci`.
Leaving the label attached does not trigger checks for later commits.

## Creating a new release

### Release signatures

Release tags must have valid GPG signatures; target commits do not require
separate signatures. Configure local Git signing before releasing. CI imports
approved ASCII-armored public keys from the repository Actions variable
`GPG_PUBLIC_KEYS` into an isolated keyring; missing keys or failed tag verification
block release builds. Never upload private keys.

### Prepare the release commit

1. Update `[package].version` in `Cargo.toml` to the intended release version.
   Use a new version for each release; do not reuse an existing release tag.
   Release notes are generated in CI from Conventional Commits; no local
   changelog generation is required.
2. Refresh `Cargo.lock` to reflect the package version change, and review the diff.
3. Check SQL-visible changes for required `sql/pg_uri_rs--<old>--<new>.sql`
   upgrade scripts and reverse scripts where safe. Compare declarations against
   pgrx-generated installation SQL, verify package inclusion, and test fresh
   installation plus upgrade/downgrade/upgrade in a disposable database. See
   [extension migration guidance](CONTRIBUTING.md#extension-migrations).
4. Run `make lint-ci` and `make test` in the development container.
5. Commit the version change and any other release changes through the normal
   pull request process. Merge them before tagging.
6. Check out the intended release commit and ensure the working tree is clean.
   Confirm that the version in the committed `Cargo.toml` matches your local file.

### Create and push the tag

Run from the repository root with Bash, Git, and Python 3.11 or newer:

```console
bash scripts/release.sh
```

The script reads `[package].version` from `Cargo.toml` using
`scripts/package_version.py`, displays the current commit, creates
a GPG-signed annotated `v<version>` tag, verifies it using
`scripts/verify-release.sh`, and pushes the tag to `origin`.
Local verification uses your GPG keyring. If tag verification fails after
creation, the local tag remains; nothing is pushed.
For example, version `0.2.0` produces tag `v0.2.0`.

**The script pushes immediately, without a confirmation prompt.** It does not
check for uncommitted changes, commit files, or update the version for you.
You need permission to create tags matching the repository's `v*` ruleset.

### Review the workflow and draft

A new `v*` tag push triggers `.github/workflows/ci.yml`:

1. Verify the GPG signature on the tag, then verify that the tag
   exactly matches `v` plus the `Cargo.toml` package version. A failed check
   prevents the release build. PR label runs skip these release-only checks.
2. Run lint checks and tests using `containers/dev.Containerfile`.
3. Call `.github/workflows/release.yml` to build packages using
   `containers/build.Containerfile` on native amd64 and arm64 runners, compiling
   separately for Debian Trixie and Bookworm.
4. Generate release notes from Conventional Commits for the current tag using
   git-cliff and `cliff.toml`, then create a **draft prerelease** containing the
   notes, `.deb` files, and `.tar.gz` archives for both architectures. Asset names
   include the package name, version, distribution, and architecture:
   `<package>_<version>_<distro>_<arch>.{deb,tar.gz}`. Archives contain the unpacked
   `usr/` tree and `LICENSE`, not the Debian package.

Check the Actions run, then inspect the draft on the repository's Releases page.
Confirm that all eight packages and eight matching archives exist: PostgreSQL
18/19 × Trixie/Bookworm × amd64/arm64. Both asset types have checksums in build logs.
The workflow does not publish the draft automatically.

When ready, review the generated release notes and publish the draft, keeping **pre-release**
enabled. Do not promote it to a stable release.

If repository release immutability is enabled, publishing locks the release's
assets and associated tag. Draft assets remain editable until publication.

### CNPG extension images

Manually publishing a release triggers `.github/workflows/cnpg.yml`. It
verifies the signed tag, downloads the released amd64/arm64 `.deb` assets, and
packages them against matching CNPG Trixie or Bookworm images. No Rust rebuild
is performed. ImageVolume-layout smoke tests must pass before multi-architecture
images are pushed to GHCR with tags `<version>-<postgres-major>-<distro>` for
PostgreSQL 18/19 and both distributions.

Publication via `GITHUB_TOKEN` does not normally trigger another workflow;
publish manually. Confirm the image workflow succeeds after publishing: release
publication and [registry
publication](https://github.com/mrl5/pg_uri_rs/pkgs/container/pg_uri_rs) are
separate, and registry tags are not protected by GitHub release immutability.
Full CNPG/Kubernetes E2E tests and dependency-license review are required
before claiming production readiness or official catalog inclusion.

### Failed runs

Re-run failed jobs only when no source changes are needed. If a fix requires a
new commit, prepare a new package version and tag; do not move an existing tag.
Release creation fails if a release already exists for the tag; it does not
overwrite existing release assets.
