CREATE FUNCTION "uri_port_text"("uri" uri) RETURNS text
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c
AS 'MODULE_PATHNAME', 'uri_port_text_wrapper';

-- URI ordering has changed, old B-tree indexes created for uri type, between
-- v0.1.0 and v1.0.1 versions are incompatible and MUST be rebuild.
DO $$
BEGIN
    RAISE WARNING '1) URI ordering has changed; old B-tree indexes are incompatible';
    RAISE WARNING '   Stop application traffic and rebuild affected indexes before resuming queries.';
    RAISE WARNING '   Review ordering-dependent partition bounds, constraints, and stored results separately.';
    RAISE WARNING '2) uri_unescape changed behavior for line breaks while keeping the same signature and attributes.';
END;
$$;
-- No SQL-only reverse migration can restore the old Rust comparator nor
-- uri_unescape previous behavior.
