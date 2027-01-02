import type {
	AccountResponse,
	ProfileAccountApi,
	UpdateAccountRequest
} from '../../../domain/contracts/api/profile/account';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { ProfileAccountUsecase } from '../../../domain/usecases/api/profile/account';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class AccountManagement implements ProfileAccountUsecase {
	private readonly client: ProfileAccountApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: ProfileAccountApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	get(): Promise<AccountResponse> {
		const TAG = 'application/api/profile/account/get';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to read the account',
			operation: (context) => this.client.get(context)
		});
	}

	update(input: UpdateAccountRequest): Promise<AccountResponse> {
		const TAG = 'application/api/profile/account/update';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to update the account',
			operation: (context) => this.client.update(context, input),
			onSuccess: (context, account) =>
				logSuccess(this.logger, context, TAG, 'account updated', {
					user_id: account.id
				})
		});
	}
}
