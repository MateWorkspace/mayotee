import type { Client } from '@connectrpc/connect';
import { ProfileAccountService } from '@mayotee/proto/mayotee/v1/profile/account_pb';

import type {
	AccountResponse,
	ProfileAccountApi,
	UpdateAccountRequest
} from '../../../../domain/contracts/api/profile/account';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';
import { mapAccount, requiredProto } from '../../shared/grpc-mapper';

export class GrpcProfileAccountApi implements ProfileAccountApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof ProfileAccountService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(ProfileAccountService);
	}

	get(context: AppContext): Promise<AccountResponse> {
		const TAG = 'infrastructure/api/grpc/profile/account/get';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.get({}, this.grpc.options(context));
				return mapAccount(requiredProto(response.account, 'account'));
			})
		);
	}

	update(context: AppContext, input: UpdateAccountRequest): Promise<AccountResponse> {
		const TAG = 'infrastructure/api/grpc/profile/account/update';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.update(
					{
						name: input.name ?? undefined,
						bio: input.bio ?? undefined,
						username: input.username ?? undefined,
						email: input.email ?? undefined,
						clearEmail: input.clear_email ?? false
					},
					this.grpc.options(context)
				);
				return mapAccount(requiredProto(response.account, 'account'));
			})
		);
	}
}
