import type { PageQuery } from '../../../domain/contracts/api/common';
import type {
	AdminApiKeyApi,
	CreateApiKeyRequest,
	ListApiKeysQuery,
	SetApiKeyActiveRequest
} from '../../../domain/contracts/api/admin/api-key';
import type {
	ApiKeyListResponse,
	ApiKeyResponse,
	IssuedApiKeyResponse
} from '../../../domain/contracts/api/profile/api-key';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { AdminApiKeyUsecase } from '../../../domain/usecases/api/admin/api-key';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { logSuccess } from '../../shared/logging';
import { runApiOperation } from '../../shared/run-api-operation';

export class AdminApiKeyManagement implements AdminApiKeyUsecase {
	private readonly client: AdminApiKeyApi;
	private readonly contexts: SessionContextUsecase;
	private readonly logger: Logger;

	constructor(client: AdminApiKeyApi, contexts: SessionContextUsecase, logger: Logger) {
		this.client = client;
		this.contexts = contexts;
		this.logger = logger;
	}

	list(query?: ListApiKeysQuery): Promise<ApiKeyListResponse> {
		const TAG = 'application/api/admin/api_key/list';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to list api keys',
			operation: (context) => this.client.list(context, query)
		});
	}

	list_by_user(user_id: number, query?: PageQuery): Promise<ApiKeyListResponse> {
		const TAG = 'application/api/admin/api_key/list_by_user';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to list api keys for a user',
			operation: (context) => this.client.list_by_user(context, user_id, query)
		});
	}

	create(input: CreateApiKeyRequest): Promise<IssuedApiKeyResponse> {
		const TAG = 'application/api/admin/api_key/create';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to issue an api key',
			operation: (context) => this.client.create(context, input),
			onSuccess: (context, issued) =>
				logSuccess(this.logger, context, TAG, 'api key issued', {
					api_key_id: issued.api_key.id,
					user_id: issued.api_key.user_id
				})
		});
	}

	rotate(id: number): Promise<IssuedApiKeyResponse> {
		const TAG = 'application/api/admin/api_key/rotate';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to rotate an api key',
			operation: (context) => this.client.rotate(context, id),
			onSuccess: (context, issued) =>
				logSuccess(this.logger, context, TAG, 'api key rotated', {
					api_key_id: issued.api_key.id
				})
		});
	}

	set_active(id: number, input: SetApiKeyActiveRequest): Promise<ApiKeyResponse> {
		const TAG = 'application/api/admin/api_key/set_active';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to change an api key state',
			operation: (context) => this.client.set_active(context, id, input),
			onSuccess: (context, key) =>
				logSuccess(this.logger, context, TAG, 'api key state changed', {
					api_key_id: key.id,
					is_active: input.is_active
				})
		});
	}

	delete(id: number): Promise<void> {
		const TAG = 'application/api/admin/api_key/delete';
		return runApiOperation({
			logger: this.logger,
			contexts: this.contexts,
			authenticated: true,
			tag: TAG,
			failureMessage: 'failed to delete an api key',
			operation: (context) => this.client.delete(context, id),
			onSuccess: (context) =>
				logSuccess(this.logger, context, TAG, 'api key deleted', {
					api_key_id: id
				})
		});
	}
}
