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
import type { HttpClient } from '../../shared/http-client';

export class HttpAuthSessionApi implements AuthSessionApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	sign_in(context: AppContext, input: SignInRequest): Promise<SessionResponse> {
		const TAG = 'infrastructure/api/http/auth/session/sign_in';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<SessionResponse>(context, 'v1/auth/sign-in', input)
		);
	}

	refresh(context: AppContext, input: RefreshRequest): Promise<SessionResponse> {
		const TAG = 'infrastructure/api/http/auth/session/refresh';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.post<SessionResponse>(context, 'v1/auth/refresh', input)
		);
	}

	whoami(context: AppContext): Promise<WhoamiResponse> {
		const TAG = 'infrastructure/api/http/auth/session/whoami';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<WhoamiResponse>(context, 'v1/auth/me')
		);
	}
}
