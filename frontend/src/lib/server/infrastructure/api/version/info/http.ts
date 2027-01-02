import type { VersionApi, VersionResponse } from '../../../../domain/contracts/api/version/info';
import type { Logger } from '../../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../../domain/models/app/context';
import { withApiLogging } from '../../shared/with-api-logging';
import type { HttpClient } from '../../shared/http-client';

export class HttpVersionApi implements VersionApi {
	private readonly http: HttpClient;
	private readonly logger: Logger;

	constructor(http: HttpClient, logger: Logger) {
		this.http = http;
		this.logger = logger;
	}

	get(context: AppContext): Promise<VersionResponse> {
		const TAG = 'infrastructure/api/http/version/info/get';
		return withApiLogging(this.logger, context, TAG, () =>
			this.http.get<VersionResponse>(context, 'v1/version')
		);
	}
}
