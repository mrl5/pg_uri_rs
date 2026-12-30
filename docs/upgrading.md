# Breaking changes

## Rollback and SQL downgrades

SQL-only downgrades are not a supported rollback procedure. Historical reverse
scripts may still be shipped. Their presence does not restore an old binary or
make downgrade safe.

## Upgrading to version >=2.0.0

### URI ordering and B-tree indexes

Version 2.0.0 changes URI comparison from the order used by versions 0.1.0 through
1.0.1. Existing B-tree indexes using the old URI ordering are incompatible with
the new comparator. This includes URI keys in multicolumn, expression, and
constraint-backed indexes, not just simple indexes on URI columns.

**If you are upgrading from older versions, stop traffic before deploying the
new library. Rebuild affected B-tree indexes with the new library before
resuming queries.** Use PostgreSQL `REINDEX` for the identified indexes, or a
broader maintenance rebuild such as `REINDEX DATABASE` when appropriate.
Rehearse the chosen procedure and account for locks and disk space. Do not use
continued traffic plus a concurrent rebuild as a substitute for the maintenance
boundary.

### `uri_unescape` changes behavior for line-break conversion
This can be considered an edge case, but worth documenting:

   | Input | Before `break_conversion => false` (default) | since v2.0.0 `break_conversion => false` (default) |
   |---|---|---|
   | Encoded CR: `%0D` | LF | LF |
   | Encoded LF: `%0A` | LF | LF |
   | Encoded CRLF: `%0D%0A` | LF | LF |
   | Literal CR | LF | CR |
   | Literal LF | LF | LF |
   | Literal CRLF | LF | CRLF |

   | Input | Before `break_conversion => true` | since v2.0.0 `break_conversion => true` |
   |---|---|---|
   | Encoded CR: `%0D` | CR | CRLF |
   | Encoded LF: `%0A` | LF | CRLF |
   | Encoded CRLF: `%0D%0A` | CRLF | CRLF |
   | Literal CR | CR | CR |
   | Literal LF | LF | LF |
   | Literal CRLF | CRLF | CRLF |

## Upgrading to version >=1.0.0

`ALTER EXTENSION pg_uri_rs UPDATE` drops `uri_query_json` function before
creating re-creating new one with extended signature. Upgrade fails if views,
generated columns, or other objects depend on old function. Explicitly remove
and recreate dependent objects as part of migration; generated columns may
require recomputation.

### `uri_query_json` function signature changed:
```diff
- uri_query_json("uri" uri)
+ uri_query_json("uri" uri, "multi_value" bool DEFAULT false)
```

### `uri_query_json` function behavior changed
- **duplicate parameters:** default output keeps only the last value.
  `?a=1&a=2` now returns `{"a":"2"}` instead of `{"a":["1","2"]}`

- **bare parameters:** `?key` now produces an empty string instead of JSON null
  -- the same as for `?key=`

- **multi-value mode:** pass `multi_value => true` to always receive arrays,
  including single occurrences. `?a=1` returns `{"a":["1"]}`
