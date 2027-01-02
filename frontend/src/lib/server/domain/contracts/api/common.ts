/** A safe wire error. The message is always written for the caller. */
export interface ErrorResponse {
	code: string;
	message: string;
}

export interface PageResponse {
	limit: number;
	offset: number;
	/** How many rows the filter matches, so a client can size its paginator. */
	total: number;
}

export interface PageQuery {
	limit?: number;
	offset?: number;
}

/** Timestamps are always rendered as RFC 3339 in UTC. */
export interface AuditResponse {
	created_at: string;
	updated_at: string | null;
}
