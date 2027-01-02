import type { AppContext } from '../../models/app/context';

/**
 * Builds request-scoped context from transport-supplied actor, credential, and
 * permission values.
 *
 * The implementation generates a service-local trace ID and never derives it from
 * caller input.
 */
export interface ContextFactory {
	create(actor?: string, access_token?: string, permissions?: readonly string[]): AppContext;

	create_with_request(
		actor?: string,
		access_token?: string,
		permissions?: readonly string[]
	): AppContext;
}
