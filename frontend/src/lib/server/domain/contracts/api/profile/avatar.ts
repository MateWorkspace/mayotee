import type { AppContext } from '../../../models/app/context';

export interface UploadAvatarRequest {
	content: Uint8Array;
	content_type: string;
}

export interface AvatarResponse {
	/** Presigned, short-lived, and regenerated on every upload. */
	url: string;
}

export interface ProfileAvatarApi {
	upload(context: AppContext, input: UploadAvatarRequest): Promise<AvatarResponse>;
	remove(context: AppContext): Promise<void>;
}
