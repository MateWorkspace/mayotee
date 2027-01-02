import type { Format, Level } from '../logger';

export interface Env {
	readonly logger_format: Format;
	readonly logger_level: Level;

	readonly api_http_base_url: string;
	readonly api_grpc_base_url: string;

	readonly redis_url: string;
	readonly redis_password: string | null;
	readonly redis_database: number;

	readonly session_cookie_secure: boolean;
	readonly session_cookie_prefix: string;
	readonly session_namespace: string;
	readonly session_ttl_ms: number;
}
