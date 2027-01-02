import type { AuthPasswordResetApi } from './password_reset';
import type { AuthSessionApi } from './session';

export * from './password_reset';
export * from './session';

export interface AuthApi {
	session: AuthSessionApi;
	password_reset: AuthPasswordResetApi;
}
