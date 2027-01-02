import type { AppContext } from '../../../models/app/context';

export interface RequestPasswordResetRequest {
	identifier: string;
}

export interface ResendPasswordResetRequest {
	session_id: string;
}

export interface VerifyPasswordResetRequest {
	session_id: string;
	otp: string;
}

export interface CompletePasswordResetRequest {
	session_id: string;
	new_password: string;
}

/** A reset code was sent. The full address never leaves the backend. */
export interface PasswordResetChallengeResponse {
	email_hint: string;
	session_id: string;
	expires_at: string;
	expires_in_seconds: number;
	resend_after_seconds: number;
}

export interface AuthPasswordResetApi {
	request(
		context: AppContext,
		input: RequestPasswordResetRequest
	): Promise<PasswordResetChallengeResponse>;
	resend(
		context: AppContext,
		input: ResendPasswordResetRequest
	): Promise<PasswordResetChallengeResponse>;
	verify(context: AppContext, input: VerifyPasswordResetRequest): Promise<void>;
	complete(context: AppContext, input: CompletePasswordResetRequest): Promise<void>;
}
