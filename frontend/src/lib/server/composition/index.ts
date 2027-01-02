import { App } from '../config/app';
import { buildEnv } from '../config/env';
import { initializeApplication } from './application';
import { initializeDrivers } from './driver';
import { initializeInfrastructure } from './infrastructure';

export { application, buildApplication, initializeApplication } from './application';
export type { Application, RequestUsecases } from './application';
export { buildDrivers, drivers, initializeDrivers } from './driver';
export type { DriverOptions, Drivers } from './driver';
export { buildInfrastructure, infrastructure, initializeInfrastructure } from './infrastructure';
export type { Infrastructure } from './infrastructure';

let startupPromise: Promise<void> | undefined;

export function startup(): Promise<void> {
	startupPromise ??= runStartup().catch((error: unknown) => {
		startupPromise = undefined;
		throw error;
	});
	return startupPromise;
}

async function runStartup(): Promise<void> {
	const env = buildEnv();
	const drivers = await initializeDrivers(env, App);
	const infrastructure = initializeInfrastructure(drivers);
	initializeApplication(infrastructure);
}
