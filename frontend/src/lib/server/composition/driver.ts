import { App as AppInfo } from '../config/app';
import type { App } from '../domain/models/app/app';
import type { Env } from '../domain/models/app/env';
import {
	connectRedisSessionClient,
	type RedisSessionClient
} from '../infrastructure/utility/session/redis';

export interface Drivers {
	readonly env: Env;
	readonly app: App;
	readonly redis: RedisSessionClient | null;
}

export interface DriverOptions {
	readonly connect_redis?: (env: Env) => Promise<RedisSessionClient>;
}

export async function buildDrivers(
	env: Env,
	app: App = AppInfo,
	options: DriverOptions = {}
): Promise<Drivers> {
	let redis: RedisSessionClient | null = null;
	if (env.session_store === 'redis') {
		const connect = options.connect_redis ?? defaultConnectRedis;
		redis = await connect(env);
	}
	return Object.freeze({ env, app, redis });
}

function defaultConnectRedis(env: Env): Promise<RedisSessionClient> {
	return connectRedisSessionClient({
		url: env.redis_url,
		password: env.redis_password,
		database: env.redis_database
	});
}

export let drivers: Drivers;

export async function initializeDrivers(
	env: Env,
	app: App = AppInfo,
	options: DriverOptions = {}
): Promise<Drivers> {
	const value = await buildDrivers(env, app, options);
	drivers = value;
	return value;
}
