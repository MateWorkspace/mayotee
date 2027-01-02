import { randomUUID } from 'node:crypto';

import type { ContextFactory } from '../../../domain/contracts/utility/context';
import type { AppContext } from '../../../domain/models/app/context';

/** Builds AppContext with a fresh service-local trace ID. */
export class UuidContextFactory implements ContextFactory {
	create(actor?: string, access_token?: string, permissions: readonly string[] = []): AppContext {
		return this.build(actor, null, access_token, permissions);
	}

	create_with_request(
		actor?: string,
		access_token?: string,
		permissions: readonly string[] = []
	): AppContext {
		return this.build(actor, randomUUID(), access_token, permissions);
	}

	private build(
		actor: string | undefined,
		requestId: string | null,
		access_token: string | undefined,
		permissions: readonly string[]
	): AppContext {
		return {
			actor,
			requestId,
			traceId: randomUUID(),
			access_token,
			permissions
		};
	}
}
