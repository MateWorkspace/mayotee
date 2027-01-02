import type { Client } from '@connectrpc/connect';
import { ProfileEmailVerificationService } from '@mayotee/proto/mayotee/v1/profile/email_verify_pb';

import type {
	EmailVerificationChallengeResponse,
	ProfileEmailVerificationApi,
	VerifyEmailRequest
} from '../../../../domain/contracts/api/profile/email-verify';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { GrpcClient } from '../../shared/grpc-client';
import { mapEmailVerificationChallenge, requiredProto } from '../../shared/grpc-mapper';

export class GrpcProfileEmailVerificationApi implements ProfileEmailVerificationApi {
	private readonly grpc: GrpcClient;
	private readonly logger: Logger;
	private readonly client: Client<typeof ProfileEmailVerificationService>;

	constructor(grpc: GrpcClient, logger: Logger) {
		this.grpc = grpc;
		this.logger = logger;
		this.client = grpc.client(ProfileEmailVerificationService);
	}

	send(context: AppContext): Promise<EmailVerificationChallengeResponse> {
		const TAG = 'infrastructure/api/grpc/profile/email_verify/send';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				const response = await this.client.send({}, this.grpc.options(context));
				return mapEmailVerificationChallenge(requiredProto(response.challenge, 'challenge'));
			})
		);
	}

	verify(context: AppContext, input: VerifyEmailRequest): Promise<void> {
		const TAG = 'infrastructure/api/grpc/profile/email_verify/verify';
		return withApiLogging(this.logger, context, TAG, () =>
			this.grpc.call(async () => {
				await this.client.verify(
					{ sessionId: input.session_id, otp: input.otp },
					this.grpc.options(context)
				);
			})
		);
	}
}
