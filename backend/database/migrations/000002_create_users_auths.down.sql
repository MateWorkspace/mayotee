-- Drop the users and authentication schema in reverse dependency order.

BEGIN;

DROP TABLE password_resets;
DROP TABLE email_verifications;
DROP TABLE api_keys;
DROP TABLE base_auths;
DROP TABLE role_permission;
DROP TABLE users;
DROP TABLE permissions;
DROP TABLE roles;

COMMIT;
