import type {
	AuthPasswordResetApi,
	CompletePasswordResetRequest,
	PasswordResetChallengeResponse,
	RequestPasswordResetRequest,
	ResendPasswordResetRequest,
	VerifyPasswordResetRequest
} from '../../../domain/contracts/api/auth/password-reset';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { PasswordResetUsecase } from '../../../domain/usecases/api/auth/password-reset';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class PasswordResetManagement implements PasswordResetUsecase {
	private readonly client: AuthPasswordResetApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: AuthPasswordResetApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	request(input: RequestPasswordResetRequest): Promise<PasswordResetChallengeResponse> {
		const TAG = 'application/api/auth/password_reset/request';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: false,
			tag: TAG,
			failureMessage: 'failed to request a password reset code',
			operation: (context) => this.client.request(context, input),
			onSuccess: (context, challenge) =>
				logSuccess(this.logger, context, TAG, 'password reset code requested', {
					expires_in_seconds: challenge.expires_in_seconds
				})
		});
	}

	resend(input: ResendPasswordResetRequest): Promise<PasswordResetChallengeResponse> {
		const TAG = 'application/api/auth/password_reset/resend';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: false,
			tag: TAG,
			failureMessage: 'failed to resend a password reset code',
			operation: (context) => this.client.resend(context, input),
			onSuccess: (context, challenge) =>
				logSuccess(this.logger, context, TAG, 'password reset code resent', {
					expires_in_seconds: challenge.expires_in_seconds
				})
		});
	}

	verify(input: VerifyPasswordResetRequest): Promise<void> {
		const TAG = 'application/api/auth/password_reset/verify';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: false,
			tag: TAG,
			failureMessage: 'failed to verify a password reset code',
			operation: (context) => this.client.verify(context, input),
			onSuccess: (context) => logSuccess(this.logger, context, TAG, 'password reset code verified')
		});
	}

	complete(input: CompletePasswordResetRequest): Promise<void> {
		const TAG = 'application/api/auth/password_reset/complete';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: false,
			tag: TAG,
			failureMessage: 'failed to complete a password reset',
			operation: (context) => this.client.complete(context, input),
			onSuccess: (context) => logSuccess(this.logger, context, TAG, 'password reset completed')
		});
	}
}
