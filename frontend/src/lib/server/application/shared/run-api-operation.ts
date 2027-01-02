import type { Logger } from '../../domain/contracts/utility/logger';
import type { AppContext } from '../../domain/models/app/context';
import type { SessionContextUsecase } from '../../domain/usecases/session/context';
import { logError } from './logging';

export interface ApiOperationOptions<T> {
	readonly logger: Logger;
	readonly contexts: SessionContextUsecase;
	readonly authenticated: boolean;
	readonly tag: string;
	readonly failureMessage: string;
	readonly operation: (context: AppContext) => Promise<T>;
	readonly onSuccess?: (context: AppContext, result: T) => void;
}

/** Run an API operation with the internal context and consistent logging. */
export async function runApiOperation<T>(options: ApiOperationOptions<T>): Promise<T> {
	const { logger, contexts, authenticated, tag, failureMessage, operation, onSuccess } = options;
	let context = contexts.open();
	try {
		if (authenticated) {
			context = await contexts.authenticated();
		}
		const result = await operation(context);
		onSuccess?.(context, result);
		return result;
	} catch (error) {
		logError(logger, context, tag, failureMessage, error);
		throw error;
	}
}
