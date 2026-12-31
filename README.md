# pg_uri_rs

[![GitHub]][🐙] [![PGXN]][⚙️] [![CNPG]][🐳] [![PostgreSQL]][🐘]

This PostgreSQL extension provides the `uri` data type, compliant with [RFC
3986](https://datatracker.ietf.org/doc/html/rfc3986). Advantages over using
plain `text` for storing URIs include:
* URI syntax checking
* functions for extracting URI components
* human-friendly sorting

> [!TIP]
> **All functions are [parallel safe](https://www.postgresql.org/docs/current/parallel-safety.html).**

## Port of original `pguri` extension

`pg_uri_rs` extension is a port of [pguri](https://github.com/petere/pguri),
originally created by [Peter Eisentraut](https://peter.eisentraut.org/). The
objective is to keep the API compatibility with `pguri` and to extend it with
additional feature(s).

### Why not pguri?

Original [pguri](https://github.com/petere/pguri) depends on
[uriparser](https://uriparser.github.io/) library, which needs to be
separately installed (and upgraded) on the operating system.

`uriparser` seems to have on-going security and maintenance issues. Check
[uriparser
changelog](https://github.com/uriparser/uriparser/blob/uriparser-1.0.3/ChangeLog)
and [uriparser known, non-public security
issues](https://github.com/uriparser/uriparser/issues/348) for more details,
like:
> uriparser has UNFIXED BUGS and UNFIXED SECURITY ISSUES!

> I do not have much time, if any, to give to uriparser these days. If you want
> to sponsor me working near-fulltime on uriparser maintenance starting
> February 2027, please reach out. Thank you!

By creating `pg_uri_rs` in Rust we get couple benefits over original `pguri` like:
* no additional operating system dependencies
* memory safety from rustc
* by hooking into crates.io ecosystem we can easily extend features beyond
  original `pguri` ones

## Usage
This module provides a data type `uri` that you can use like a normal
type. For example:

```sql
CREATE TABLE links (
    id int PRIMARY KEY,
    link uri
);

INSERT INTO links VALUES (1, 'https://github.com/mrl5/pg_uri_rs');
```

Invalid URI syntax is rejected on input. For example, `uri 'http://host:port/'`
raises `invalid URI: http://host:port/ at character 12`. Error wording differs
from the original `pguri` extension.

A number of functions are provided to extract parts of a URI:

- `uri_scheme(uri) returns text`

    Extracts the scheme of a URI, for example `http` or `ftp` or
    `mailto`.

- `uri_userinfo(uri) returns text`

    Extracts the user info part of a URI.  This is normally a user
    name, but could also be of the form `username:password`.  If the
    URI does not contain a user info part, then this will return null.

- `uri_host(uri) returns text`

    Extracts the host of a URI, for example `www.example.com` or
    `192.168.0.1`. IPv6 addresses retain their square brackets, for example
    `[1080::8:800:200C:417A]`. If there is no host, the return value is null.
    Use `uri_host_inet` for an IP address as PostgreSQL `inet`.

- `uri_host_inet(uri) returns inet`

    If the host is a raw IP address, then this will return it as an
    `inet` datum.  Otherwise (not an IP address or no host at all),
    the return value is null.

- `uri_port(uri) returns integer`

    Extracts the port of a URI as an integer, for example `5432`. Returns null
    if the port is absent, empty, or exceeds the PostgreSQL `integer` maximum
    (`2147483647`). Use `uri_port_text` to retrieve port text without integer
    conversion.

- `uri_port_text(uri) returns text`

    Extracts the original port text without integer conversion, preserving
    leading zeros. Returns null if no port is specified, or an empty string
    for an explicit empty port (`http://host:`).

    **Use `uri_port_text` instead of `uri_port` when port text can exceed the
    `integer` range: `uri_port` returns null on overflow, while `uri_port_text`
    preserves the value.**

    ```sql
    SELECT uri_port('http://host:2147483648/'::uri);
    -- NULL (integer overflow)
    SELECT uri_port_text('http://host:2147483648/'::uri);
    -- 2147483648
    SELECT uri_port_text('http://host:05432/'::uri);
    -- 05432
    ```

- `uri_path(uri) returns text`

    Extracts the path component of a URI.  Logically, a URI always
    contains a path.  The return value can be an empty string but
    never null.

- `uri_path_array(uri) returns text[]`

    Splits the path at slash characters, omitting the initial empty component
    for a leading slash. An empty path or `/` returns an empty array `{}`:
    `http://foo.com`, `http://foo.com/`, and `/` all return `{}`.
    Other empty components are preserved; `/a//b/` returns `{a,"",b,""}`.

- `uri_query(uri) returns text`

    Extracts the query part of a URI (roughly speaking, everything
    after the `?`).  If there is no query part, returns null.

- `uri_query_json(uri, multi_value boolean DEFAULT false) returns jsonb`

    Parses the query as `&`-separated parameters, splitting each parameter at its
    first `=`. Keys and values are percent-decoded; `+` remains a literal plus.
    By default, each key maps to its last value as a string. With
    `multi_value => true`, each key maps to an array of strings in encounter
    order, even when it occurs only once. Both bare keys (`?key`) and explicit
    empty values (`?key=`) become empty strings.

    Empty parameters between separators are ignored. An absent query returns
    SQL null; an empty query returns `{}`. Invalid UTF-8 after decoding raises
    an error.

    ```sql
    SELECT uri_query_json('https://example.com/?a=1&a=2&flag&empty='::uri);
    -- {"a": "2", "flag": "", "empty": ""}

    SELECT uri_query_json('https://example.com/?a=1&a=2&flag&empty='::uri, multi_value => true);
    -- {"a": ["1", "2"], "flag": [""], "empty": [""]}
    ```

- `uri_fragment(uri) returns text`

    Extracts the fragment part of a URI (roughly speaking, everything
    after the `#`).  If there is no fragment part, returns null.

Other functions:

- `uri_normalize(uri) returns uri`

    Performs syntax-based normalization, including case and percent-encoding
    normalization and removal of redundant `.` and `..` path segments, as
    described in [RFC 3986 section 6.2.2](https://tools.ietf.org/html/rfc3986#section-6.2.2).
    Also removes default ports and empty port delimiters and normalizes IPv6
    addresses to compressed lowercase form. For example:

    ```sql
    SELECT uri_normalize('http://www.postgresql.org:80/'::uri);
    -- http://www.postgresql.org/
    SELECT uri_normalize('http://host:'::uri);
    -- http://host
    SELECT uri_normalize('http://[1080::8:800:200C:417A]/foo'::uri);
    -- http://[1080::8:800:200c:417a]/foo
    ```

    Note that this module (and similar modules in other programming
    languages) compares URIs for equality in their original form,
    without normalization.  If you want to consider distinct URIs
    without regard for mostly irrelevant syntax differences, pass them
    through this function.

- `uri_escape(text, space_to_plus boolean DEFAULT false, normalize_breaks boolean DEFAULT false) returns text`

    Percent-encodes the text, preserving [RFC 3986 unreserved
    characters](https://www.rfc-editor.org/info/rfc3986/#section-2.3). This can
    be useful for constructing URI components from strings.

    If `space_to_plus => true`, then spaces are replaced by plus signs.  If
    `normalize_breaks => true`, then line breaks are converted to CR LF pairs
    (and subsequently percent-encoded).  Note that these two conversions come
    from the HTML standard for encoding form data but are not part of the
    specification for URIs.

- `uri_unescape(text, plus_to_space boolean DEFAULT false, break_conversion boolean DEFAULT false) returns text`

    Decodes all percent-encodings in the text.

    If `plus_to_space` is true, literal plus signs in the input are converted
    to spaces before percent-decoding. Encoded plus signs (`%2B` or `%2b`)
    remain plus signs: `a+%2Bb` decodes to `a +b`. With the default `false`,
    literal plus signs remain unchanged.

    Line-break conversion matches pguri:

    | Input | `break_conversion = false` (default) | `true` |
    | --- | --- | --- |
    | Encoded CR (`%0D`) | LF | CRLF |
    | Encoded LF (`%0A`) | LF | CRLF |
    | Encoded CRLF (`%0D%0A`) | LF | CRLF |
    | Literal CR, LF, or CRLF | Unchanged | Unchanged |

    Invalid decoded UTF-8 or decoded NUL bytes raise an error with SQLSTATE
    `22021`. PostgreSQL `text` cannot contain NUL bytes; `%00` is rejected,
    while `%2500` decodes once to the literal text `%00`.

## How to install?

* for standalone installations use prebuilt `.deb` artifacts from [GitHub
  Releases](https://github.com/mrl5/pg_uri_rs/releases)
* for [CloudNativePG](https://cloudnative-pg.github.io/) cluster running in
  Kubernetes use [CNPG Image Volume
  Extension](https://cloudnative-pg.io/documentation/current/imagevolume_extensions)
  available at
  [GHCR](https://github.com/mrl5/pg_uri_rs/pkgs/container/pg_uri_rs)

Make sure to select the PostgreSQL major version, Debian distribution (Trixie
or Bookworm), and CPU architecture (amd64 or arm64) matching your system.

### Debian packages

Download `<package>_<version>_<distro>_<arch>.deb` from the release assets.
For example, install the Trixie package for PostgreSQL 19 on amd64:

```console
sudo apt install ./postgresql-19-pg-uri-rs_2.0.0_trixie_amd64.deb
```

Connect to the intended database with sufficient privileges and run:

```sql
CREATE EXTENSION pg_uri_rs;
```

### CloudNativePG ImageVolume extension

[Images](https://github.com/mrl5/pg_uri_rs/pkgs/container/pg_uri_rs) support
Debian Trixie and Bookworm, PostgreSQL 18 and 19, and amd64/arm64. Tags follow
`<version>-<postgres-major>-<distro>`. Match the distribution and PostgreSQL
major to your operand image. The cluster also needs Kubernetes ImageVolume
support and a compatible CloudNativePG version; see the [CNPG
requirements](https://cloudnative-pg.io/documentation/current/imagevolume_extensions/#requirements).

The following example uses extension version `2.0.0`.
For Bookworm, replace `trixie` with `bookworm` in both image references:

```yaml
apiVersion: postgresql.cnpg.io/v1
kind: Cluster
metadata:
  name: uri-cluster
spec:
  instances: 1
  imageName: ghcr.io/cloudnative-pg/postgresql:18-minimal-trixie
  storage:
    size: 1Gi
  postgresql:
    extensions:
      - name: pg-uri-rs
        image:
          reference: ghcr.io/mrl5/pg_uri_rs:2.0.0-18-trixie
```

Enable the extension in a database owned by an existing role:

```yaml
apiVersion: postgresql.cnpg.io/v1
kind: Database
metadata:
  name: uri-app
spec:
  name: app
  owner: app
  cluster:
    name: uri-cluster
  extensions:
    - name: pg_uri_rs
      version: "2.0.0"
```

The image contains `/lib`, `/share/extension`, and `/licenses`. It is mounted
read-only by CNPG, not run as a PostgreSQL server.

### Upgrading an existing installation

Before upgrading between major versions (e.g. from `1.0.1` to `2.0.0`) make
sure to check [docs/upgrading.md](./docs/upgrading.md). In all cases it's
always worth checking [release
notes](https://github.com/mrl5/pg_uri_rs/releases).

After installing the new package, update the extension in each database:

```sql
ALTER EXTENSION pg_uri_rs UPDATE;
```

For CNPG-managed installations, update the extension image reference in the
`Cluster` and the extension `version` in the `Database` resource to matching
versions. CNPG applies the extension update.

## Building from source

Use Docker and the supplied Makefile target to build for your Debian distribution:

```console
make release DISTRO=trixie
# Or: make release DISTRO=bookworm
```

This uses `containers/build.Containerfile` to compile for PostgreSQL 18 and 19.
The build exports `.deb` packages and unpacked extension files under
`artifacts/<distro>/<arch>/pg<major>/`:

```text
artifacts/<distro>/<arch>/pg<major>/
├── postgresql-<major>-pg-uri-rs_<version>_<arch>.deb
└── usr/
    ├── lib/postgresql/<major>/lib/pg_uri_rs.so
    └── share/postgresql/<major>/extension/
        ├── pg_uri_rs.control
        └── pg_uri_rs--<version>.sql
```

For example, install a local Trixie build for PostgreSQL 19:

```console
sudo apt install ./artifacts/trixie/amd64/pg19/*.deb
```

For other distributions, adapt the builder's base image and dependencies, then
rebuild and test against the target PostgreSQL installation.

## Supported PostgreSQL versions

As per https://cloudnative-pg.io/documentation/current/imagevolume_extensions/
> PostgreSQL 18 or later: Required for `extension_control_path` support.

Officially supported versions are:
* 18
* 19

But you can try to build the extension for older versions as well by changing
`Cargo.toml` like this:
```diff
--- a/Cargo.toml
+++ b/Cargo.toml
@@ -8,6 +8,7 @@ crate-type = ["cdylib"]

 [features]
 default = ["pg19"]
+pg17 = ["pgrx/pg17", "pgrx-tests/pg17" ]
 pg18 = ["pgrx/pg18", "pgrx-tests/pg18" ]
 pg19 = ["pgrx/pg19", "pgrx-tests/pg19" ]
 pg_test = []
```

and extending
[containers/build.Containerfile](./containers/build.Containerfile)
accordingly.

## Parallel safety

These functions work on their inputs without changing the database, accessing
external services, or relying on state available only to the query leader.
The table explains why each can run in a parallel worker.

> [!IMPORTANT]
> Dependencies and pgrx conversions are **ASSUMED** to be safe too. Those paths
> and actual worker execution have not been tested as part of this review.

| Function | Classification | Rationale |
| --- | --- | --- |
| `uri_normalize` | SAFE | Transforms the supplied URI through `fluent_uri`; no explicit database access, external resources, or shared mutation. |
| `uri_scheme` | SAFE | Reads the input scheme and allocates an output string locally. |
| `uri_userinfo` | SAFE | Extracts userinfo from the input without session-dependent operations. |
| `uri_host` | SAFE | Extracts the input host without DNS lookups or network access. |
| `uri_host_inet` | SAFE | Recognizes a literal IP address locally and converts it to PostgreSQL `inet`. |
| `uri_port` | SAFE | Parses an input substring as an integer; overflow returns NULL without accessing external state. |
| `uri_port_text` | SAFE | Copies the optional port substring into a local string without integer conversion or external state. |
| `uri_path` | SAFE | Copies the input path into a local string. |
| `uri_path_array` | SAFE | Splits the input path using local allocations and no shared state. |
| `uri_query` | SAFE | Copies the optional query substring. |
| `uri_query_json(uri, multi_value boolean DEFAULT false)` | SAFE | Percent-decodes query parameters into a local JSON object. Both last-value mode (`false`) and array mode (`true`) use local allocations, then convert the result to JSONB without table access or session-dependent state. Invalid UTF-8 raises a SQL error, which is permitted in workers. |
| `uri_fragment` | SAFE | Copies the optional fragment substring. |
| `uri_escape` | SAFE | Normalizes line breaks, percent-encodes, and replaces characters using local strings. |
| `uri_unescape` | SAFE | Decodes and transforms local strings; SQL error reporting introduces no prohibited operation. |
| URI input implementation | SAFE | Parses supplied bytes and constructs a local value; invalid input raises a SQL error. |
| URI output implementation | SAFE | Appends stored URI text to the supplied PostgreSQL buffer without cross-worker state. |

For more information check https://www.postgresql.org/docs/current/parallel-safety.html

## Compatibility differences from `pguri`
Differences are documented in
[docs/pguri_compat_regressions.md](./docs/pguri_compat_regressions.md).

## Why Apache-2.0 license?

Because of requirements specified in
[https://github.com/cloudnative-pg/postgres-extensions-containers/blob/main/README.md#extension-requirements](https://github.com/cloudnative-pg/postgres-extensions-containers/blob/f111f59c3d57fe2c14eb03e9374da0f38f88c61b/README.md#extension-requirements):
> Every component in an extension image must be covered by a license on the
> CNCF Allowlist License Policy, which includes Apache-2.0, MIT, and the
> PostgreSQL License.

... as well as in
[https://github.com/cncf/foundation/blob/main/policies-guidance/allowed-third-party-license-policy.md#cncf-allowlist-license-policy](https://github.com/cncf/foundation/blob/35a1370c153f425c3ad51e1504c589c295c8af7a/policies-guidance/allowed-third-party-license-policy.md#cncf-allowlist-license-policy)
> A third-party component under a non-Apache 2.0 license is deemed
> automatically approved by the Governing Board for inclusion in a CNCF
> codebase as an exception to the CNCF Intellectual Property Policy, if all of
> the following apply: (...)


  [GitHub]:     https://img.shields.io/github/v/release/mrl5/pg_uri_rs?label=%F0%9F%90%99%20GitHub&color=44cc11
  [🐙]:         https://github.com/mrl5/pg_uri_rs/releases "Latest release on GitHub"
  [PGXN]:       https://badge.fury.io/pg/pg_uri_rs.svg
  [⚙️]:          https://pgxn.org/dist/pg_uri_rs "Latest version on PGXN"
  [CNPG]:       https://img.shields.io/github/v/release/mrl5/pg_uri_rs?label=%F0%9F%90%B3%20CNPG&color=44cc11
  [🐳]:         https://github.com/mrl5/pg_uri_rs/pkgs/container/pg_uri_rs "Latest CNPG Image Volume Extension release"
  [PostgreSQL]: https://img.shields.io/badge/%F0%9F%90%98%20postgresql-18+-blue.svg
  [🐘]:         https://github.com/mrl5/pg_uri_rs#supported-postgresql-versions "Supported PostgreSQL versions"
