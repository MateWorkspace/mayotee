import { timestampDate, timestampFromDate } from '@bufbuild/protobuf/wkt';
import type { Timestamp } from '@bufbuild/protobuf/wkt';
import type { Account } from '@mayotee/proto/mayotee/v1/models/account_pb';
import type { ApiKey, IssuedApiKey } from '@mayotee/proto/mayotee/v1/models/api_key_pb';
import type { AuditFields } from '@mayotee/proto/mayotee/v1/models/audit_pb';
import type { UserCredentials } from '@mayotee/proto/mayotee/v1/models/credentials_pb';
import type { EmailVerificationChallenge } from '@mayotee/proto/mayotee/v1/models/email_verification_pb';
import type { PasswordResetChallenge } from '@mayotee/proto/mayotee/v1/models/password_reset_pb';
import type { Permission } from '@mayotee/proto/mayotee/v1/models/permission_pb';
import type { PermissionGroup } from '@mayotee/proto/mayotee/v1/models/permission_group_pb';
import type { Role } from '@mayotee/proto/mayotee/v1/models/role_pb';
import type {
	SessionSnapshot,
	SessionTokens,
	SessionUser
} from '@mayotee/proto/mayotee/v1/models/session_pb';
import type { User } from '@mayotee/proto/mayotee/v1/models/user_pb';
import type { UserView } from '@mayotee/proto/mayotee/v1/models/user_view_pb';
import type {
	PageResponse as ProtoPageResponse,
	PageRequest
} from '@mayotee/proto/mayotee/v1/common_pb';

import type {
	GroupedPermissionResponse,
	PermissionGroupResponse,
	PermissionResponse
} from '../../../domain/contracts/api/admin/permission';
import type { RoleResponse } from '../../../domain/contracts/api/admin/role';
import type { UserResponse, UserViewResponse } from '../../../domain/contracts/api/admin/user';
import type { PasswordResetChallengeResponse } from '../../../domain/contracts/api/auth/password-reset';
import type { SessionResponse, WhoamiResponse } from '../../../domain/contracts/api/auth/session';
import type { AuditResponse, PageQuery, PageResponse } from '../../../domain/contracts/api/common';
import type {
	AccountCredentialsResponse,
	AccountResponse
} from '../../../domain/contracts/api/profile/account';
import type {
	ApiKeyResponse,
	IssuedApiKeyResponse
} from '../../../domain/contracts/api/profile/api-key';
import type { EmailVerificationChallengeResponse } from '../../../domain/contracts/api/profile/email-verify';
import { ApiClientError } from '../../../domain/models/error/api';

export function requiredProto<T>(value: T | undefined, field: string): T {
	if (value === undefined) {
		throw new ApiClientError(`The API response is missing ${field}.`, {
			code: 'API_RESPONSE_INVALID'
		});
	}
	return value;
}

export function numberFromBigInt(value: bigint): number {
	return Number(value);
}

export function pageRequestFromQuery(query?: PageQuery): PageRequest {
	return {
		limit: query?.limit ?? 0,
		offset: query?.offset ?? 0
	} as PageRequest;
}

export function mapPageResponse(value: ProtoPageResponse | undefined): PageResponse {
	const page = requiredProto(value, 'page');
	return {
		limit: page.limit,
		offset: page.offset,
		total: numberFromBigInt(page.total)
	};
}

export function timestampFromRfc3339(value: string): Timestamp {
	const date = new Date(value);
	if (Number.isNaN(date.getTime())) {
		throw new ApiClientError('The timestamp is not a valid RFC 3339 value.', {
			code: 'TIMESTAMP_INVALID'
		});
	}
	return timestampFromDate(date);
}

export function rfc3339FromTimestamp(value: Timestamp | undefined, field: string): string {
	return timestampDate(requiredProto(value, field)).toISOString();
}

export function optionalRfc3339FromTimestamp(
	value: Timestamp | undefined,
	field: string
): string | null {
	return value === undefined ? null : rfc3339FromTimestamp(value, field);
}

export function mapAudit(value: AuditFields | undefined): AuditResponse {
	const audit = requiredProto(value, 'audit');
	return {
		created_at: rfc3339FromTimestamp(audit.createdAt, 'audit.created_at'),
		updated_at: optionalRfc3339FromTimestamp(audit.updatedAt, 'audit.updated_at')
	};
}

export function mapUser(value: User): UserResponse {
	return {
		id: numberFromBigInt(value.id),
		role_id: numberFromBigInt(value.roleId),
		name: value.name,
		bio: value.bio,
		avatar_path: value.avatarPath ?? null,
		is_active: value.isActive,
		suspended_until: optionalRfc3339FromTimestamp(value.suspendedUntil, 'user.suspended_until'),
		audit: mapAudit(value.audit)
	};
}

export function mapUserView(value: UserView): UserViewResponse {
	return {
		...mapUser(requiredProto(value.user, 'user')),
		username: value.username ?? null,
		email: value.email ?? null
	};
}

export function mapCredentials(value: UserCredentials): AccountCredentialsResponse {
	return {
		username: value.username,
		email: value.email ?? null,
		is_email_verified: value.isEmailVerified
	};
}

export function mapAccount(value: Account): AccountResponse {
	return {
		...mapUser(requiredProto(value.user, 'account.user')),
		credentials: value.credentials ? mapCredentials(value.credentials) : null,
		avatar_url: value.avatarUrl ?? null
	};
}

export function mapRole(value: Role): RoleResponse {
	return {
		id: numberFromBigInt(value.id),
		slug: value.slug,
		name: value.name,
		description: value.description,
		is_default: value.isDefault,
		audit: mapAudit(value.audit)
	};
}

export function mapPermission(value: Permission): PermissionResponse {
	return {
		id: numberFromBigInt(value.id),
		slug: value.slug,
		name: value.name,
		description: value.description,
		created_at: rfc3339FromTimestamp(value.createdAt, 'permission.created_at')
	};
}

export function mapPermissionGroup(value: PermissionGroup): PermissionGroupResponse {
	return {
		resource: value.resource,
		label: value.label,
		permissions: value.permissions.map((entry): GroupedPermissionResponse => {
			const permission = requiredProto(entry.permission, 'permission_group.permission');
			return {
				...mapPermission(permission),
				action: entry.action
			};
		})
	};
}

export function mapApiKey(value: ApiKey): ApiKeyResponse {
	return {
		id: numberFromBigInt(value.id),
		user_id: numberFromBigInt(value.userId),
		user_name: value.userName,
		name: value.name,
		description: value.description,
		redacted: value.redacted,
		is_active: value.isActive,
		audit: mapAudit(value.audit)
	};
}

export function mapIssuedApiKey(value: IssuedApiKey): IssuedApiKeyResponse {
	return {
		key: value.key,
		api_key: mapApiKey(requiredProto(value.apiKey, 'issued.api_key'))
	};
}

export function mapSessionUser(value: SessionUser): SessionResponse['user'] {
	return {
		id: numberFromBigInt(value.id),
		name: value.name,
		role_id: numberFromBigInt(value.roleId),
		role_name: value.roleName,
		username: value.username ?? null,
		email: value.email ?? null
	};
}

export function mapSessionTokens(value: SessionTokens): SessionResponse {
	return {
		access_token: value.accessToken,
		refresh_token: value.refreshToken,
		user: mapSessionUser(requiredProto(value.user, 'tokens.user')),
		permissions: [...value.permissions]
	};
}

export function mapSessionSnapshot(value: SessionSnapshot): WhoamiResponse {
	return {
		user: mapSessionUser(requiredProto(value.user, 'snapshot.user')),
		permissions: [...value.permissions]
	};
}

export function mapPasswordResetChallenge(
	value: PasswordResetChallenge
): PasswordResetChallengeResponse {
	return {
		email_hint: value.emailHint,
		session_id: value.sessionId,
		expires_at: rfc3339FromTimestamp(value.expiresAt, 'challenge.expires_at'),
		expires_in_seconds: numberFromBigInt(value.expiresInSeconds),
		resend_after_seconds: numberFromBigInt(value.resendAfterSeconds)
	};
}

export function mapEmailVerificationChallenge(
	value: EmailVerificationChallenge
): EmailVerificationChallengeResponse {
	return {
		email: value.email,
		session_id: value.sessionId,
		expires_at: rfc3339FromTimestamp(value.expiresAt, 'challenge.expires_at'),
		expires_in_seconds: numberFromBigInt(value.expiresInSeconds),
		resend_after_seconds: numberFromBigInt(value.resendAfterSeconds)
	};
}
