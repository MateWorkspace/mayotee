-- Remove the bootstrap accounts, roles, permissions, and grants.

BEGIN;

CREATE TEMP TABLE seeded_users ON COMMIT DROP AS
SELECT u.id AS user_id
FROM users u
JOIN base_auths b ON b.user_id = u.id
WHERE b.username IN ('admin', 'user');

DELETE FROM password_resets WHERE user_id IN (SELECT user_id FROM seeded_users);
DELETE FROM email_verifications WHERE user_id IN (SELECT user_id FROM seeded_users);
DELETE FROM api_keys WHERE user_id IN (SELECT user_id FROM seeded_users);
DELETE FROM base_auths WHERE user_id IN (SELECT user_id FROM seeded_users);
DELETE FROM users WHERE id IN (SELECT user_id FROM seeded_users);

DELETE FROM role_permission
WHERE role_id IN (SELECT id FROM roles WHERE slug IN ('admin', 'user'))
   OR permission_id IN (
       SELECT id FROM permissions WHERE slug IN (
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
       )
   );

DELETE FROM permissions
WHERE slug IN (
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

DELETE FROM roles WHERE slug IN ('admin', 'user');

COMMIT;
