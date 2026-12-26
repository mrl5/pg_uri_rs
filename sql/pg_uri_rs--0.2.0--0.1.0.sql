-- Refuse downgrade when user objects depend on the removed function.
DROP FUNCTION IF EXISTS uri_query_json(uri);
