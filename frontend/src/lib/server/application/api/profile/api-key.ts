import type { PageQuery } from '../../../domain/contracts/api/common';
import type {
	ApiKeyListResponse,
	ApiKeyResponse,
	CreateOwnApiKeyRequest,
	IssuedApiKeyResponse,
	ProfileApiKeyApi,
	SetActiveRequest
} from '../../../domain/contracts/api/profile/api-key';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { ProfileApiKeyUsecase } from '../../../domain/usecases/api/profile/api-key';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class ProfileApiKeyManagement implements ProfileApiKeyUsecase {
	private readonly client: ProfileApiKeyApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: ProfileApiKeyApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	list(query?: PageQuery): Promise<ApiKeyListResponse> {
		const TAG = 'application/api/profile/api_key/list';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to list own api keys',
			operation: (context) => this.client.list(context, query)
		});
	}

	create(input: CreateOwnApiKeyRequest): Promise<IssuedApiKeyResponse> {
		const TAG = 'application/api/profile/api_key/create';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to issue an own api key',
			operation: (context) => this.client.create(context, input),
			onSuccess: (context, issued) =>
				logSuccess(this.logger, context, TAG, 'own api key issued', {
					api_key_id: issued.api_key.id
				})
		});
	}

	set_active(id: number, input: SetActiveRequest): Promise<ApiKeyResponse> {
		const TAG = 'application/api/profile/api_key/set_active';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to change an own api key state',
			operation: (context) => this.client.set_active(context, id, input),
			onSuccess: (context, key) =>
				logSuccess(this.logger, context, TAG, 'own api key state changed', {
					api_key_id: key.id,
					is_active: input.is_active
				})
		});
	}

	delete(id: number): Promise<void> {
		const TAG = 'application/api/profile/api_key/delete';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to delete an own api key',
			operation: (context) => this.client.delete(context, id),
			onSuccess: (context) =>
				logSuccess(this.logger, context, TAG, 'own api key deleted', {
					api_key_id: id
				})
		});
	}

	rotate(id: number): Promise<IssuedApiKeyResponse> {
		const TAG = 'application/api/profile/api_key/rotate';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to rotate an own api key',
			operation: (context) => this.client.rotate(context, id),
			onSuccess: (context, issued) =>
				logSuccess(this.logger, context, TAG, 'own api key rotated', {
					api_key_id: issued.api_key.id
				})
		});
	}
}
