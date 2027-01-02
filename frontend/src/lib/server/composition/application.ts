import type { SessionStore } from '../domain/contracts/utility/session';
import type { SessionState } from '../domain/models/app/session';
import type {
	ApiUsecase,
	AdminApiKeyUsecase,
	AdminPermissionUsecase,
	AdminRolePermissionUsecase,
	AdminRoleUsecase,
	AdminUserUsecase,
	PasswordResetUsecase,
	ProfileAccountUsecase,
	ProfileApiKeyUsecase,
	ProfileAvatarUsecase,
	ProfileEmailVerificationUsecase,
	ProfilePasswordUsecase,
	VersionUsecase
} from '../domain/usecases/api';
import type { SessionContextUsecase } from '../domain/usecases/session/context';
import type { SessionUsecase } from '../domain/usecases/session/session';
import {
	AdminApiKeyManagement,
	AdminPermissionManagement,
	AdminRoleManagement,
	AdminRolePermissionManagement,
	AdminUserManagement
} from '../application/api/admin';
import { PasswordResetManagement } from '../application/api/auth';
import {
	AccountManagement,
	AvatarManagement,
	EmailVerificationManagement,
	PasswordManagement,
	ProfileApiKeyManagement
} from '../application/api/profile';
import { VersionManagement } from '../application/api/version';
import { SessionManagement } from '../application/session/session';
import { PromiseFlightGuard } from '../infrastructure/utility/session/flight';
import type { Infrastructure } from './infrastructure';

export interface RequestUsecases {
	readonly session: SessionUsecase & SessionContextUsecase;
	readonly api: ApiUsecase;
}

export interface Application {
	for_store(store: SessionStore): RequestUsecases;
}

interface ApiApplication {
	readonly version: VersionUsecase;
	readonly auth: {
		readonly password_reset: PasswordResetUsecase;
	};
	readonly profile: {
		readonly account: ProfileAccountUsecase;
		readonly password: ProfilePasswordUsecase;
		readonly avatar: ProfileAvatarUsecase;
		readonly email_verify: ProfileEmailVerificationUsecase;
		readonly api_key: ProfileApiKeyUsecase;
	};
	readonly admin: {
		readonly user: AdminUserUsecase;
		readonly role: AdminRoleUsecase;
		readonly role_permission: AdminRolePermissionUsecase;
		readonly permission: AdminPermissionUsecase;
		readonly api_key: AdminApiKeyUsecase;
	};
}

export function buildApplication(infrastructure: Infrastructure): Application {
	const logger = infrastructure.logger;
	const clients = infrastructure.api;
	const flights = new PromiseFlightGuard<SessionState>();

	const forStore = (store: SessionStore): RequestUsecases => {
		const session = new SessionManagement(
			clients.auth.session,
			store,
			infrastructure.context,
			logger,
			flights
		);
		const contexts = session.context();

		const api: ApiApplication = Object.freeze({
			version: new VersionManagement(clients.version, contexts, logger),
			auth: Object.freeze({
				password_reset: new PasswordResetManagement(clients.auth.password_reset, contexts, logger)
			}),
			profile: Object.freeze({
				account: new AccountManagement(clients.profile.account, contexts, logger),
				password: new PasswordManagement(clients.profile.password, contexts, logger),
				avatar: new AvatarManagement(clients.profile.avatar, contexts, logger),
				email_verify: new EmailVerificationManagement(
					clients.profile.email_verify,
					contexts,
					logger
				),
				api_key: new ProfileApiKeyManagement(clients.profile.api_key, contexts, logger)
			}),
			admin: Object.freeze({
				user: new AdminUserManagement(clients.admin.user, contexts, logger),
				role: new AdminRoleManagement(clients.admin.role, contexts, logger),
				role_permission: new AdminRolePermissionManagement(
					clients.admin.role_permission,
					contexts,
					logger
				),
				permission: new AdminPermissionManagement(clients.admin.permission, contexts, logger),
				api_key: new AdminApiKeyManagement(clients.admin.api_key, contexts, logger)
			})
		});

		return Object.freeze({ session, api });
	};

	return Object.freeze({ for_store: forStore });
}

export let application: Application;

export function initializeApplication(infrastructure: Infrastructure): Application {
	application = buildApplication(infrastructure);
	return application;
}
