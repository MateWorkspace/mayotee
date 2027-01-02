import type { AdminApi } from './admin';
import type { AuthApi } from './auth';
import type { ProfileApi } from './profile';
import type { VersionApi } from './version';

export * from './admin';
export * from './auth';
export * from './common';
export * from './profile';
export * from './version';

/** Every backend API grouped by resource group. */
export interface Api {
	version: VersionApi;
	auth: AuthApi;
	profile: ProfileApi;
	admin: AdminApi;
}
