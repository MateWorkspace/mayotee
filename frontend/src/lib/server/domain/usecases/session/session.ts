import type { SignInRequest } from '../../contracts/api/auth/session';
import type { Session, SessionState } from '../../models/app/session';
import type { SessionContextUsecase } from './context';

/** Session lifecycle. Context construction is handled internally. */
export interface SessionUsecase {
	/** Resolve the current request's session state. */
	read(): Promise<SessionState>;

	/** Exchange credentials for a session and persist the token pair. */
	sign_in(input: SignInRequest): Promise<Session>;

	/** Renew the pair, or return null when the refresh token is rejected. */
	refresh(): Promise<Session | null>;

	/** Re-read the caller's live identity and permissions. */
	whoami(): Promise<Session>;

	/** The caller's current permission slugs, or an empty list when anonymous. */
	permissions(): Promise<readonly string[]>;

	/** True when the current session holds the permission. */
	has_permission(permission: string): Promise<boolean>;

	/** True when the current session holds at least one listed permission. */
	has_any_permission(permissions: readonly string[]): Promise<boolean>;

	/** Internal context factory used by API usecases. */
	context(): SessionContextUsecase;
}
