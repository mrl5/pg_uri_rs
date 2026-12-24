# pg_uri_rs

This PostgreSQL extension provides the `uri` data type, compliant with [RFC
3986](https://datatracker.ietf.org/doc/html/rfc3986). Advantages over using
plain `text` for storing URIs include:
* URI syntax checking
* functions for extracting URI components
* human-friendly sorting

**All functions are [parallel safe](https://www.postgresql.org/docs/current/parallel-safety.html)**

## How to install?
Build with:
```console
docker build -f ./containers/build.Containerfile --target artifacts --output type=local,dest=./artifacts .
```
And then install `.deb` file. Example for PostgreSQL 19:
```console
sudo apt install ./postgresql-19-pg-uri-rs_*_amd64.deb
```

## Port of original `pguri` extension

`pg_uri_rs` extension is a port of [pguri](https://github.com/petere/pguri),
originally created by [Peter Eisentraut](https://peter.eisentraut.org/). The
objective is to keep the API compatibility with `pguri` and to extend it with
additional feature(s).

### Known regressions
Regressions are documented in commit 56963b67, most notable are:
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
