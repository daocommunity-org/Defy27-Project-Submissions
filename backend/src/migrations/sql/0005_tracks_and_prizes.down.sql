-- Reverts tracks and track_prizes tables and track_kind enum.

DROP TABLE IF EXISTS track_prizes;
DROP TABLE IF EXISTS tracks;
DROP TYPE IF EXISTS track_kind;
