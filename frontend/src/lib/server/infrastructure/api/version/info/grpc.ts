import type { Client } from '@connectrpc/connect';
import { VersionService } from '@mayotee/proto/mayotee/v1/misc/version_pb';

import type { VersionApi, VersionResponse } from '../../../../domain/contracts/api/version/info';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';

export class GrpcVersionApi implements VersionApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof VersionService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(VersionService);
	}

	get(context: AppContext): Promise<VersionResponse> {
		const TAG = 'infrastructure/api/grpc/version/info/get';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.get({}, this.grpc.options(context));
				return { name: response.name, version: response.version };
			})
		);
	}
}
