import type {
	ChangePasswordRequest,
	ProfilePasswordApi
} from '../../../domain/contracts/api/profile/password';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { ProfilePasswordUsecase } from '../../../domain/usecases/api/profile/password';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class PasswordManagement implements ProfilePasswordUsecase {
	private readonly client: ProfilePasswordApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: ProfilePasswordApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	change(input: ChangePasswordRequest): Promise<void> {
		const TAG = 'application/api/profile/password/change';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to change the password',
			operation: (context) => this.client.change(context, input),
			onSuccess: (context) => logSuccess(this.logger, context, TAG, 'password changed')
		});
	}
}
