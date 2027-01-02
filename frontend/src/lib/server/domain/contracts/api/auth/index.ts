import type { AuthPasswordResetApi } from './password-reset';
import type { AuthSessionApi } from './session';

export * from './password-reset';
export * from './session';

export interface AuthApi {
	session: AuthSessionApi;
	password_reset: AuthPasswordResetApi;
}
