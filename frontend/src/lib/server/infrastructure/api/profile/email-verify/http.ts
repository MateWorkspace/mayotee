import type {
	EmailVerificationChallengeResponse,
	ProfileEmailVerificationApi,
	VerifyEmailRequest
} from '../../../../domain/contracts/api/profile/email-verify';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpProfileEmailVerificationApi implements ProfileEmailVerificationApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	send(context: AppContext): Promise<EmailVerificationChallengeResponse> {
		const TAG = 'infrastructure/api/http/profile/email_verify/send';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<EmailVerificationChallengeResponse>(context, 'v1/profile/email/verification')
		);
	}

	verify(context: AppContext, input: VerifyEmailRequest): Promise<void> {
		const TAG = 'infrastructure/api/http/profile/email_verify/verify';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<void>(context, 'v1/profile/email/verification/verify', input)
		);
	}
}
