import type {
	EmailVerificationChallengeResponse,
	ProfileEmailVerificationApi,
	VerifyEmailRequest
} from '../../../domain/contracts/api/profile/email-verify';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { ProfileEmailVerificationUsecase } from '../../../domain/usecases/api/profile/email-verify';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class EmailVerificationManagement implements ProfileEmailVerificationUsecase {
	private readonly client: ProfileEmailVerificationApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(
		client: ProfileEmailVerificationApi,
		contexts: SessionContextUsecase,
		logger: Logger
	) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	send(): Promise<EmailVerificationChallengeResponse> {
		const TAG = 'application/api/profile/email_verify/send';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to send an email verification code',
			operation: (context) => this.client.send(context),
			onSuccess: (context, challenge) =>
				logSuccess(this.logger, context, TAG, 'email verification code requested', {
					expires_in_seconds: challenge.expires_in_seconds
				})
		});
	}

	verify(input: VerifyEmailRequest): Promise<void> {
		const TAG = 'application/api/profile/email_verify/verify';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to verify the email address',
			operation: (context) => this.client.verify(context, input),
			onSuccess: (context) => logSuccess(this.logger, context, TAG, 'email address verified')
		});
	}
}
