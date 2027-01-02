import type { SessionState } from '#lib/server/domain/models/app/session';
import type { RequestUsecases } from '#lib/server/composition/application';

declare global {
	namespace App {
		interface Locals {
			session: SessionState;
			/** Server-only request-scoped usecases. Never passed to Svelte components. */
			usecases: RequestUsecases;
		}
	}
}

export {};
