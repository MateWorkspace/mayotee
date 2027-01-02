import type { AppContext } from '../../../models/app/context';
import type { AuditResponse } from '../common';

/** Fields left `null` or absent are unchanged. */
export interface UpdateAccountRequest {
	name?: string | null;
	bio?: string | null;
	username?: string | null;
	email?: string | null;
	clear_email?: boolean;
}

/** The credential record, minus anything secret. */
export interface AccountCredentialsResponse {
	username: string;
	email: string | null;
	is_email_verified: boolean;
}

/** The caller's own account. */
export interface AccountResponse {
	id: number;
	role_id: number;
	name: string;
	bio: string;
	is_active: boolean;
	credentials: AccountCredentialsResponse | null;
	/** Short-lived presigned URL for the current avatar, or `null` when there is none. */
	avatar_url: string | null;
	audit: AuditResponse;
}

export interface ProfileAccountApi {
	get(context: AppContext): Promise<AccountResponse>;
	update(context: AppContext, input: UpdateAccountRequest): Promise<AccountResponse>;
}
