import type {
	AvatarResponse,
	ProfileAvatarApi,
	UploadAvatarRequest
} from '../../../domain/contracts/api/profile/avatar';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { ProfileAvatarUsecase } from '../../../domain/usecases/api/profile/avatar';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class AvatarManagement implements ProfileAvatarUsecase {
	private readonly client: ProfileAvatarApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: ProfileAvatarApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	upload(input: UploadAvatarRequest): Promise<AvatarResponse> {
		const TAG = 'application/api/profile/avatar/upload';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to upload the avatar',
			operation: (context) => this.client.upload(context, input),
			onSuccess: (context) => logSuccess(this.logger, context, TAG, 'avatar uploaded')
		});
	}

	remove(): Promise<void> {
		const TAG = 'application/api/profile/avatar/remove';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to remove the avatar',
			operation: (context) => this.client.remove(context),
			onSuccess: (context) => logSuccess(this.logger, context, TAG, 'avatar removed')
		});
	}
}
