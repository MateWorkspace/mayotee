-- Bootstrap roles, the permission catalog, its grants, and two login accounts.
--
-- Passwords are stored as bcrypt cost-12 hashes only. The matching plaintext
-- passwords are not part of the repository and must be changed after first login.

BEGIN;

INSERT INTO permissions (slug, name, description) VALUES
    ('user:create', 'Create user', 'Create application users.'),
    ('user:delete', 'Delete user', 'Delete application users.'),
    ('user:get', 'Get user', 'Read one application user and their credentials.'),
    ('user:list', 'List users', 'List and search application users.'),
    ('user:reset_password', 'Reset user password', 'Reset another user''s password.'),
    ('user:update', 'Update user', 'Update application users.'),
    ('role:create', 'Create role', 'Create roles.'),
    ('role:delete', 'Delete role', 'Delete roles.'),
    ('role:grant', 'Grant role permissions', 'Grant and revoke permissions on roles.'),
    ('role:list', 'List roles', 'List and search roles.'),
    ('role:update', 'Update role', 'Update roles.'),
    ('permission:list', 'List permissions', 'Read the permission catalog.'),
    ('apikey:create', 'Create API key', 'Create API keys for users.'),
    ('apikey:delete', 'Delete API key', 'Delete API keys.'),
    ('apikey:list', 'List API keys', 'List API keys.'),
    ('apikey:rotate', 'Rotate API key', 'Rotate API keys.'),
    ('apikey:update', 'Update API key', 'Activate and deactivate API keys.');

INSERT INTO roles (slug, name, description, is_default) VALUES
    ('admin', 'Administrator', 'Full administrative access to users, roles, permissions, and API keys.', FALSE),
    ('user', 'User', 'Default role for regular accounts. No administrative permissions.', TRUE);

-- The administrator holds every permission in the catalog.
INSERT INTO role_permission (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
CROSS JOIN permissions p
WHERE r.slug = 'admin'
  AND p.slug IN (
      'user:create',
      'user:delete',
      'user:get',
      'user:list',
      'user:reset_password',
      'user:update',
      'role:create',
      'role:delete',
      'role:grant',
      'role:list',
      'role:update',
      'permission:list',
      'apikey:create',
      'apikey:delete',
      'apikey:list',
      'apikey:rotate',
      'apikey:update'
  );

INSERT INTO users (role_id, name, bio, is_active)
SELECT id, 'Default Admin', 'Default administrator account.', TRUE
FROM roles
WHERE slug = 'admin';

INSERT INTO users (role_id, name, bio, is_active)
SELECT id, 'Default User', 'Default regular account.', TRUE
FROM roles
WHERE slug = 'user';

INSERT INTO base_auths (user_id, username, password_hash, email, is_email_verified)
SELECT u.id,
       'admin',
       '$2b$12$TmBVMBef.1A.gfd/fpmFgexT8IO9shwM.aIi0k4GJzWrsudd..RKO',
       'admin@mayotee.dhonan.my.id',
       TRUE
FROM users u
JOIN roles r ON r.id = u.role_id
WHERE r.slug = 'admin'
  AND u.name = 'Default Admin';

INSERT INTO base_auths (user_id, username, password_hash, email, is_email_verified)
SELECT u.id,
       'user',
       '$2b$12$pyCgu/izNyjjTcsYTdGayuFreLEWadYclhwSfvv6yQ7eO1FNibahy',
       'user@mayotee.dhonan.my.id',
       TRUE
FROM users u
JOIN roles r ON r.id = u.role_id
WHERE r.slug = 'user'
  AND u.name = 'Default User';

COMMIT;
