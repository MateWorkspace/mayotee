import type { AppContext } from '../../models/app/context';

/** Internal request context construction. Never exposed to Svelte code. */
export interface SessionContextUsecase {
	/** A context with no identity for public API calls. */
	open(): AppContext;

	/** The authenticated context, resolving or renewing the session if needed. */
	authenticated(): Promise<AppContext>;
}
