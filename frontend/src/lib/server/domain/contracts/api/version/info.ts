import type { AppContext } from '../../../models/app/context';

export interface VersionResponse {
	name: string;
	version: string;
}

export interface VersionApi {
	get(context: AppContext): Promise<VersionResponse>;
}
