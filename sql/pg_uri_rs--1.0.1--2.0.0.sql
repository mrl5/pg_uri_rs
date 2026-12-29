-- Fail rather than silently remove dependent user objects.
DROP FUNCTION uri_unescape(text, boolean, boolean);

CREATE FUNCTION uri_unescape(
    original text,
    plus_to_space boolean DEFAULT false
) RETURNS text
IMMUTABLE STRICT PARALLEL SAFE
LANGUAGE c
AS 'MODULE_PATHNAME', 'uri_unescape_wrapper';

-- No SQL-only reverse migration: the 2.0.0 wrapper accepts two arguments.
-- Restoring the old declaration alone cannot restore 1.x behavior.
