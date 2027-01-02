import type { ProfileAccountApi } from './account';
import type { ProfileApiKeyApi } from './api-key';
import type { ProfileAvatarApi } from './avatar';
import type { ProfileEmailVerificationApi } from './email-verify';
import type { ProfilePasswordApi } from './password';

export * from './account';
export * from './api-key';
export * from './avatar';
export * from './email-verify';
export * from './password';

export interface ProfileApi {
	account: ProfileAccountApi;
	password: ProfilePasswordApi;
	avatar: ProfileAvatarApi;
	email_verify: ProfileEmailVerificationApi;
	api_key: ProfileApiKeyApi;
}
