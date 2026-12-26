CREATE TABLE generated_columns_test (
    test_uri uri,
    host text GENERATED ALWAYS AS (uri_host(uri_normalize(test_uri))) STORED
);

INSERT INTO generated_columns_test (test_uri)
VALUES ('HTTP://EXAMPLE.COM:80/a/../b')
RETURNING host;

UPDATE generated_columns_test
SET test_uri = 'HTTPS://OTHER.EXAMPLE:443/new'
RETURNING host;
