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
import type { HttpClient } from '../../shared/http-client';

export class HttpAuthPasswordResetApi implements AuthPasswordResetApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	request(
		context: AppContext,
		input: RequestPasswordResetRequest
	): Promise<PasswordResetChallengeResponse> {
		const TAG = 'infrastructure/api/http/auth/password_reset/request';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<PasswordResetChallengeResponse>(context, 'v1/auth/password-reset', input)
		);
	}

	resend(
		context: AppContext,
		input: ResendPasswordResetRequest
	): Promise<PasswordResetChallengeResponse> {
		const TAG = 'infrastructure/api/http/auth/password_reset/resend';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<PasswordResetChallengeResponse>(
				context,
				'v1/auth/password-reset/resend',
				input
			)
		);
	}

	verify(context: AppContext, input: VerifyPasswordResetRequest): Promise<void> {
		const TAG = 'infrastructure/api/http/auth/password_reset/verify';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<void>(context, 'v1/auth/password-reset/verify', input)
		);
	}

	complete(context: AppContext, input: CompletePasswordResetRequest): Promise<void> {
		const TAG = 'infrastructure/api/http/auth/password_reset/complete';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<void>(context, 'v1/auth/password-reset/complete', input)
		);
	}
}
