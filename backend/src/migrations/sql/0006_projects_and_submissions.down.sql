-- Reverts project_sponsor_applications, projects, deployment_network, and project_status.

DROP TABLE IF EXISTS project_sponsor_applications;
DROP TABLE IF EXISTS projects;
DROP TYPE IF EXISTS deployment_network;
DROP TYPE IF EXISTS project_status;
