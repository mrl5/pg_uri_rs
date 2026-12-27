\pset null _null_

SET client_min_messages = warning;

CREATE TABLE uri_query_json_test (a serial, b uri);

INSERT INTO uri_query_json_test (b)
VALUES (NULL),
       ('http://example.com/'),
       ('http://example.com/?'),
       ('http://example.com/?&&'),
       ('http://example.com/?a=1&b=two'),
       ('http://example.com/?flag&empty='),
       ('http://example.com/?a=1&a=2&a=3'),
       ('http://example.com/?a&a=&a=last'),
       ('http://example.com/?%61=one&a=two'),
       ('http://example.com/?x%26y=%3D%26%3F%23'),
       ('http://example.com/?plus=a+b&encoded=%2B&space=%20'),
       ('http://example.com/?%C3%A9=%E2%82%AC'),
       ('http://example.com/?&&=value&&a=x=y&'),
       ('http://example.com/?n=12&b=true&v=null&j=%7B%7D'),
       ('http://example.com/?a=1#ignored&b=2'),
       ('?a=1');

\x on
SELECT b AS uri,
       uri_query_json(b)
  FROM uri_query_json_test
 ORDER BY a;

SELECT b AS uri,
       uri_query_json(b, multi_value => true)
  FROM uri_query_json_test
 ORDER BY a;
\x off


-- error cases: query values and keys must decode to valid UTF-8
SELECT uri_query_json('http://example.com/?key=%FF'::uri);
SELECT uri_query_json('http://example.com/?%FF=value'::uri);
SELECT uri_query_json('http://example.com/?key=%C3'::uri);
