-- URI ordering changes in the installed Rust library to match pguri a9cf856:
-- case-sensitive scheme, host text without IP-literal brackets, then full URI.
-- Ports compare lexically, not numerically.
-- Application traffic must be stopped before replacing the library. After this
-- update, rebuild indexes before serving queries.

-- uri_unescape matches pguri's line-break conversion:
-- false converts encoded breaks to LF; true converts them to CRLF.
-- Literal CR/LF bytes are left unchanged. No catalog changes are needed.
DO $$
BEGIN
    RAISE WARNING '1) URI ordering has changed; old B-tree indexes are incompatible';
    RAISE WARNING '   Keep application traffic stopped and rebuild affected indexes before resuming queries.';
    RAISE WARNING '2) uri_unescape changed behavior for line breaks while keeping the same signature and attributes.';
END;
$$;
-- No SQL-only reverse migration can restore the old Rust comparator nor
-- uri_unescape previous behavior.
