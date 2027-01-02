import type { ProfileAccountApi } from './account';
import type { ProfileApiKeyApi } from './api_key';
import type { ProfileAvatarApi } from './avatar';
import type { ProfileEmailVerificationApi } from './email_verify';
import type { ProfilePasswordApi } from './password';

export * from './account';
export * from './api_key';
export * from './avatar';
export * from './email_verify';
export * from './password';

export interface ProfileApi {
	account: ProfileAccountApi;
	password: ProfilePasswordApi;
	avatar: ProfileAvatarApi;
	email_verify: ProfileEmailVerificationApi;
	api_key: ProfileApiKeyApi;
}
