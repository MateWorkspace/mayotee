import type {
	CompletePasswordResetRequest,
	PasswordResetChallengeResponse,
	RequestPasswordResetRequest,
	ResendPasswordResetRequest,
	VerifyPasswordResetRequest
} from '../../../contracts/api/auth/password-reset';

export interface PasswordResetUsecase {
	request(input: RequestPasswordResetRequest): Promise<PasswordResetChallengeResponse>;
	resend(input: ResendPasswordResetRequest): Promise<PasswordResetChallengeResponse>;
	verify(input: VerifyPasswordResetRequest): Promise<void>;
	complete(input: CompletePasswordResetRequest): Promise<void>;
}
