import type {
	EmailVerificationChallengeResponse,
	VerifyEmailRequest
} from '../../../contracts/api/profile/email-verify';

export interface ProfileEmailVerificationUsecase {
	send(): Promise<EmailVerificationChallengeResponse>;
	verify(input: VerifyEmailRequest): Promise<void>;
}
