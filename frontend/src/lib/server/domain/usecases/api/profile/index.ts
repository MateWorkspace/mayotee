import type { ProfileAccountUsecase } from './account';
import type { ProfileApiKeyUsecase } from './api-key';
import type { ProfileAvatarUsecase } from './avatar';
import type { ProfileEmailVerificationUsecase } from './email-verify';
import type { ProfilePasswordUsecase } from './password';

export type { ProfileAccountUsecase } from './account';
export type { ProfileApiKeyUsecase } from './api-key';
export type { ProfileAvatarUsecase } from './avatar';
export type { ProfileEmailVerificationUsecase } from './email-verify';
export type { ProfilePasswordUsecase } from './password';

export interface ProfileUsecase {
	account: ProfileAccountUsecase;
	password: ProfilePasswordUsecase;
	avatar: ProfileAvatarUsecase;
	email_verify: ProfileEmailVerificationUsecase;
	api_key: ProfileApiKeyUsecase;
}
