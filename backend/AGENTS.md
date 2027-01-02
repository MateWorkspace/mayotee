# mayotee backend agentic context

## Project Description

`backend` is the Mayotee authentication, identity, and authorization service. It is a
Rust 2024 crate (binary + library) built on Axum 0.8, SQLx 0.9, PostgreSQL, Moka or
Redis caching, JWT sessions, SMTP delivery, and an S3-compatible avatar store.

The service exposes an HTTP surface under `/v1` and a gRPC surface on its configured
listener (always enabled alongside HTTP). The protobuf contract package lives at the
repo-root `proto/`, which is both a Rust crate (`mayotee-proto`) and a private Node.js
package (`@mayotee/proto`) with committed generated Rust and TypeScript under
`proto/gen/{rust,ts}`.

What the service does today:

- **Identity and access.** Username/password sign-in (a username or a verified email
  works as the identifier), HS256 access/refresh JWT pairs, and long-lived `may-…` API
  keys that resolve to the same claims. Roles hold permissions through
  `role_permission`. Administrative routes are authorized against the caller's
  resolved permission list. There are **no phone fields** anywhere.
- **Self-service profile.** Account read/update, password change, email verification
  via a six-digit OTP, avatar upload/remove, and API-key management for the signed-in
  user.
- **Password recovery.** Unauthenticated request/resend/verify/complete flow using a
  mailed six-digit OTP and an opaque reset session.
- **Administration.** User CRUD and password reset, role CRUD, role-permission
  grants/revokes, permission catalog reads, and API-key management across users.
- **Optional capabilities.** Avatar storage is enabled only when `MAYOTEE_BE_S3_URI` is
  configured; SMTP mailers are enabled only when at least one relay server is
  configured. Both have disabled adapters when absent.

Design rules worth knowing before changing anything:

- Authorization is data, not control flow. There is no role-name bypass, wildcard, or
  super-user shortcut; `PermissionGuard` only checks `context.permissions`.
- Tokens carry identity and role, never permissions. The permission list is resolved
  from the live role on every protected request through `Session::whoami`.
- Sign-in, refresh, and `whoami` re-read the user, role, and account state from
  storage. Deactivation, suspension, or a role change takes effect on the next
  request, not at access-token expiry.
- Secrets must never reach logs or HTTP error messages: passwords and hashes, raw
  API keys, OTP codes/hashes, session ids, SMTP credentials, S3 secrets, tokens, and
  signing material are omitted from `Debug` where they appear in domain types.
- Runtime adapters own behavior, not connectivity. External connections are opened
  in `composition/driver/`; infrastructure adapters receive already-built clients or
  connections.

## Code Architecture

### A. Code Flow (Dependency Inversion)

`src/lib.rs` declares six top-level modules plus `main.rs`:

```
src/
  domain/          vocabulary, entities, errors, contracts, usecase traits
  infrastructure/  contract implementations over drivers
  application/     usecase implementations; depends on domain contracts only
  presentation/    HTTP adapters; depends on domain usecases/models only
  composition/     wiring, lifecycle, launcher; the only place that knows every layer
  config/          typed settings loaded from env/files
  main.rs          delegates to backend::composition::launch()
```

Dependency direction:

```
domain  <-  infrastructure  <-  composition  ->  application
   ^                                                |
   +---------------- presentation <-----------------+
```

Rules that follow from it:

- Domain must not import `infrastructure`, `application`, `presentation`, or
  `composition`. It contains no serde wire shapes; cache adapters define their own
  serializable projections.
- Application may use domain contracts/models/usecases and portable utilities from
  the standard library/crates, but never concrete infrastructure adapters. Every
  dependency is an `Arc<dyn Trait>` passed into a constructor, except `Transactor`
  where the usecase itself is generic over the transaction runner.
- Presentation maps wire request/response structs to/from domain usecase inputs and
  outputs. It receives usecase trait objects through `Dependencies`; it does not call
  repositories or adapters.
- Infrastructure implements contracts. It may depend on domain and on third-party
  drivers, but it must not import application, presentation, or composition.
- Composition constructs drivers once, builds adapters, builds usecases, then builds
  the HTTP presentation. Lifecycle owns migrations, serving, and shutdown.
- Config loading/parsing lives in `config/`. Environment validation is split between
  `domain/contracts/validator/env.rs` (contract + error shape) and
  `infrastructure/validator/env.rs` (rules/normalization); `config/env.rs` invokes the
  validator after parsing.
- `Repository`/`Storage`/`Messaging`/`Caching`/`Usecase` traits are manually boxed
  future APIs using `Pin<Box<dyn Future<...> + Send + 'a>>` type aliases
  (`RepositoryFuture`, `StorageFuture`, `MessagingFuture`, `PasswordResetMessagingFuture`,
  `CacheFuture`, `UsecaseFuture`). New methods should follow that style, not `async_trait`.

### B. Domain Layer

`src/domain/` contains `models/`, `contracts/`, and `usecases/`.

#### Models

##### Grouping

- `models/app/`: `AppContext`, `AppEnv`, `AppInfo`, `CacheBackend`, `SmtpRelay`.
- `models/claims/`: `AccessClaims` (`user_id`, `role_id`, `name`, `role_name`,
  `username`, `email`) and `RefreshClaims` (`user_id`, `role_id`).
- `models/entity/`: database-backed identities and records.
- `models/error/`: stable diagnostic error enums with `.code()` and `Display`.
- `models/logger/`: `Format`, `Level`, `Meta`/`MetaValue`.
- `models/permissions/`: compiled permission slug constants and grouped catalog.
- `models/storage/`: domain object-key vocabulary (`avatar_key`).

`AppContext` is request-scoped and has `actor`, `request_id`, `trace_id`, `access`,
and `permissions`. `actor` is an opaque label (`open`, `system`, or the authenticated
user's name); `access` is the only proof of authenticated identity and may be absent.
`actor_id()` reads `access.user_id`. A context carrying `access` is not by itself
proof of authorization — authorization checks `permissions`.

`AppEnv` is the shared typed runtime configuration. It intentionally has no `Debug`
because it carries secrets. `SmtpRelay` also deliberately omits `Debug`.

##### Current State

Current entities and persistent rules:

- `User`: one role, display name/bio, optional `avatar_path` object key, `is_active`,
  optional `suspended_until`, audit fields. Active and not currently suspended are
  both required to authenticate.
- `BaseAuth`: one credential record per user: username, bcrypt hash, optional email,
  `is_email_verified`, audit fields.
- `Role`: stable slug, display name, description, `is_default`, audit fields.
- `Permission`: stable slug, display name, description; created only.
- `RolePermission`: immutable role/permission grant with `created_by`.
- `ApiKey`: one long-lived key per owner/name: redacted preview, SHA-256 digest,
  active flag, audit fields, and non-persisted `user_name` used in admin views.
  Raw keys never appear in the entity.
- `EmailVerification`: one active challenge per user: keyed OTP digest, session id,
  expiry/sent times, attempts.
- `PasswordReset`: one active reset per user: keyed OTP digest, session id,
  expiry/sent times, attempts, `verified_at`.

Sensitive entity fields (`password_hash`, `hashed_key`, OTP hashes) are omitted from
`Debug`. Nullable update contracts use explicit `clear_*` flags because `None` means
"unchanged" and cannot also mean "set NULL".

#### Contracts

##### Utility

- `ApiKey`/`GeneratedApiKey`: raw key generation only once, SHA-256 hashing, format
  validation.
- `ContextFactory`: constructs `AppContext` with service-generated trace id.
- `Logger`: structured best-effort logging with `error/warn/info/debug` helpers.
- `Otp`/`GeneratedOtp`: six-digit code generation, keyed digest, session id.
- `Password`: bcrypt hashing/comparison with distinct mismatch/hash/compare errors.
- `PermissionGuard`: `check` and `check_slugs` against `context.permissions` only.
- `Token`: generate/validate access and refresh JWTs; validation checks signature,
  type, and time, never live roles or revocation.
- `Transactor`, `TransactionContext`, `TxFuture`: run callbacks in one transaction;
  repositories receive an optional `&mut dyn TransactionContext` and share it.

##### Repository

- Traits: `ApiKeyRepository`, `BaseAuthRepository`, `EmailVerificationRepository`,
  `PasswordResetRepository`, `PermissionRepository`, `RoleRepository`,
  `RolePermissionRepository`, `UserRepository`.
- Every method takes `&AppContext`, an optional transaction context
  `Option<&mut dyn TransactionContext>`, and returns `RepositoryFuture<...>`.
- Shared `Pagination { limit, offset }`. List operations return
  `PageSlice<T>` so the page and count come from the same filter.
- `UserView { user, username, email }` joins a user with optional credential contact
  fields for admin views.
- Input structs (`CreateArgs`, `UpdateArgs`, `ListArgs`, `GrantArgs`, `RotateArgs`,
  `ApiKeyAuth`) live beside their trait. `ApiKeyAuth` resolves key + owner + role in
  one read and exposes `is_usable(now)` and `claims()`.
- `RepositoryError` distinguishes generic and auth-specific not-found/conflict
  variants, timeout/failure with source, bad args/state, and unimplemented. `.code()`
  is the stable diagnostic code.

##### Storage

- `AvatarStorage` (`configured`, `store`, `remove`, `presigned_url`) returns
  `StorageFuture`, with `StorageError` variants. Callers pass an object key, never a
  URL or bucket path.

##### Messaging

- `EmailVerificationMailer` and `PasswordResetMailer` (`is_configured`, `send_code`)
  return their respective boxed futures and error enums.

##### Caching

- `Cache` is the byte-oriented backend contract (`get`, `set` with `CacheKind`,
  `remove`); failures are swallowed by adapters and treated as misses.
- `CacheKind` selects TTL policy: `Individual`, `List`, `ApiKey`,
  `EmailVerification`, `PasswordReset`.
- Typed read-through contracts: `ApiKeyClaimsCache`, `EmailVerificationCache`
  (with `EmailVerificationState`), `PasswordResetCache` (with `PasswordResetState`),
  `PermissionListCache` (with generation-based `invalidate`).
- Callers must not cache data read inside an active transaction.

##### Validator

- `EnvValidator` validates/normalizes `AppEnv` and returns `EnvValidationError
  { field, reason }` with safe messages.
- Request validators: `AuthValidator` (username/password), `UserValidator`
  (name/bio), `RoleValidator` (slug/name/description), `ApiKeyValidator`
  (name/description), `EmailVerificationValidator` (six-digit OTP). They return
  `ValidatorError` with stable codes.

#### Usecases

All usecase traits live in `domain/usecases/` and return `UsecaseFuture<T>`.
Input/output structs are defined next to the trait and use domain entities.
`UsecaseError` wraps validation/password/token/API-key/email/reset/storage/repository
errors and adds `BadArgs`, `Forbidden`, `Unauthorized`, and database failures.

##### Admin

- `ManageUser`: create (user + credentials atomically), update, delete, reset
  password, list/get users. Requires `user:*` permissions.
- `ManageRole`: create/update/delete/list roles. Requires `role:*` permissions; slugs
  are immutable and only one role may be default.
- `ManageRolePermission`: get role permissions, grant, revoke. Requires `role:list`
  for reads and `role:grant` for writes.
- `ManagePermission`: list and list grouped permissions. Requires `permission:list`.
- `ManageApiKey`: list all/user keys, create, rotate, activate/deactivate, delete.
  Requires `apikey:*` permissions. Raw keys appear only in `IssuedApiKey`.

##### Auth

- `Session`: sign-in, access-token validation, refresh, whoami. Sign-in/refresh/whoami
  return a `SessionSnapshot` (live user + effective permissions); tokens rotate and
  refresh rechecks live account state.
- `ApiKeyAuth`: validate raw API key to `AccessClaims`, cached by digest.
- `PasswordReset`: request, resend, verify, complete. Challenges store only keyed OTP
  digests and session ids; complete changes the password and consumes the challenge.

##### Profile

- `ManageAccount`: get/update caller's account; target is always `context.actor_id()`.
  Username/email changes clear verification and invalidate challenges.
- `ChangePassword`: verify current password, validate and hash new password.
- `ManageAvatar`: upload/remove/read presigned URL; validates image bytes (JPEG/PNG,
  <= 5 MiB, edges <= 4096), uses `avatar_key`, deletes old object best-effort.
- `ManageEmailVerification`: send/verify OTP for caller; max five failed attempts;
  verifies the email and consumes the challenge.
- `ManageOwnApiKey`: list/create/rotate/set-active/delete caller-owned keys; ownership
  is checked by comparing key owner to `context.actor_id()`.

##### Misc

- `CreateAppContext`: `create`, `create_open` (actor `open`), `create_system` (actor
  `system`), `create_authenticated` (actor = claims name, attaches claims and optional
  permissions).

##### Shared

- `UsecaseFuture<'a, T>`, `Page { limit, offset }`, and
  `PageSlice<T> { items, total }` (`new`, `of`).

### C. Infrastructure Layer

#### General Layout, Rule, and Style

`src/infrastructure/` is split by capability: `utility/`, `repository/`, `storage/`,
`messaging/`, `caching/`, `validator/`.

- Adapter folder pattern: `{capability}/mod.rs` (exports concrete types) plus
  implementation files (e.g. `sha256.rs`, `bcrypt.rs`, `jwt.rs`) and sometimes internal
  helper modules.
- Repository folder pattern: `{entity}/mod.rs`, `postgres.rs` (trait implementation),
  `postgres_query.rs` (QueryBuilder construction), plus `cached.rs` for decorators.
  Shared code lives in `repository/shared/` (`error.rs`, `executor.rs`, `query.rs`,
  `scan/`).
- Naming: concrete adapters are `Postgres*`, `Cached*`, `Regex*`, `Sha256*`, `Hmac*`,
  `Jwt*`, `Bcrypt*`, `Writer*`, `S3*`, `Disabled*`, `PgTransactor`.
- Adapters never open external connections; composition drivers build pools,
  `ConnectionManager`, S3 clients, and SMTP transports and inject them.
- Logging is injected via `Arc<dyn Logger>` and uses path-style tags such as
  `repository/role/create`, `cache/api_key/get`, `validator/auth/username`,
  `infrastructure/messaging/email_verify/send`. Log structured `Meta` with
  `error_code`; never log secrets or raw request credentials.
- SQL is always parameterized through `QueryBuilder`/`push_bind`. Timestamps are set
  by SQL (`NOW()`) or passed explicitly; updates always advance `updated_at` and set
  `updated_by` from the context/caller.

#### Utility

- `Sha256ApiKey`: generates `may-…` raw keys, stores only digest + redacted preview,
  checks format.
- `BcryptPassword`: hashes/compares without truncating long passwords; cost comes from
  `AppEnv`.
- `HmacSha256Otp`: six-digit code + keyed HMAC digest + random session id.
- `JwtToken`: HS256 access/refresh tokens with configured TTLs; access carries
  `AccessClaims`, refresh carries minimal `RefreshClaims`.
- `UuidContextFactory`: creates trace ids via UUID; never derives trace ids from
  request input.
- `WriterLogger`: plain/json output with level filtering and structured metadata.
- `ContextPermission`: checks all required slugs are present in `context.permissions`.
- `PgTransactor`/`PgTransactionContext`: starts a transaction, runs the boxed callback
  with a transaction context, commits on success and rolls back on error.

#### Repository

- Every Postgres repository holds `PgPool` + `Arc<dyn Logger>` and implements one
  domain repository trait.
- `shared/executor.rs` resolves the optional transaction context by downcasting to
  `PgTransactionContext` and dispatches to pool or transaction.
- `shared/error.rs` maps SQLx errors: unique constraint names to conflict variants,
  foreign-key `23503`/`23001` to not-found/conflict variants, timeout → `Timeout`,
  argument/check errors → `BadArgs`, unknown → `Failure`; logs `sql_state` and
  `constraint` metadata and converts row-not-found using each operation's `not_found`
  closure.
- `shared/query.rs` supplies escaped `ILIKE` filters (`push_name_contains`,
  `push_name_contains_any`), pagination, and count decoding.
- `shared/scan/` decodes rows into domain entities/`UserView`.
- List implementations run the page query and a matching count query with the same
  filter; ordering is deterministic (usually name/id ascending).
- Nullable update fields are controlled by `clear_*` flags and updated wholesale with
  `UPDATE ... RETURNING` or `find_by_id` when nothing changed.
- `CachedRolePermission` wraps the Postgres role-permission repository: read-through on
  `find_by_role_slug` using `PermissionListCache`; bypasses cache inside a transaction;
  grant/revoke invalidate the cache generation even if the mutation returns an error.

#### Storage

- `S3AvatarStorage` receives prebuilt S3 clients (one private endpoint for writes,
  one public signer for presigned reads), bucket/prefix/ttl config, and logger.
  Object keys are `{avatar_prefix}/{key}`; content type is derived from the validated
  extension. Presigned URL path prefix insertion preserves query signatures.
- `DisabledAvatarStorage` reports `configured = false` and returns
  `StorageError::NotConfigured` without network access.
- S3 driver handles bucket existence/creation; adapters only operate on objects.

#### Messaging

- Shared `SmtpSender` builds a relay chain (ports 465 implicit TLS, otherwise STARTTLS),
  applies a 5-second send timeout, sends plain+HTML multipart with inline logo
  attachment (`cid:mayotee-logo`), and falls back across relays on failure.
- `EmailVerificationMailer` and `PasswordResetMailer` have SMTP implementations with
  dedicated HTML templates and disabled implementations. HTML templates live beside
  the mailer; the logo asset lives in `infrastructure/messaging/assets/`.
- Mailer builders map SMTP failures to safe `MailerBuildError` without exposing
  hosts/credentials.

#### Caching

- `MokaCache` is in-process, bounded, with per-`CacheKind` TTL expiry.
- `RedisCache` owns only operations over an injected `ConnectionManager`; it applies
  TTL per `CacheKind`, logs failures as `CACHE_UNAVAILABLE` warnings, and treats
  errors as misses/no-ops. Redis connection/URL/password/database construction belongs
  to `composition/driver/cache.rs`.
- Typed cache decorators (`CachedApiKeyClaims`, `CachedEmailVerification`,
  `CachedPasswordReset`, `CachedPermissionList`) serialize their own private wire
  structs, prefix keys with configured `MAYOTEE_BE_CACHE_NAMESPACE`, swallow decode
  failures as misses with warnings, and use `API_KEY`, `EMAIL_VERIFICATION`,
  `PASSWORD_RESET`, or `LIST` TTL kinds.
- `permission_list` uses `CacheNamespace` generation keys so invalidation advances a
  process-local generation without scanning Redis; invalidation is process-local and
  bounded by TTL across instances.
- API key claims are keyed by SHA-256 digest (`{ns}:api_key:hash:{digest}`), so
  rotation/disable/delete/owner-change can remove exact entries. Permission list keys
  include entity + generation.

#### Validator

- `EnvironmentValidator` validates nonblank/required fields, enum/range rules,
  durations > 0, resend < expiry, Redis URL when Redis backend is selected, URL/CORS
  normalization, optional S3 configuration (URL, bucket rules 3–63 lowercase
  alnum/hyphen, avatar folder), optional SMTP completeness/mailbox, and returns safe
  field/reason errors. It also normalizes `s3_base_url_replace` origin + prefix and
  `http_cors_origins`.
- Request validators are regex/character-count based and share limits in
  `validator/shared.rs`: username 3–32 ASCII `[A-Za-z0-9._-]`; password 8–72 bytes
  with upper/lower/digit/symbol; names 3–100 chars (nonblank); bio 1000; descriptions
  500; slugs 2–64 lowercase kebab-case; email OTP exactly six digits. Failures are
  logged with `error_code` + `reason` via `reject`.

### D. Application Layer

#### General Layout, Rule, and Style

`src/application/` contains usecase implementations grouped as `admin/`, `auth/`,
`profile/`, `misc/`, plus crate-private `shared/` helpers.

- Each implementation struct owns `Arc<dyn ...>` dependencies and optional
  configuration durations/costs. `UserManagement<T: Transactor>` is generic over the
  transaction runner so unit tests can pass a mock transactor.
- Public constructor `new(...)`; implementations implement the matching domain usecase
  trait.
- Every method wraps its body in `Box::pin(async move { ... })`.
- **Order of checks:** authorization (`authorization_error` with required permission
  slugs) → input validation (`validate`) → repository/crypto work → logging → result.
  Self-service usecases authorize by `context.actor_id()` instead of permission
  checks.
- Use `const TAG: &str = "application/<group>/<operation>"` (e.g.
  `application/admin/user/create`). Log mutations at info/warn as appropriate and all
  failures through helpers in `shared/logging.rs`.
- Never log passwords, hashes, raw keys, OTP codes, session ids, or full emails where
  avoidable. Log identifiers (`user_id`, `api_key_id`, `role_id`).
- Multi-write operations that must stay atomic use `Transactor::with_tx`: observed
  inside admin user creation (user + base auth) and deletion (base auth, api keys,
  user). Cache invalidation runs after the transaction commits, never inside it.
- Repository/crypto/cache boundary errors map into `UsecaseError` variants. Cache
  invalidation failures are warnings and do not fail the operation.
- Ownership rules live in application: profile/self-service usecases derive target
  ids from `context.actor_id()`; own API-key operations verify the key belongs to the
  caller before mutation.
- Permission constants/groups are re-exported by `shared/permissions.rs` from the
  domain catalog; new permission checks must use the domain slug constants.

#### Admin

- `admin/user.rs`: `UserManagement`. Creates user+credentials in one transaction;
  update invalidates owned API-key cache entries when role/name/active/suspension
  changes; delete removes base auth and all API keys in a transaction, then clears
  those key digests from the cache; reset password validates/hashes and updates base
  auth; list/get read `UserView`.
- `admin/role.rs`: `RoleManagement` validates slug/name/description, maps unique
  slug conflict, prevents/relies on DB partial unique default-role constraint, and
  logs CRUD.
- `admin/role_permission.rs`: `RolePermissionManagement` lists grants then resolves
  permission slugs one by one (skips stale grants with a warning), grants/revokes
  through the cached decorator.
- `admin/permission.rs`: `PermissionManagement` lists the catalog and builds grouped
  permissions from the compiled `PERMISSION_GROUPS`, only including rows present in
  the database.
- `admin/api_key.rs`: `ApiKeyManagement` lists all/user keys, creates/rotates with
  one-time raw key return, invalidates old digest cache on rotation/disable/delete,
  requires `apikey:*` permissions.

#### Auth

- `auth/session.rs`: `SessionUsecase`. `snapshot_for` reads user + base auth view,
  role, role permission slugs, and permission entities; rejects inactive/suspended
  users; returns `SessionSnapshot`. `sign_in` treats unknown identifier and wrong
  password identically (`PasswordError::Mismatch`) and verifies password before
  account-state rejection. `refresh` validates refresh token then reloads live state.
  `whoami` requires authenticated actor and reloads live state.
- `auth/api_key.rs`: `ApiKeyAuthentication`. Validates format, hashes, reads cache,
  falls back to `find_auth_by_hash`; rejects disabled keys and inactive/suspended
  owners as `Unauthorized`; caches claims by digest on success.
- `auth/password_reset.rs`: `PasswordResetManagement`. Validates identifier/mailer
  configuration, requires verified email, enforces resend interval, generates OTP,
  upserts one challenge, removes challenge/cache on mail failure, caps failures at 5,
  extends expiry on verify, completes password change through repository transaction,
  masks email in `email_hint`, and keeps DB authoritative while using cache as a
  best-effort projection.

#### Profile

- `profile/account.rs`: `AccountManagement`. Reads caller user + base auth and
  presigns avatar URL (returns `None` when storage disabled or presign fails). Update
  validates name/bio/username, updates user, invalidates API-key cache when the name
  changes, updates base-auth contact fields, and when email changes/clears marks
  unverified and removes pending email-verification and password-reset rows/cache.
- `profile/password.rs`: `PasswordChange`. Requires authenticated actor, validates new
  password, verifies current password, hashes new password, updates base auth.
- `profile/avatar.rs`: `AvatarManagement`. Requires auth and configured storage,
  validates decoded format/dimensions/size, generates key, stores object, updates
  user `avatar_path`, removes previous object best-effort, returns presigned URL;
  remove clears path then removes object best-effort.
- `profile/email_verify.rs`: `EmailVerificationManagement`. Requires auth, configured
  mailer and unverified email; enforces resend interval, stores challenge, removes it
  on send failure, caches challenge state; verify validates six digits, checks owner
  and session, expiry, max 5 attempts, hashes candidate, marks base auth verified and
  deletes challenge/cache.
- `profile/api_key.rs`: `OwnApiKeyManagement`. Requires auth, enforces ownership via
  `owned`, validates name/description on create, returns raw only create/rotate,
  removes exact digest from cache on rotate/set-active/delete.

#### Misc

- `misc/app_context.rs`: `AppContextCreator` wraps `ContextFactory` and implements
  open/system/authenticated constructors; authenticated actor is the claims name.

#### Shared

- `shared/logging.rs`: `validate`, `authorization_error`, and per-error log helpers.
  `authorization_error` emits `UsecaseError::Forbidden` with `required_permissions`
  metadata; all helpers attach `error_code` metadata.
- `shared/permissions.rs`: re-exports domain permission slug/group constants for
  application code.

### E. Presentation Layer

#### General Layout, Rule, and Style

`src/presentation/` has shared `Dependencies` (all usecase trait objects + `AppInfo`)
plus the `http/` and `grpc/` transports. There is **no `dto/` directory**.

HTTP layout under `src/presentation/http/`:

- `mod.rs`: re-exports shared `Dependencies`, defines `HttpConfig`
  (`public_api_base_url`, `cors_origins`), exports `RequestContext` and `router`.
- `routes.rs`: builds public and protected `OpenApiRouter`s, attaches context
  middleware, merges OpenAPI documents, serves `/v1/openapi.json` from one cached
  serialized string, adds body limit (6 MiB), recovery, CORS, and fallbacks.
- `openapi.rs`: shared document metadata/tags/security schemes, runtime `servers`
  entry from `public_api_base_url`.
- `handler/<group>/`: route modules by resource (`admin`, `auth`, `profile`,
  `version`). Each route file owns a `pub(crate) fn routes()` returning
  `OpenApiRouter<Arc<Dependencies>>` and `#[utoipa::path(...)]` handlers.
  Error mapping lives in sibling `<route>_err.rs` files (no inline error mapping,
  except `version` which cannot fail).
- `request/<group>/`: wire request DTOs (`serde::Deserialize`, `deny_unknown_fields`,
  `utoipa::ToSchema`) with `From`/`into_*` conversions to domain usecase inputs.
  Shared `PageQuery` defaults limit 10 and clamps max 100; `IdPath` for `{id}`.
- `response/<group>/`: wire response DTOs (`serde::Serialize`, `ToSchema`) plus
  mapping helper functions from domain values. Shared envelope pieces: `ApiError` /
  `ErrorResponse { code, message }`, `PageResponse { limit, offset, total }`,
  `AuditResponse` (RFC 3339 UTC timestamps), version response.
- No `dto/` folder; request and response wire structs live in their respective files.
- Handlers extract `State(dependencies)`, `RequestContext(context)`, and use
  `Result<Query<...>, QueryRejection>` / `Result<Json<...>, JsonRejection>` /
  `Path` rejection wrappers converted via `?` into `ApiError`. Never unwrap extractor
  errors.
- Return `Json(...)` or `StatusCode::NO_CONTENT`; use `StatusCode::CREATED` where
  appropriate. Response shapes convert domain values explicitly (e.g. API key list
  shares the profile response types).
- Error mapping: match `UsecaseError` (and nested `ValidatorError`, `RepositoryError`,
  `TokenError`, etc.) to stable uppercase `code`s and safe user-facing `message`s.
  Authorized failures → 403 `PERMISSION_DENIED`; unauthenticated → 401
  `AUTHENTICATION_REQUIRED`; validation → 400; conflicts → 409; not found → 404;
  internal failures → 5xx with safe messages and `({usecase_code})` suffix.
- OpenAPI annotations mirror the route registration: `operation_id`, tag, summary,
  description including required permission and error codes, request/params, security
  schemes, and response statuses.

Auth middleware in `middleware/context/`:

- `header.rs`: validates `Authorization` (single header, exactly `Bearer <token>`),
  `x-api-key` (single header), and `x-request-id` (single header, non-zero UUID).
  Duplicate/invalid headers fail before credential resolution. Missing headers are
  allowed.
- `token.rs`: validates bearer token via `Session::validate_access`; token errors →
  401 `ACCESS_TOKEN_INVALID`.
- `api_key.rs`: validates API key via `ApiKeyAuth`; unauthorized → 401
  `API_KEY_INVALID`.
- `middleware.rs`: open routes create an `open` context; protected routes require a
  credential, give bearer token precedence over API key when both are present,
  resolve claims under a `system` context, build a provisional authenticated context,
  call `Session::whoami` to reload live user + permissions, then insert the final
  `AppContext` extension. `RequestContext` extractor reads that extension or fails
  with `REQUEST_CONTEXT_MISSING`. Suspended/inactive accounts reported by `whoami`
  become 401 `ACCOUNT_UNAVAILABLE`.

Current route groups (all under `/v1`):

- Version/public: `GET /version`, `GET /openapi.json`.
- Public auth: `POST /auth/sign-in`, `POST /auth/refresh`, password reset
  `POST /auth/password-reset`, `/resend`, `/verify`, `/complete`.
- Protected auth: `GET /auth/me`.
- Profile: `GET/PATCH /profile`, `PUT /profile/password`, `PUT/DELETE /profile/avatar`
  (multipart part `avatar`), `GET/POST /profile/api-keys`,
  `PATCH/DELETE /profile/api-keys/{id}`, `POST /profile/api-keys/{id}/rotate`,
  `POST /profile/email/verification` and `/verify`.
- Admin: users CRUD + `POST /users/{id}/password`, roles CRUD, role permission
  read/grant/revoke, permission list/grouped, API keys list/create/activate/delete/
  rotate.

#### gRPC

`src/presentation/grpc/` mirrors the HTTP layer while depending on the generated
`mayotee_proto::mayotee::v1` types from the path crate at `proto/`:

- `mod.rs`/`routes.rs`: builds the `tonic` service routes, registers every generated
  service server, applies the 6 MiB decoded-message ceiling, and wraps routes in
  `GrpcService`. `GrpcService` implements Tower `Service` and runs the async auth
  context layer before dispatching to Tonic routes.
- `middleware/context/`: `metadata.rs` extracts `authorization`, `x-api-key`, and
  `x-request-id` from gRPC metadata with the same validation/error codes as HTTP;
  `token.rs` and `api_key.rs` validate credentials; `middleware.rs` dispatches public
  methods to an open context and protected methods through bearer/API-key precedence,
  `Session::whoami` live permission hydration, and `AppContext` injection into request
  extensions. Handlers use `RequestContext::from_request` to read it.
- `handler/<group>/`: one implementation per generated service/resource, with sibling
  `*_err.rs` files delegating to the shared safe error catalog and wrapping HTTP error
  mappings as typed `tonic::Status` + `mayotee.v1.Error` detail.
- `mapper/`: converts domain values to shared proto models, timestamps, audit fields,
  pagination, and errors. There is no duplicate handwritten DTO layer; generated proto
  request/response messages are the wire types.

Public gRPC methods mirror the public HTTP routes: `VersionService.Get`,
`AuthSessionService.SignIn/Refresh`, and `AuthPasswordResetService.*`. Everything else
requires the same bearer token or API key. gRPC is always enabled; `MAYOTEE_BE_GRPC_ADDR`
defaults to `0.0.0.0:9090`.

### F. Composition Layer

#### General Layout, Rule, and Style

`src/composition/` is the only module allowed to know every layer. Files are split
by responsibility:

- `mod.rs`: module exports and `startup_context()` (`system` actor, no request id,
  fresh trace id).
- `launcher.rs`: `launch()` entrypoint.
- `driver/`: external mechanism/connection setup.
- `infrastructure/`: builds adapters over drivers.
- `application/`: builds usecase instances over infrastructure.
- `presentation/`: builds the HTTP router over application.
- `lifecycle/`: driver start/stop, migrations, server serving/shutdown, `LaunchError`.

Wiring is explicit and acyclic: drivers → infrastructure → application → presentation.
Constructors receive trait objects via `Arc`, so tests can replace capture adapters
(mailers/avatar) while reusing real wiring.

#### Driver

Files in `src/composition/driver/` own all connectivity/resource acquisition:

- `logger.rs`: builds `WriterLogger` from `AppEnv` logger format/level.
- `postgres.rs`: `PostgresDriver` builds `PgConnectOptions` (SSL mode, app name,
  statement logging disabled), opens a pool, optionally creates the configured DB
  through maintenance databases (`postgres`, `template1`) when
  `postgres_create_database` is true, logs database confirmation/creation, exposes
  `pool()`, and closes with a shutdown deadline.
- `cache.rs`: selects `MokaCache` or `RedisCache`. For Redis it parses URL, applies
  optional password and configured database index, builds the client, creates the
  `ConnectionManager`, then constructs `RedisCache` synchronously with the connection.
  Infrastructure `RedisCache` must not build connections.
- `s3.rs`: when S3 is enabled, builds private `client` + public `signer` S3 clients
  with path-style addressing, confirms/creates the bucket (handling not-found and
  already-owned/existing cases), and returns `Option<S3Driver>`. Disabled when
  `MAYOTEE_BE_S3_URI` is empty.
- `mailer.rs`: delegates to `infrastructure::messaging::build`; returns configured
  SMTP mailers or disabled adapters.
- `driver.rs`: `Drivers::connect` opens Postgres, cache, optional S3, and mailers in
  order and stores logger + all resources; `Drivers::shutdown` closes drivers;
  `DriverError` maps failures to safe messages with sources.

#### Application

`src/composition/application/wiring.rs` defines `Application` (all usecase trait
objects used by presentation) and `build(infrastructure, logger, env)`. It constructs:

- utility adapters: `PgTransactor`, `BcryptPassword`, `JwtToken`, `Sha256ApiKey`,
  `ContextPermission`, `UuidContextFactory`, and `AppContextCreator`;
- all usecase implementations, passing shared `Arc` clones and runtime durations
  (`auth_bcrypt_cost`, token TTLs, OTP expiry/resend intervals) from `AppEnv`.

#### Infrastructure

`src/composition/infrastructure/wiring.rs` defines `Infrastructure` (concrete pool +
all adapter trait objects needed by usecases) and `build(drivers, env)`. It wires:

- Postgres repositories over `drivers.postgres.pool()`;
- cached permission list + `CachedRolePermission` decorator with
  `env.cache_namespace` and `cache_list_ttl`;
- typed cache decorators with namespace + configured TTLs;
- `S3AvatarStorage` when object storage driver exists, otherwise
  `DisabledAvatarStorage`;
- `HmacSha256Otp` with `email_verif_otp_secret`;
- mailers from drivers;
- regex request validators with logger.

#### Presentation

`src/composition/presentation/wiring.rs` defines `Presentation { http }` and
`build(application, app_info, env)`. It clones all application usecase trait objects
into `presentation::http::Dependencies` and passes `HttpConfig` (public API base URL,
CORS origins), returning the assembled Axum router.

#### Lifecycle

- `lifecycle/driver.rs`: `start_drivers` connects drivers; `stop_drivers` closes them
  within `shutdown_timeout`, preserving the first failure and warning if pool close
  fails after serving succeeded.
- `lifecycle/migration.rs`: `apply_migrations` runs embedded
  `sqlx::migrate!("./database/migrations")` against the Postgres pool.
- `lifecycle/server.rs`: `serve` binds both HTTP and gRPC listeners, logs both
  addresses, runs both servers with a shared watch-based graceful shutdown, awaits
  either server completion or shutdown signal, drains within `shutdown_timeout`, and
  aborts on drain timeout. `shutdown_signal` handles Ctrl-C and Unix SIGTERM.
- `lifecycle/mod.rs`: `LaunchError` variants and safe `Display`/`source` mapping.

#### Launcher

`composition::launcher::launch()` is the whole startup/shutdown flow:

1. Load `AppEnv` with `config::env::load()`; on failure print a safe message to stderr
   (no logger yet) and return `ExitCode::FAILURE`.
2. Build logger from env.
3. Start drivers via lifecycle.
4. Build infrastructure → application → presentation.
5. Apply migrations, then serve HTTP until shutdown signal.
6. Stop drivers within deadline.
7. Report success/failure through logger with `startup_context()` and collapsed error
   chain; return exit code.

`src/main.rs` is intentionally two lines: `backend::composition::launch().await`.

## Database

- PostgreSQL schema migrations live in `database/migrations/` and are embedded at
  compile time by `sqlx::migrate!("./database/migrations")`.
- Current migrations:
  - `000001_create_extensions`: creates `pg_trgm` and `timescaledb` extensions.
  - `000002_create_users_auths`: creates `roles`, `permissions`, `users`,
    `role_permission`, `base_auths`, `api_keys`, `email_verifications`,
    `password_resets` with indexes, constraints, and comments.
  - `000003_seed_default_accounts`: seeds the full permission catalog, `admin`
    and default `user` roles, all grants for the administrator, and the
    `Default Admin` / `Default User` credential accounts with bcrypt hashes. The
    plaintext bootstrap passwords are not stored in the repository.
- There is no `database/seeds/` directory. Production seed data is owned by the
  numbered migrations above; integration fixtures insert their own data after
  resetting the seeded rows.
- ERD documentation lives in `docs/erd/`: `main.dbml` declares the project and all
  relationships via `use * from './00001_users_and_auths'`; the numbered file declares
  tables/indexes; `main.dbdiagram` is a diagram artifact. Keep notes on tables aligned
  with actual behavior because they record rules the schema cannot express.
- Never edit an applied migration; SQLx records checksums and will refuse to run.
  Add a new numbered migration for schema changes and a matching `down` migration.
- Schema invariants:
  - At most one `roles` row with `is_default = TRUE` via partial unique index
    `uq_roles_is_default`.
  - `roles.slug`, `permissions.slug`, `role_permission(role_id, permission_id)`,
    `base_auths.user_id`, `base_auths.username`, `base_auths.email`,
    `api_keys(user_id, name)`, `api_keys.hashed_key`,
    `email_verifications.user_id`, `email_verifications.session_id`,
    `password_resets.user_id`, and `password_resets.session_id` are unique.
  - One credential row per user; one active email-verification row per user; one
    active password-reset row per user.
  - Deleting a user is restricted while base_auths/API keys exist
    (`RESTRICT`), so application code explicitly deletes base auth/API keys first in
    a transaction. `users.role_id`, `role_permission` roles/permissions, and
    credentials/challenges have the FK rules declared in `000002` and the ERD.
  - `users.avatar_path` stores an object key (never a URL/credentials).
  - `base_auths.email` is nullable and unique; only verified emails can be used for
    sign-in/password recovery.
  - Audit columns (`created_at`, `updated_at`, `created_by`, `updated_by`) follow the
    existing conventions; timestamps are `TIMESTAMPTZ`.
- Migration integration tests verify idempotence and required tables. Repository
  integration tests exercise real SQL constraints and error mapping.
- SQLx errors are classified by constraint name in
  `infrastructure/repository/shared/error.rs`; when adding/changing constraints, update
  that mapping and its tests.

## Development Guide

- **Runtime/toolchain:** Rust edition 2024, crate name `backend`, binary
  `/usr/local/bin/mayotee-backend` in the container, HTTP default `0.0.0.0:8080`, gRPC
  default `0.0.0.0:9090`.
- **Formatting/linting:** run `cargo fmt --check` and `cargo check --all-targets`
  before claiming completion. `cargo fmt` is rustfmt default style; imports are
  grouped by rustfmt/edition 2024.
- **Tests:**
  - `cargo test` runs library, unit, and integration targets.
  - `cargo test --test unit` runs the unit suite; it does not require external
    services.
  - `cargo test --test integration` requires real PostgreSQL/Redis configured in
    ignored `backend/.env.integration`.
- **Configuration:** copy `.env.example` for local/container settings; `.env` is
  ignored and loaded by `config::env::load()` from the working directory. Process
  environment overrides `.env` values for `load()`; `config::env::load_file(path)`
  is file-only for deterministic tests. Keys use the `MAYOTEE_BE_` prefix. Add new
  settings to: `domain/models/app/env.rs` (`AppEnv`), `config/env.rs` (constants,
  defaults, parsing), `infrastructure/validator/env.rs` (validation/normalization),
  `.env.example`, and tests.
- **Optional features:** leave `MAYOTEE_BE_S3_URI` empty to use disabled avatar storage;
  leave SMTP server empty to use disabled mailers. Do not add debug `Debug` derives to
  config/secret-bearing structs.
- **HTTP/OpenAPI:** every new handler must have `#[utoipa::path(...)]` metadata and be
  registered through `OpenApiRouter` routes; add matching request/response structs
  and a sibling `*_err.rs` mapper. Keep `/v1/openapi.json` valid and accurate.
- **Permissions:** define new slugs in
  `domain/models/permissions/slug.rs` and group membership in
  `domain/models/permissions/group.rs`; application re-exports via
  `application/shared/permissions.rs`. Guard with `authorization_error` using slug
  constants. Seed/provision matching database rows where deployment data requires it.
- **Caching:** use a `Cache` adapter only through typed cache decorators; prefix keys
  with configured namespace; keep TTL kind accurate; invalidate exact digest entries
  on API-key mutations/user changes and use permission-list generation invalidation
  on grant/revoke. Never cache uncommitted values.
- **Database:** parameterize all SQL, keep QueryBuilder filters/counts aligned, use
  optional transaction context for any repository method participating in a
  transaction, and map new constraint names in `shared/error.rs`.
- **Docker:** `backend/Dockerfile` is a multi-stage Rust 1.99-slim-bookworm build
  producing a bookworm-slim runtime with CA certificates/curl, non-root user
  `mayotee` (uid 10001), and `/usr/local/bin/mayotee-backend`. Because the backend
  depends on the `../proto` crate, Compose builds from the monorepo root context; the
  build copies `proto/`, `backend/database/`, and `backend/src/` so generated code and
  migrations embed. Runtime exposes HTTP `8080` and gRPC `9090`.
  `backend/docker-compose.yaml` reads `.env`, maps
  `${DOCKER_COMPOSE_HOST_PORT:-12501}:8080` and
  `${DOCKER_COMPOSE_GRPC_HOST_PORT:-12502}:9090`, names the container
  `${DOCKER_COMPOSE_CONTAINER_NAME:-mayotee-backend}`, and joins the shared
  external Docker network `mate-net`. Root `.dockerignore` excludes build/env/tests/
  node_modules. Validate with `docker compose -f backend/docker-compose.yaml config`.
- **Proto generation:** `.proto` sources live under `proto/mayotee/v1/` with modular
  model files under `proto/mayotee/v1/models/`; never put all shared models in one
  file. Run `make -C proto lint` and `make -C proto generate`; generated Rust and
  TypeScript are committed under `proto/gen/rust` and `proto/gen/ts`. Build the TS
  package with `pnpm --dir proto install --frozen-lockfile && pnpm --dir proto build`;
  check the Rust crate with `cargo check --manifest-path proto/Cargo.toml`.
- **Style/behavior conventions:** reusable doc comments explain invariants and
  boundaries (why), not line-by-line narration (what); errors carry stable uppercase
  diagnostic codes and safe messages; use `Meta` structured logging; prefer explicit
  conversions between domain/application/presentation types; keep adapter DTOs
  private to their adapter; no phone fields.

## Testing

Test tree layout (mirrors `src/` modules; each suite is a single Cargo test target):

```
tests/
  unit/main.rs            single unit target: mod mock via #[path], mod application/config/domain/infrastructure/presentation
  mock/                   shared reusable mocks, direct .rs files (no nested mock.rs files)
    support/              fixtures + HTTP harness
    application/          mocks for usecase traits
    infrastructure/       mocks for repository/caching/messaging/storage/utility/validator
  integration/
    main.rs               single integration target
    support/              config, runtime, database, fixtures, capture, http
    application/          real-flow usecase tests (transactions, API keys, email/reset flows)
    infrastructure/       postgres repository/migration + caching/redis tests
    composition/          wiring smoke tests
    presentation/         end-to-end HTTP flows
```

### Unit tests

- `tests/unit/main.rs` enables `mod mock` once and declares mirrored test modules
  (`application/`, `config/`, `domain/`, `infrastructure/`, `presentation/`). Keep
  test module paths aligned with `src/` paths and file names.
- Mocks live under `tests/mock/` mirroring source structure as direct `.rs` files
  (e.g. `tests/mock/infrastructure/repository/user.rs`), not nested `mock.rs` files.
  They record calls/inputs and expose result setters/queues (`push_*`, `*_result`,
  `calls()`) so tests can assert both behavior and dependency interaction.
- Shared fixtures (`tests/mock/support/fixtures.rs`) make entities/contexts; shared
  HTTP harness (`tests/mock/support/http.rs`) constructs the real router with mock
  usecases and asserts middleware/status/body behavior.
- `config` tests use `config::env::from_sources` with injected lookup/value maps, never
  mutate process-global env. Test parsing, defaults, overrides, validation error field
  names, Redis password/database/namespace, and normalization.
- Cover happy paths plus authorization, validation, error mapping, cache
  invalidation, transaction participation, and sensitive-value handling.

### Integration tests

- The suite loads **only** `backend/.env.integration` through
  `config::env::load_file` (process env does not override it). That file is ignored;
  never print or commit its secrets.
- `tests/integration/support/config.rs` enforces safety: PostgreSQL database name
  ends with `_test`, `postgres_create_database = false`, cache namespace root ends
  with `_test`. It also overrides HTTP address to port 0, bcrypt cost to 4, short
  shutdown timeout, and clears S3/SMTP settings so core flows use capture adapters
  for mail and avatar storage. No real SMTP/S3 calls are made in core flow tests.
- All integration resource names use a `_test` suffix. S3 buckets use hyphen
  (`mayotee-test`) because the S3 validator and S3 naming rules reject underscores;
  object prefixes use `_test` (`avatars_test`, `/storage_test`).
- `support/runtime.rs`: `begin()` acquires a static Tokio mutex (serializes tests),
  connects fresh `Drivers` per test, applies migrations, truncates domain tables, and
  builds real infrastructure/application/presentation with capture mailers/avatar.
  Keep the lock guard last so connections drop before the next test resets shared
  state.
- `support/database.rs`: resets with `TRUNCATE` of the eight domain tables (restart
  identity, cascade) and scans/deletes only keys matching `{cache_namespace}:*` via
  Redis `SCAN` + `DEL`. Never `FLUSHDB`/`FLUSHALL`. Test Redis connections apply
  configured password and database.
- `support/fixtures.rs`: seeds roles/permissions/grants/users/credentials and contexts.
  `support/http.rs`: sends requests through the real router and provides sign-in
  helper.
- Tests currently cover: migrations/idempotence, Postgres repository contracts and
  SQL constraint mapping, transactions/rollback and delete cleanup, API-key
  lifecycle/cache invalidation over real Redis namespace/database, session auth and
  refresh/whoami, email verification/password reset/account email changes, HTTP
  sign-in/admin CRUD/role permissions/profile/avatar flows, gRPC auth/metadata parity,
  profile/admin/avatar/email/password-reset flows using generated tonic clients over
  a real listener, and composition/OpenAPI wiring smoke behavior.
- When adding integration tests, use a fresh `runtime::begin()` context, assert
  against real effects (rows/cache/HTTP responses), and avoid assuming execution order
  between tests.
