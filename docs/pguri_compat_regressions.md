# Known compatibility differences from `pguri`

## Upstream regression tests diff
These differences are observed in the regression suite from pguri revision
https://github.com/petere/pguri/blob/a9cf856ca0c457b317e79327360fc86870298c58/test/sql/test.sql
This is not an exhaustive compatibility comparison or a claim about every pguri
release.

| Case | pguri baseline | pg_uri_rs |
|---|---|---|
| `uri_host` on IPv6 | Omits square brackets | Retains square brackets |
| `uri_normalize` on `http://www.postgresql.org:80/` | Retains `:80` | Removes `:80` |
| `uri_normalize` on `http://host:` | Retains trailing `:` | Removes trailing `:` |
| `uri_normalize` on IPv6 | Expanded lowercase address | Compressed lowercase address |
| `uri_path_array('http://www.postgresql.org/')` | `{""}` | `{}` |
| Invalid URI errors | Upstream error wording and position display | Different error wording and position display |


```diff
--- tests/pg_regress/expected/compat_pguri_test.out
+++ https://github.com/petere/pguri/blob/a9cf856ca0c457b317e79327360fc86870298c58/test/sql/test.sql
@@ -1,4 +1,3 @@
--- https://github.com/petere/pguri/blob/a9cf856ca0c457b317e79327360fc86870298c58/test/sql/test.sql
 \pset null _null_
 SET client_min_messages = warning;
 CREATE TABLE test (a serial, b uri);
@@ -54,7 +53,9 @@

 -- error cases
 SELECT uri 'http://host:port/';
-ERROR:  invalid URI: http://host:port/ at character 12
+ERROR:  invalid input syntax for type uri at or near "/"
+LINE 1: SELECT uri 'http://host:port/';
+                   ^
 \x on
 SELECT b AS uri,
        uri_normalize(b),
@@ -77,7 +78,7 @@
 uri_host_inet  | _null_
 uri_port       | _null_
 uri_path       | /
-uri_path_array | {}
+uri_path_array | {""}
 uri_query      | _null_
 uri_fragment   | _null_
 -[ RECORD 2 ]--+----------------------------------------------------------------------------------------
@@ -101,19 +102,19 @@
 uri_host_inet  | _null_
 uri_port       | 591
 uri_path       | /
-uri_path_array | {}
+uri_path_array | {""}
 uri_query      | _null_
 uri_fragment   | _null_
 -[ RECORD 4 ]--+----------------------------------------------------------------------------------------
 uri            | http://www.postgresql.org:80/
-uri_normalize  | http://www.postgresql.org/
+uri_normalize  | http://www.postgresql.org:80/
 uri_scheme     | http
 uri_userinfo   | _null_
 uri_host       | www.postgresql.org
 uri_host_inet  | _null_
 uri_port       | 80
 uri_path       | /
-uri_path_array | {}
+uri_path_array | {""}
 uri_query      | _null_
 uri_fragment   | _null_
 -[ RECORD 5 ]--+----------------------------------------------------------------------------------------
@@ -125,7 +126,7 @@
 uri_host_inet  | _null_
 uri_port       | _null_
 uri_path       | /
-uri_path_array | {}
+uri_path_array | {""}
 uri_query      | q=postgresql&ia=about
 uri_fragment   | _null_
 -[ RECORD 6 ]--+----------------------------------------------------------------------------------------
@@ -202,10 +203,10 @@
 uri_fragment   | _null_
 -[ RECORD 12 ]-+----------------------------------------------------------------------------------------
 uri            | http://[FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]:80/index.html
-uri_normalize  | http://[fedc:ba98:7654:3210:fedc:ba98:7654:3210]/index.html
+uri_normalize  | http://[fedc:ba98:7654:3210:fedc:ba98:7654:3210]:80/index.html
 uri_scheme     | http
 uri_userinfo   | _null_
-uri_host       | [FEDC:BA98:7654:3210:FEDC:BA98:7654:3210]
+uri_host       | FEDC:BA98:7654:3210:FEDC:BA98:7654:3210
 uri_host_inet  | fedc:ba98:7654:3210:fedc:ba98:7654:3210
 uri_port       | 80
 uri_path       | /index.html
@@ -214,10 +215,10 @@
 uri_fragment   | _null_
 -[ RECORD 13 ]-+----------------------------------------------------------------------------------------
 uri            | http://[1080::8:800:200C:417A]/foo
-uri_normalize  | http://[1080::8:800:200c:417a]/foo
+uri_normalize  | http://[1080:0000:0000:0000:0008:0800:200c:417a]/foo
 uri_scheme     | http
 uri_userinfo   | _null_
-uri_host       | [1080::8:800:200C:417A]
+uri_host       | 1080::8:800:200C:417A
 uri_host_inet  | 1080::8:800:200c:417a
 uri_port       | _null_
 uri_path       | /foo
@@ -226,7 +227,7 @@
 uri_fragment   | _null_
 -[ RECORD 14 ]-+----------------------------------------------------------------------------------------
 uri            | http://host:
-uri_normalize  | http://host
+uri_normalize  | http://host:
 uri_scheme     | http
 uri_userinfo   | _null_
 uri_host       | host
@@ -293,7 +294,7 @@
 uri_host_inet  | _null_
 uri_port       | _null_
 uri_path       | /
-uri_path_array | {}
+uri_path_array | {""}
 uri_query      | _null_
 uri_fragment   | _null_
 -[ RECORD 20 ]-+----------------------------------------------------------------------------------------
@@ -305,7 +306,7 @@
 uri_host_inet  | _null_
 uri_port       | _null_
 uri_path       | /
-uri_path_array | {}
+uri_path_array | {""}
 uri_query      | _null_
 uri_fragment   | _null_
 -[ RECORD 21 ]-+----------------------------------------------------------------------------------------
 ```
