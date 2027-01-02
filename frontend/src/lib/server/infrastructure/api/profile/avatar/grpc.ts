import type { Client } from '@connectrpc/connect';
import { ProfileAvatarService } from '@mayotee/proto/mayotee/v1/profile/avatar_pb';

import type {
	AvatarResponse,
	ProfileAvatarApi,
	UploadAvatarRequest
} from '../../../../domain/contracts/api/profile/avatar';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';

export class GrpcProfileAvatarApi implements ProfileAvatarApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof ProfileAvatarService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(ProfileAvatarService);
	}

	upload(context: AppContext, input: UploadAvatarRequest): Promise<AvatarResponse> {
		const TAG = 'infrastructure/api/grpc/profile/avatar/upload';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.upload(
					{ content: input.content, contentType: input.content_type },
					this.grpc.options(context)
				);
				return { url: response.url };
			})
		);
	}

	remove(context: AppContext): Promise<void> {
		const TAG = 'infrastructure/api/grpc/profile/avatar/remove';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.remove({}, this.grpc.options(context));
			})
		);
	}
}
