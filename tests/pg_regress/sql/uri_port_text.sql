\pset null _null_

SET client_min_messages = warning;

-- Compare raw port text with integer conversion, including overflow cases.
\x on
SELECT input AS uri,
       uri_port(input::uri),
       uri_port_text(input::uri)
  FROM (VALUES
       (1, 'http://example.com:5432/'),
       (2, 'http://example.com:05432/'),
       (3, 'http://example.com:0/'),
       (4, 'http://example.com:2147483647/'),
       (5, 'http://example.com:2147483648/'),
       (6, 'http://example.com:999999999999999999999999999999/'),
       (7, 'http://example.com:'),
       (8, 'http://example.com/'),
       (9, '/path'),
       (10, NULL)
       ) AS ports(id, input)
 ORDER BY id;
\x off
