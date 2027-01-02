import type {
	AccountResponse,
	ProfileAccountApi,
	UpdateAccountRequest
} from '../../../../domain/contracts/api/profile/account';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpProfileAccountApi implements ProfileAccountApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	get(context: AppContext): Promise<AccountResponse> {
		const TAG = 'infrastructure/api/http/profile/account/get';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<AccountResponse>(context, 'v1/profile')
		);
	}

	update(context: AppContext, input: UpdateAccountRequest): Promise<AccountResponse> {
		const TAG = 'infrastructure/api/http/profile/account/update';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.patch<AccountResponse>(context, 'v1/profile', input)
		);
	}
}
