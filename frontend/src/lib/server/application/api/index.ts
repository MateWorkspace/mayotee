import type { AdminApplication } from './admin';
import type { AuthApplication } from './auth';
import type { ProfileApplication } from './profile';
import type { VersionUsecase } from '../../domain/usecases/api/version/info';

export * from './admin';
export * from './auth';
export * from './profile';
export * from './version';

export interface ApiApplication {
	version: VersionUsecase;
	auth: AuthApplication;
	profile: ProfileApplication;
	admin: AdminApplication;
}
