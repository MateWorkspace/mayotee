import type { ContextFactory } from '../../domain/contracts/utility/context';
import type { AppContext } from '../../domain/models/app/context';
import type { Session } from '../../domain/models/app/session';

/** Request-scoped context cache. Kept internal to application/session. */
export class SessionContextCache {
	private readonly factory: ContextFactory;
	private open_context: AppContext | undefined;
	private authenticated_context: AppContext | undefined;

	constructor(factory: ContextFactory) {
		this.factory = factory;
	}

	open(): AppContext {
		this.open_context ??= this.factory.create_with_request('open');
		return this.open_context;
	}

	provisional(access_token: string): AppContext {
		return this.factory.create_with_request('session', access_token);
	}

	set_authenticated(session: Session, access_token: string): AppContext {
		const context = this.factory.create_with_request(
			session.user.name,
			access_token,
			session.permissions
		);
		this.authenticated_context = context;
		return context;
	}

	current(): AppContext | null {
		return this.authenticated_context ?? null;
	}

	clear(): void {
		this.authenticated_context = undefined;
	}
}
