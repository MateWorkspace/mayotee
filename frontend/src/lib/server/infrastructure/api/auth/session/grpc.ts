import type { Client } from '@connectrpc/connect';
import { AuthSessionService } from '@mayotee/proto/mayotee/v1/auth/session_pb';

import type {
	AuthSessionApi,
	RefreshRequest,
	SessionResponse,
	SignInRequest,
	WhoamiResponse
} from '../../../../domain/contracts/api/auth/session';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';
import { mapSessionSnapshot, mapSessionTokens, requiredProto } from '../../shared/grpc-mapper';

export class GrpcAuthSessionApi implements AuthSessionApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof AuthSessionService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(AuthSessionService);
	}

	sign_in(context: AppContext, input: SignInRequest): Promise<SessionResponse> {
		const TAG = 'infrastructure/api/grpc/auth/session/sign_in';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.signIn(
					{ username: input.username, password: input.password },
					this.grpc.options(context)
				);
				return mapSessionTokens(requiredProto(response.tokens, 'tokens'));
			})
		);
	}

	refresh(context: AppContext, input: RefreshRequest): Promise<SessionResponse> {
		const TAG = 'infrastructure/api/grpc/auth/session/refresh';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.refresh(
					{ refreshToken: input.refresh_token },
					this.grpc.options(context)
				);
				return mapSessionTokens(requiredProto(response.tokens, 'tokens'));
			})
		);
	}

	whoami(context: AppContext): Promise<WhoamiResponse> {
		const TAG = 'infrastructure/api/grpc/auth/session/whoami';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.whoAmI({}, this.grpc.options(context));
				return mapSessionSnapshot(requiredProto(response.snapshot, 'snapshot'));
			})
		);
	}
}
