import type { ProfileAccountUsecase } from '../../../domain/usecases/api/profile/account';
import type { ProfileApiKeyUsecase } from '../../../domain/usecases/api/profile/api-key';
import type { ProfileAvatarUsecase } from '../../../domain/usecases/api/profile/avatar';
import type { ProfileEmailVerificationUsecase } from '../../../domain/usecases/api/profile/email-verify';
import type { ProfilePasswordUsecase } from '../../../domain/usecases/api/profile/password';

export { AccountManagement } from './account';
export { ProfileApiKeyManagement } from './api-key';
export { AvatarManagement } from './avatar';
export { EmailVerificationManagement } from './email-verify';
export { PasswordManagement } from './password';

export interface ProfileApplication {
	account: ProfileAccountUsecase;
	password: ProfilePasswordUsecase;
	avatar: ProfileAvatarUsecase;
	email_verify: ProfileEmailVerificationUsecase;
	api_key: ProfileApiKeyUsecase;
}
