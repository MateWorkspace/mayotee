import { describe, expect, it } from 'vitest';

import { App } from '../config/app';
import { buildEnv } from '../config/env';
import { buildApplication } from './application';
import { buildDrivers } from './driver';
import { buildInfrastructure } from './infrastructure';
import { GrpcVersionApi, HttpVersionApi } from '../infrastructure/api/version/info';
import type { CookieJar, CookieOptions } from '../infrastructure/utility/session/cookie';
import { CookieSessionStore } from '../infrastructure/utility/session/cookie';
import { RedisSessionStore } from '../infrastructure/utility/session/redis';
import type { RedisSessionClient } from '../infrastructure/utility/session/redis';

class MemoryJar implements CookieJar {
	private readonly cookies = new Map<string, string>();

	get(name: string): string | undefined {
		return this.cookies.get(name);
	}

	getAll(): { name: string; value: string }[] {
		return [...this.cookies].map(([name, value]) => ({ name, value }));
	}

	set(name: string, value: string, options: CookieOptions): void {
		if (options.maxAge === 0 || value === '') {
			this.cookies.delete(name);
			return;
		}
		this.cookies.set(name, value);
	}
}

class MemoryRedis implements RedisSessionClient {
	get(): Promise<string | null> {
		return Promise.resolve(null);
	}
	set(): Promise<unknown> {
		return Promise.resolve('OK');
	}
	del(): Promise<unknown> {
		return Promise.resolve(0);
	}
}

describe('composition', () => {
	it('connects Redis only when the Redis session store is selected', async () => {
		const cookieDrivers = await buildDrivers(buildEnv({}), App, {
			connect_redis: () => Promise.reject(new Error('should not connect'))
		});
		expect(cookieDrivers.redis).toBeNull();

		const redis = new MemoryRedis();
		const env = buildEnv({ MAYOTEE_FE_SESSION_STORE: 'redis' });
		const redisDrivers = await buildDrivers(env, App, {
			connect_redis: () => Promise.resolve(redis)
		});
		expect(redisDrivers.redis).toBe(redis);
	});

	it('wires the API transport and session store from env', () => {
		const httpDrivers = buildDriversSync(buildEnv({}));
		const http = buildInfrastructure(httpDrivers);
		expect(http.api.version).toBeInstanceOf(HttpVersionApi);
		expect(http.session_store(new MemoryJar())).toBeInstanceOf(CookieSessionStore);

		const grpcDrivers = buildDriversSync(
			buildEnv({
				MAYOTEE_FE_API_TRANSPORT: 'grpc',
				MAYOTEE_FE_API_BASE_URL: 'grpc://127.0.0.1:9090'
			}),
			new MemoryRedis()
		);
		const grpc = buildInfrastructure(grpcDrivers);
		expect(grpc.api.version).toBeInstanceOf(GrpcVersionApi);
		expect(grpc.session_store(new MemoryJar())).toBeInstanceOf(CookieSessionStore);
	});

	it('builds a request-scoped application facade with session and API usecases', () => {
		const infrastructure = buildInfrastructure(
			buildDriversSync(buildEnv({ MAYOTEE_FE_SESSION_STORE: 'redis' }), new MemoryRedis())
		);
		const application = buildApplication(infrastructure);
		const request = application.for_store(infrastructure.session_store(new MemoryJar()));

		expect(typeof request.session.read).toBe('function');
		expect(typeof request.session.sign_in).toBe('function');
		expect(typeof request.api.version.get).toBe('function');
		expect(typeof request.api.admin.user.create).toBe('function');
		expect(infrastructure.session_store(new MemoryJar())).toBeInstanceOf(RedisSessionStore);
	});
});

function buildDriversSync(
	env: ReturnType<typeof buildEnv>,
	redis: RedisSessionClient | null = null
) {
	// buildDrivers is async only because it may connect Redis; these tests inject ready drivers.
	return {
		env,
		app: App,
		redis: env.session_store === 'redis' ? redis : null
	};
}
