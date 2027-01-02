import type { Format, Level } from '../logger';

export interface Env {
	readonly logger_format: Format;
	readonly logger_level: Level;

	readonly api_http_base_url: string;
	readonly api_grpc_base_url: string;
}
