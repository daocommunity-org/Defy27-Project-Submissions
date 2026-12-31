-- Reverts migration 0004_teams_tables.up.sql in reverse dependency order.

DROP TABLE IF EXISTS team_members;
DROP TABLE IF EXISTS teams;
