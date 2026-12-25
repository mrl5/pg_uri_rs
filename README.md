# pg_uri_rs

This PostgreSQL extension provides the `uri` data type, compliant with [RFC
3986](https://datatracker.ietf.org/doc/html/rfc3986). Advantages over using
plain `text` for storing URIs include:
* URI syntax checking
* functions for extracting URI components
* human-friendly sorting

**All functions are [parallel safe](https://www.postgresql.org/docs/current/parallel-safety.html)**

## How to install?

Use prebuilt artifacts from [GitHub Releases](https://github.com/mrl5/pg_uri_rs/releases)
for standalone installations, or the CNPG container images below for Kubernetes.
Select the PostgreSQL major, Debian distribution (Trixie or Bookworm), and CPU
architecture (amd64 or arm64) matching your system.

### Debian packages

Download `<package>_<version>_<distro>_<arch>.deb` from the release assets.
For example, install the Trixie package for PostgreSQL 19 on amd64:

```console
sudo apt install ./postgresql-19-pg-uri-rs_VERSION_trixie_amd64.deb
```

Replace `VERSION` with the release version. Then connect to the intended database
with sufficient privileges and run:

```sql
CREATE EXTENSION pg_uri_rs;
```

### Precompiled artifact archives

Releases also include `<package>_<version>_<distro>_<arch>.tar.gz` archives
containing the precompiled `.so`, extension control and SQL files under `usr/`,
and `LICENSE`. Download the archive matching your PostgreSQL major, Debian
distribution, and CPU architecture, then extract it into a staging directory:

```console
mkdir -p pg-uri-artifacts
tar -xzf postgresql-19-pg-uri-rs_VERSION_trixie_amd64.tar.gz -C pg-uri-artifacts
```

Replace `VERSION` with the release version. Do not extract directly into `/`.
Use the target PostgreSQL installation's `pg_config --pkglibdir` and
`pg_config --sharedir` to locate its library and extension directories rather
than assuming Debian paths. Install the extracted `.so`, control, and SQL files
there, then run `CREATE EXTENSION pg_uri_rs` in the intended database.

Archives do not make binaries portable to arbitrary distributions; rebuild for
incompatible libc or library requirements. Manual installations are not tracked
by the host package manager.

### CloudNativePG ImageVolume extension

Images support Debian Trixie and Bookworm, PostgreSQL 18 and 19, and amd64/arm64.
Tags follow `<version>-<postgres-major>-<distro>`. Match the distribution and
PostgreSQL major to your operand image. The cluster also needs Kubernetes
ImageVolume support and a compatible CloudNativePG version; see the
[CNPG requirements](https://cloudnative-pg.io/docs/1.31/imagevolume_extensions/#requirements).

For example, replace `VERSION` below with a published extension version.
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
          reference: ghcr.io/mrl5/pg_uri_rs:VERSION-18-trixie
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
      version: "VERSION"
```

The image contains `/lib`, `/share/extension`, and `/licenses`. It is mounted
read-only by CNPG, not run as a PostgreSQL server. Builds smoke-test extension
creation and its SQL version against the matching CNPG image; full Kubernetes
E2E validation remains separate.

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

## Port of original `pguri` extension

`pg_uri_rs` extension is a port of [pguri](https://github.com/petere/pguri),
originally created by [Peter Eisentraut](https://peter.eisentraut.org/). The
objective is to keep the API compatibility with `pguri` and to extend it with
additional feature(s).

### Known regressions
Regressions are documented in [commit
56963b6](https://github.com/mrl5/pg_uri_rs/commit/56963b67a69c4e93675c610e4b7d60b312bc9c48),
most notable are:
* different error messages
```diff
-- error cases
 SELECT uri 'http://host:port/';
-ERROR:  invalid input syntax for type uri at or near "/"
-LINE 1: SELECT uri 'http://host:port/';
-                   ^
+ERROR:  invalid URI: http://host:port/ at character 12
```

* `uri_path_array` unification for empty path -- original `pguri` handles it
  differently depending if host is present or not (`http://foo.com` vs
  `http://foo.com/` vs `/`)
```diff
 uri_host_inet  | _null_
 uri_port       | _null_
 uri_path       | /
-uri_path_array | {""}
+uri_path_array | {}
 uri_query      | _null_
 uri_fragment   | _null_
 ```

* `uri_normalize` removes standard ports
```diff
 uri            | http://www.postgresql.org:80/
-uri_normalize  | http://www.postgresql.org:80/
+uri_normalize  | http://www.postgresql.org/
 uri_scheme     | http
 uri_userinfo   | _null_
 uri_host       | www.postgresql.org
 uri_host_inet  | _null_
 uri_port       | 80
 uri_path       | /
```
```diff
 uri            | http://host:
-uri_normalize  | http://host:
+uri_normalize  | http://host
 uri_scheme     | http
```

* `uri_normlaize` for IPv6 is normalized differently, also `uri_host` is
  wrapped with square brackets
```diff
 uri            | http://[1080::8:800:200C:417A]/foo
-uri_normalize  | http://[1080:0000:0000:0000:0008:0800:200c:417a]/foo
+uri_normalize  | http://[1080::8:800:200c:417a]/foo
 uri_scheme     | http
 uri_userinfo   | _null_
-uri_host       | 1080::8:800:200C:417A
+uri_host       | [1080::8:800:200C:417A]
 uri_host_inet  | 1080::8:800:200c:417a
```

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

By creating `pg_uri_rs` in rust we get couple benefits over original `pguri` like:
* no additional operating system dependencies
* memory safety from rustc
* by hooking into crates.io ecosystem we can easily extend features beyond
  original `pguri` ones  -- e.g. additional type for [WHATWG URL
  standard](https://url.spec.whatwg.org/)

## Why Apache-2.0 license?

Because of requirements specified in
[https://github.com/cnpg-extensions/postgres-extensions-containers#supported-extensions](https://github.com/cnpg-extensions/postgres-extensions-containers/blob/460c5fb3d8680b27cf6f35232195f9e93fe2e538/README.md#supported-extensions):
> For this grouping, CNCF-compatible means covered by Apache-2.0 or the CNCF
> license allowlist without project-specific exceptions.

... as well as in
[https://github.com/cncf/foundation/blob/main/policies-guidance/allowed-third-party-license-policy.md#cncf-allowlist-license-policy](https://github.com/cncf/foundation/blob/35a1370c153f425c3ad51e1504c589c295c8af7a/policies-guidance/allowed-third-party-license-policy.md#cncf-allowlist-license-policy)
> A third-party component under a non-Apache 2.0 license is deemed
> automatically approved by the Governing Board for inclusion in a CNCF
> codebase as an exception to the CNCF Intellectual Property Policy, if all of
> the following apply: (...)

## Supported PostgreSQL versions

As per https://cloudnative-pg.io/docs/1.31/imagevolume_extensions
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

## Usage
This module provides a data type `uri` that you can use like a normal
type.  For example:

```sql
CREATE TABLE links (
    id int PRIMARY KEY,
    link uri
);

INSERT INTO links VALUES (1, 'https://github.com/petere/pguri');
```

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
    `192.168.0.1`.  (For IPv6 addresses, the brackets are not included
    here.)  If there is no host, the return value is null.

- `uri_host_inet(uri) returns inet`

    If the host is a raw IP address, then this will return it as an
    `inet` datum.  Otherwise (not an IP address or no host at all),
    the return value is null.

- `uri_port(uri) returns integer`

    Extracts the port of a URI as an integer, for example `5432`.  If
    no port is specified, the return value is null.

- `uri_path(uri) returns text`

    Extracts the path component of a URI.  Logically, a URI always
    contains a path.  The return value can be an empty string but
    never null.

- `uri_path_array(uri) returns text[]`

    Returns the path component of a URI as an array, with the path
    split at the slash characters.  This is probably not as useful as
    the `uri_path` function, but it is provided here because the
    `uriparser` library exposes it.

- `uri_query(uri) returns text`

    Extracts the query part of a URI (roughly speaking, everything
    after the `?`).  If there is no query part, returns null.

- `uri_fragment(uri) returns text`

    Extracts the fragment part of a URI (roughly speaking, everything
    after the `#`).  If there is no fragment part, returns null.

Other functions:

- `uri_normalize(uri) returns uri`

    Performs syntax-based normalization of the URI.  This includes
    case normalization, percent-encoding normalization, and removing
    redundant `.` and `..` path segments.  See
    [RFC 3986 section 6.2.2](http://tools.ietf.org/html/rfc3986#section-6.2.2)
    for the full details.

    Note that this module (and similar modules in other programming
    languages) compares URIs for equality in their original form,
    without normalization.  If you want to consider distinct URIs
    without regard for mostly irrelevant syntax differences, pass them
    through this function.

- `uri_escape(text, space_to_plus boolean DEFAULT false, normalize_breaks boolean DEFAULT false) returns text`

    Percent-encodes all reserved characters from the text.  This can
    be useful for constructing URIs from strings.

    If `space_to_plus` is true, then spaces are replaced by plus
    signs.  If `normalize_breaks` is true, then line breaks are
    converted to CR LF pairs (and subsequently percent-encoded).  Note
    that these two conversions come from the HTML standard for
    encoding form data but are not part of the specification for URIs.

- `uri_unescape(text, plus_to_space boolean DEFAULT false, break_conversion boolean DEFAULT false) returns text`

    Decodes all percent-encodings in the text.

    If `plus_to_space` is true, then plus signs are converted to
    spaces.  If `break_conversion` is true, then CR LF pairs are
    converted to simple newlines (`\n`).
