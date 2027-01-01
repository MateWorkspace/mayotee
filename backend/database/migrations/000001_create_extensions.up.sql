-- Required PostgreSQL extensions.
--
-- pg_trgm backs the GIN trigram indexes used for case-insensitive substring
-- searches. TimescaleDB supports time-series tables added by later migrations.

BEGIN;

CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE EXTENSION IF NOT EXISTS timescaledb;

COMMIT;
