import type {
	ChangePasswordRequest,
	ProfilePasswordApi
} from '../../../../domain/contracts/api/profile/password';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpProfilePasswordApi implements ProfilePasswordApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	change(context: AppContext, input: ChangePasswordRequest): Promise<void> {
		const TAG = 'infrastructure/api/http/profile/password/change';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.put<void>(context, 'v1/profile/password', input)
		);
	}
}
