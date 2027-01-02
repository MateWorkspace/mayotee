/**
 * Request-scoped metadata propagated through contracts and usecases.
 *
 * `actor` is an opaque caller label. `requestId` may be absent for contexts
 * created outside a request. `traceId` is the service-local trace identifier.
 * `access_token` is present only after a successful access-token validation.
 * `permissions` carries the permission slugs resolved for the active request.
 */
export interface AppContext {
	actor?: string;
	requestId?: string | null;
	traceId: string;
	access_token?: string;
	permissions: readonly string[];
}
