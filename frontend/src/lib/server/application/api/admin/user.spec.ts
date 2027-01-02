import { describe, expect, it } from 'vitest';

import type { AdminUserApi } from '../../../domain/contracts/api/admin/user';
import type { Logger } from '../../../domain/contracts/utility/logger';
import type { AppContext } from '../../../domain/models/app/context';
import { ApiClientError } from '../../../domain/models/error/api';
import type { Level, Meta } from '../../../domain/models/logger';
import type { SessionContextUsecase } from '../../../domain/usecases/session/context';
import { AdminUserManagement } from './user';

type Logged = { level: Level; tag: string; message: string; meta?: Meta };

class RecordingLogger implements Logger {
	readonly calls: Logged[] = [];

	log(_context: AppContext, level: Level, tag: string, message: string, meta?: Meta): void {
		this.calls.push({ level, tag, message, meta });
	}
	error(_context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(_context, 'ERROR', tag, message, meta);
	}
	warn(_context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(_context, 'WARN', tag, message, meta);
	}
	info(_context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(_context, 'INFO', tag, message, meta);
	}
	debug(_context: AppContext, tag: string, message: string, meta?: Meta): void {
		this.log(_context, 'DEBUG', tag, message, meta);
	}
}

const open: AppContext = {
	actor: 'open',
	requestId: 'request',
	traceId: 'trace',
	permissions: []
};
const authenticated: AppContext = {
	actor: 'Ada',
	requestId: 'request',
	traceId: 'trace',
	access_token: 'access',
	permissions: ['user:create']
};

class FakeContexts implements SessionContextUsecase {
	open(): AppContext {
		return open;
	}
	authenticated(): Promise<AppContext> {
		return Promise.resolve(authenticated);
	}
}

class FakeAdminUserApi implements AdminUserApi {
	lastContext: AppContext | undefined;

	create(context: AppContext) {
		this.lastContext = context;
		return Promise.resolve({
			id: 42,
			role_id: 3,
			name: 'Ada',
			bio: '',
			avatar_path: null,
			is_active: true,
			suspended_until: null,
			audit: { created_at: '2026-01-01T00:00:00Z', updated_at: null }
		});
	}
	update() {
		return Promise.reject(
			new ApiClientError('Forbidden', { code: 'PERMISSION_DENIED', status: 403 })
		);
	}
	delete() {
		return Promise.resolve();
	}
	reset_password() {
		return Promise.resolve();
	}
	list() {
		return Promise.resolve({
			data: [],
			page: { limit: 10, offset: 0, total: 0 }
		});
	}
	get() {
		return Promise.reject(new ApiClientError('Not found', { code: 'USER_NOT_FOUND', status: 404 }));
	}
}

describe('AdminUserManagement', () => {
	it('injects the authenticated context and logs successful creates', async () => {
		const client = new FakeAdminUserApi();
		const logger = new RecordingLogger();
		const usecase = new AdminUserManagement(client, new FakeContexts(), logger);

		const created = await usecase.create({
			role_id: 3,
			name: 'Ada',
			username: 'ada',
			password: 'Password1!'
		});

		expect(created.id).toBe(42);
		expect(client.lastContext).toBe(authenticated);
		expect(logger.calls).toEqual([
			expect.objectContaining({
				level: 'INFO',
				tag: 'application/api/admin/user/create',
				meta: { user_id: 42 }
			})
		]);
	});

	it('logs errors with safe metadata and rethrows', async () => {
		const logger = new RecordingLogger();
		const usecase = new AdminUserManagement(new FakeAdminUserApi(), new FakeContexts(), logger);

		await expect(usecase.update(42, { name: 'New' })).rejects.toBeInstanceOf(ApiClientError);

		expect(logger.calls).toEqual([
			expect.objectContaining({
				level: 'ERROR',
				tag: 'application/api/admin/user/update',
				meta: { error_code: 'PERMISSION_DENIED', status: 403 }
			})
		]);
	});
});
