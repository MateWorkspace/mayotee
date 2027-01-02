import type { AccountResponse, UpdateAccountRequest } from '../../../contracts/api/profile/account';

export interface ProfileAccountUsecase {
	get(): Promise<AccountResponse>;
	update(input: UpdateAccountRequest): Promise<AccountResponse>;
}
