import type { AppContext } from '../../../models/app/context';

export interface VerifyEmailRequest {
	session_id: string;
	otp: string;
}

export interface EmailVerificationChallengeResponse {
	email: string;
	session_id: string;
	expires_at: string;
	expires_in_seconds: number;
	resend_after_seconds: number;
}

export interface ProfileEmailVerificationApi {
	send(context: AppContext): Promise<EmailVerificationChallengeResponse>;
	verify(context: AppContext, input: VerifyEmailRequest): Promise<void>;
}
