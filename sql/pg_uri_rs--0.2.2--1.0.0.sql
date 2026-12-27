DROP FUNCTION uri_query_json(uri);

-- src/uri.rs:146
-- pg_uri_rs::uri::uri_query_json
CREATE  FUNCTION "uri_query_json"(
        "uri" Uri,
        "multi_value" bool DEFAULT false
) RETURNS jsonb
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c
AS 'MODULE_PATHNAME', 'uri_query_json_wrapper';
