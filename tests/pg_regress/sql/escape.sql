-- Encoded plus signs must stay literal; only input '+' becomes a space.
SELECT uri_unescape('a%2Bb', plus_to_space := true) AS encoded_plus,
       uri_unescape('a%2bb', plus_to_space := true) AS lowercase_encoded_plus,
       uri_unescape('a+b%2Bc', plus_to_space := true) AS mixed_plus;

-- Both space-conversion modes must round-trip spaces and literal plus signs.
SELECT space_to_plus,
       uri_unescape(uri_escape('a+b c', space_to_plus), space_to_plus) AS decoded,
       uri_unescape(uri_escape('a+b c', space_to_plus), space_to_plus) = 'a+b c'
           AS round_trip_ok
  FROM (VALUES (false), (true)) AS modes(space_to_plus);

-- Each call must raise an error: PostgreSQL text cannot contain NUL.
-- Hex output makes unexpected acceptance visible without printing raw NULs.
SELECT encode(convert_to(uri_unescape('%00'), 'UTF8'), 'hex') AS decoded_nul;
SELECT encode(convert_to(uri_unescape('a%00b'), 'UTF8'), 'hex') AS embedded_nul;

-- RFC 3986 unreserved characters must remain literal in both encoding modes.
SELECT space_to_plus,
       uri_escape('my-file_v1.txt~', space_to_plus) AS escaped,
       uri_escape('my-file_v1.txt~', space_to_plus) = 'my-file_v1.txt~'
           AS unreserved_unchanged
  FROM (VALUES (false), (true)) AS modes(space_to_plus);
