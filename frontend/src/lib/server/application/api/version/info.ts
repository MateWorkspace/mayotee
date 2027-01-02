import type { VersionApi, VersionResponse } from '../../../domain/contracts/api/version/info';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { VersionUsecase } from '../../../domain/usecases/api/version/info';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { runApiOperation } from '../../shared/run-api-operation';

export class VersionManagement implements VersionUsecase {
	private readonly client: VersionApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: VersionApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	get(): Promise<VersionResponse> {
		const TAG = 'application/api/version/info/get';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: false,
			tag: TAG,
			failureMessage: 'failed to read the version',
			operation: (context) => this.client.get(context)
		});
	}
}
