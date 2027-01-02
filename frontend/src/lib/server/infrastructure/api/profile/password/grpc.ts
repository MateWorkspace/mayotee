import type { Client } from '@connectrpc/connect';
import { ProfilePasswordService } from '@mayotee/proto/mayotee/v1/profile/password_pb';

import type {
	ChangePasswordRequest,
	ProfilePasswordApi
} from '../../../../domain/contracts/api/profile/password';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';

export class GrpcProfilePasswordApi implements ProfilePasswordApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof ProfilePasswordService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(ProfilePasswordService);
	}

	change(context: AppContext, input: ChangePasswordRequest): Promise<void> {
		const TAG = 'infrastructure/api/grpc/profile/password/change';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.change(
					{
						currentPassword: input.current_password,
						newPassword: input.new_password
					},
					this.grpc.options(context)
				);
			})
		);
	}
}
