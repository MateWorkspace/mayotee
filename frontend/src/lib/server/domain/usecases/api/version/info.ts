import type { VersionResponse } from '../../../contracts/api/version/info';

export interface VersionUsecase {
	get(): Promise<VersionResponse>;
}
