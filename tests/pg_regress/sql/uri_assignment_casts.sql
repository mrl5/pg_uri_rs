\pset null _null_

SET client_min_messages = warning;

CREATE TEMP TABLE uri_cast_text_source (id integer, url_text text);
CREATE TEMP TABLE uri_cast_uri_target (id integer, link uri);
CREATE TEMP TABLE uri_cast_text_target (id integer, url_text text);

INSERT INTO uri_cast_text_source VALUES
    (1, 'HTTP://EXAMPLE.com:080/a?b=1#c'),
    (2, NULL);

-- Assignment from a typed text column must validate and preserve URI text.
INSERT INTO uri_cast_uri_target
    SELECT id, url_text FROM uri_cast_text_source;
SELECT id, link FROM uri_cast_uri_target ORDER BY id;

-- Assignment in the reverse direction must preserve URI text and NULLs.
INSERT INTO uri_cast_text_target
    SELECT id, link FROM uri_cast_uri_target;
SELECT id, url_text FROM uri_cast_text_target ORDER BY id;

-- Invalid text must be rejected during assignment, not stored as a URI.
INSERT INTO uri_cast_text_source VALUES (3, 'not a URI');
INSERT INTO uri_cast_uri_target
    SELECT id, url_text FROM uri_cast_text_source WHERE id = 3;
SELECT id, link FROM uri_cast_uri_target ORDER BY id;
