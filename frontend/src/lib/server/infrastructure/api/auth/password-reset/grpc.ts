import type { Client } from '@connectrpc/connect';
import { AuthPasswordResetService } from '@mayotee/proto/mayotee/v1/auth/password_reset_pb';

import type {
	AuthPasswordResetApi,
	CompletePasswordResetRequest,
	PasswordResetChallengeResponse,
	RequestPasswordResetRequest,
	ResendPasswordResetRequest,
	VerifyPasswordResetRequest
} from '../../../../domain/contracts/api/auth/password-reset';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';
import { mapPasswordResetChallenge, requiredProto } from '../../shared/grpc-mapper';

export class GrpcAuthPasswordResetApi implements AuthPasswordResetApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof AuthPasswordResetService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(AuthPasswordResetService);
	}

	request(
		context: AppContext,
		input: RequestPasswordResetRequest
	): Promise<PasswordResetChallengeResponse> {
		const TAG = 'infrastructure/api/grpc/auth/password_reset/request';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.request(
					{ identifier: input.identifier },
					this.grpc.options(context)
				);
				return mapPasswordResetChallenge(requiredProto(response.challenge, 'challenge'));
			})
		);
	}

	resend(
		context: AppContext,
		input: ResendPasswordResetRequest
	): Promise<PasswordResetChallengeResponse> {
		const TAG = 'infrastructure/api/grpc/auth/password_reset/resend';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.resend(
					{ sessionId: input.session_id },
					this.grpc.options(context)
				);
				return mapPasswordResetChallenge(requiredProto(response.challenge, 'challenge'));
			})
		);
	}

	verify(context: AppContext, input: VerifyPasswordResetRequest): Promise<void> {
		const TAG = 'infrastructure/api/grpc/auth/password_reset/verify';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.verify(
					{ sessionId: input.session_id, otp: input.otp },
					this.grpc.options(context)
				);
			})
		);
	}

	complete(context: AppContext, input: CompletePasswordResetRequest): Promise<void> {
		const TAG = 'infrastructure/api/grpc/auth/password_reset/complete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.complete(
					{ sessionId: input.session_id, newPassword: input.new_password },
					this.grpc.options(context)
				);
			})
		);
	}
}
