import type { AdminUsecase } from './admin';
import type { AuthUsecase } from './auth';
import type { ProfileUsecase } from './profile';
import type { VersionUsecase } from './version';

export * from './admin';
export * from './auth';
export * from './profile';
export * from './version';

export interface ApiUsecase {
	version: VersionUsecase;
	auth: AuthUsecase;
	profile: ProfileUsecase;
	admin: AdminUsecase;
}
