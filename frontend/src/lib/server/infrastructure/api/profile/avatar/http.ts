import type {
	AvatarResponse,
	ProfileAvatarApi,
	UploadAvatarRequest
} from '../../../../domain/contracts/api/profile/avatar';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpProfileAvatarApi implements ProfileAvatarApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	upload(context: AppContext, input: UploadAvatarRequest): Promise<AvatarResponse> {
		const TAG = 'infrastructure/api/http/profile/avatar/upload';
		return withApiLogging(this.logger, context, TAG, () => {
			const form = new FormData();
			form.append(
				'avatar',
				new Blob([new Uint8Array(input.content)], { type: input.content_type }),
				'avatar'
			);
			return this.http.putForm<AvatarResponse>(context, 'v1/profile/avatar', form);
		});
	}

	remove(context: AppContext): Promise<void> {
		const TAG = 'infrastructure/api/http/profile/avatar/remove';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.delete<void>(context, 'v1/profile/avatar')
		);
	}
}
