import type { PasswordResetUsecase } from '../../../domain/usecases/api/auth/password-reset';

export { PasswordResetManagement } from './password-reset';

export interface AuthApplication {
	password_reset: PasswordResetUsecase;
}
