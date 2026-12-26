-- src/escape.rs:29
-- pg_uri_rs::escape::uri_unescape
ALTER FUNCTION "uri_unescape"(
	TEXT,
	bool,
	bool
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/escape.rs:7
-- pg_uri_rs::escape::uri_escape
ALTER FUNCTION "uri_escape"(
	TEXT,
	bool,
	bool
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:140
-- pg_uri_rs::uri::uri_query
ALTER FUNCTION "uri_query"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:76
-- pg_uri_rs::uri::uri_userinfo
ALTER FUNCTION "uri_userinfo"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:118
-- pg_uri_rs::uri::uri_path
ALTER FUNCTION "uri_path"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:70
-- pg_uri_rs::uri::uri_scheme
ALTER FUNCTION "uri_scheme"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:146
-- pg_uri_rs::uri::uri_query_json
ALTER FUNCTION "uri_query_json"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:92
-- pg_uri_rs::uri::uri_host_inet
ALTER FUNCTION "uri_host_inet"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:190
-- pg_uri_rs::uri::uri_fragment
ALTER FUNCTION "uri_fragment"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:84
-- pg_uri_rs::uri::uri_host
ALTER FUNCTION "uri_host"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:62
-- pg_uri_rs::uri::uri_normalize
ALTER FUNCTION "uri_normalize"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:104
-- pg_uri_rs::uri::uri_port
ALTER FUNCTION "uri_port"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;

-- src/uri.rs:124
-- pg_uri_rs::uri::uri_path_array
ALTER FUNCTION "uri_path_array"(
	Uri
) IMMUTABLE STRICT PARALLEL SAFE;
