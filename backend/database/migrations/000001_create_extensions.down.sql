-- Undo the extensions migration.
--
-- Every dependent table and index is removed by earlier down migrations before
-- this one runs.

BEGIN;

DROP EXTENSION IF EXISTS timescaledb;
DROP EXTENSION IF EXISTS pg_trgm;

COMMIT;
