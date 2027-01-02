import type { AvatarResponse, UploadAvatarRequest } from '../../../contracts/api/profile/avatar';

export interface ProfileAvatarUsecase {
	upload(input: UploadAvatarRequest): Promise<AvatarResponse>;
	remove(): Promise<void>;
}
