# pg_uri_rs

This PostgreSQL extension provides an `uri` data type. Advantages over using
plain `text` for storing URIs include:
* URI syntax checking
* functions for extracting URI components
* human-friendly sorting

## Port of original `pguri` extension

`pg_uri_rs` extension is a port of [pguri](https://github.com/petere/pguri),
originally created by [Peter Eisentraut](https://peter.eisentraut.org/). The
objective is to keep the API compatibility with pguri and to extend it with
additional feature(s).

## Why not pguri?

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
  original `pguri` ones  -- e.g. separate `url` type for [WHATWG URL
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
