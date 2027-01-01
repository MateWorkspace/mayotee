/// Stable permission slugs required by application operations.
///
/// Call sites pass these during guard checks, and seed data assigns them to roles
/// so the two cannot drift apart.
pub const ROLE_CREATE: &str = "role:create";
pub const ROLE_UPDATE: &str = "role:update";
pub const ROLE_DELETE: &str = "role:delete";
pub const ROLE_LIST: &str = "role:list";
pub const ROLE_GRANT: &str = "role:grant";

pub const PERMISSION_LIST: &str = "permission:list";

pub const USER_CREATE: &str = "user:create";
pub const USER_UPDATE: &str = "user:update";
pub const USER_DELETE: &str = "user:delete";
pub const USER_LIST: &str = "user:list";
pub const USER_GET: &str = "user:get";
pub const USER_RESET_PASSWORD: &str = "user:reset_password";

pub const APIKEY_LIST: &str = "apikey:list";
pub const APIKEY_CREATE: &str = "apikey:create";
pub const APIKEY_ROTATE: &str = "apikey:rotate";
pub const APIKEY_UPDATE: &str = "apikey:update";
pub const APIKEY_DELETE: &str = "apikey:delete";
