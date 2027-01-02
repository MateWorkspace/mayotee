/**
 * Field rules, mirrored from Mayotee.
 *
 * The API is still the only authority: it validates every write and answers with
 * the same sentence this module produces. Repeating the rules in the browser
 * exists so a mistake is reported where it was made, before a round trip, in the
 * words the person would see either way.
 *
 * Each function returns the first failure as a complete sentence, or `null` when
 * the value passes. Checks run in the API's own order, so the message never
 * describes a later rule while an earlier one is still broken.
 *
 * Lengths are counted the way the API counts them — bytes for credentials
 * (`String::len`), characters for prose (`chars().count`) — because a rule that
 * counts differently here would allow a value the API rejects.
 */

const NAME_MIN_CHARS = 3;
const NAME_MAX_CHARS = 100;
const BIO_MAX_CHARS = 1_000;
const DESCRIPTION_MAX_CHARS = 500;
const ADDRESS_MAX_CHARS = 300;

const USERNAME_MIN_BYTES = 3;
const USERNAME_MAX_BYTES = 32;
const USERNAME_PATTERN = /^[A-Za-z0-9._-]+$/;

const PASSWORD_MIN_BYTES = 8;
const PASSWORD_MAX_BYTES = 72;

const SLUG_MIN_CHARS = 2;
const SLUG_MAX_CHARS = 64;
const ROLE_SLUG_PATTERN = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$/;
const PERMISSION_SLUG_PATTERN = /^[a-z][a-z0-9_]*:[a-z][a-z0-9_]*$/;

/*
 * Contact fields.
 *
 * The API stores both as `TEXT` and checks neither, so these rules are a courtesy
 * rather than a mirror of a server rule — the one place in this file where that is
 * true. They are deliberately permissive: rejecting a valid address is worse than
 * accepting an odd one, and the value is verified by an email or an SMS later
 * rather than by us guessing.
 *
 * Both are optional, and an empty value is valid: it means "remove this".
 */
const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const EMAIL_MAX_CHARS = 254;

/** A phone number in international form: `+` and 7 to 15 digits. */
const PHONE_PATTERN = /^\+?[0-9]{7,15}$/;

/** Count characters as the API does for prose. */
function chars(value: string): number {
	return [...value].length;
}

/** Count bytes as the API does for credentials. */
function bytes(value: string): number {
	return new TextEncoder().encode(value).length;
}

/**
 * A username: 3 to 32 bytes of letters, digits, dots, underscores and hyphens.
 */
export function username(value: string): string | null {
	const length = bytes(value);
	if (length < USERNAME_MIN_BYTES) {
		return 'at least 3 characters';
	}
	if (length > USERNAME_MAX_BYTES) {
		return 'at most 32 characters';
	}
	if (!USERNAME_PATTERN.test(value)) {
		return 'letters, numbers, dots, dashes, underscores only';
	}
	return null;
}

/**
 * A password: 8 to 72 bytes with an uppercase letter, a lowercase letter, a
 * digit, and a symbol.
 *
 * The order is deliberate. Length is reported before composition, so someone
 * who typed three characters is not first told to add a symbol to them.
 */
export function password(value: string): string | null {
	const length = bytes(value);
	if (length < PASSWORD_MIN_BYTES) {
		return 'at least 8 characters';
	}
	if (length > PASSWORD_MAX_BYTES) {
		return 'at most 72 characters';
	}
	if (!/[A-Z]/.test(value)) {
		return 'needs an uppercase letter';
	}
	if (!/[a-z]/.test(value)) {
		return 'needs a lowercase letter';
	}
	if (!/[0-9]/.test(value)) {
		return 'needs a number';
	}
	if (!hasSymbol(value)) {
		return 'needs a symbol';
	}
	return null;
}

/**
 * True when the value holds a character that is neither alphanumeric nor
 * whitespace — the API's definition of a symbol.
 *
 * Unicode letters count as alphanumeric there, so `é` is not a symbol.
 */
function hasSymbol(value: string): boolean {
	return [...value].some((character) => !/[\p{L}\p{N}]/u.test(character) && !/\s/u.test(character));
}

/**
 * A person's display name: at least 3 characters, at most 100.
 *
 * Whitespace alone counts as empty, which is why the check is on the trimmed
 * value; the length still counts what was typed.
 */
export function user_name(value: string): string | null {
	const length = chars(value);
	if (value.trim() === '' || length < NAME_MIN_CHARS) {
		return 'at least 3 characters';
	}
	if (length > NAME_MAX_CHARS) {
		return 'at most 100 characters';
	}
	return null;
}

/**
 * An API key's label: the same bounds as any other name.
 *
 * `RegexApiKeyValidator::name` in Mayotee checks these two rules and nothing
 * else, which keeps it in lockstep with `user_name`.
 */
export function api_key_name(value: string): string | null {
	return user_name(value);
}

/** A role's display name, with the same bounds as any other name. */
export function role_name(value: string): string | null {
	const length = chars(value);
	if (value.trim() === '' || length < NAME_MIN_CHARS) {
		return 'at least 3 characters';
	}
	if (length > NAME_MAX_CHARS) {
		return 'at most 100 characters';
	}
	return null;
}

/** A permission's display name, with the same bounds as any other name. */
export function permission_name(value: string): string | null {
	const length = chars(value);
	if (value.trim() === '' || length < NAME_MIN_CHARS) {
		return 'at least 3 characters';
	}
	if (length > NAME_MAX_CHARS) {
		return 'at most 100 characters';
	}
	return null;
}

/**
 * A site's name, with the same bounds as any other name.
 *
 * `RegexLocationValidator::name` in Mayotee checks exactly these two rules and
 * nothing else — a location name has no allowed-character set, so a warehouse may
 * be called `Gudang Pusat — Blok C2`.
 */
export function locationName(value: string): string | null {
	const length = chars(value);
	if (value.trim() === '' || length < NAME_MIN_CHARS) {
		return 'at least 3 characters';
	}
	if (length > NAME_MAX_CHARS) {
		return 'at most 100 characters';
	}
	return null;
}

/** A user's bio: optional, at most 1000 characters. */
export function bio(value: string): string | null {
	if (chars(value) > BIO_MAX_CHARS) {
		return 'at most 1000 characters';
	}
	return null;
}

/** A free-text description: optional, at most 500 characters. */
export function description(value: string): string | null {
	if (chars(value) > DESCRIPTION_MAX_CHARS) {
		return 'at most 500 characters';
	}
	return null;
}

/** A six-digit email-verification code. */
export function otp(value: string): string | null {
	return /^\d{6}$/.test(value.trim()) ? null : 'enter the 6-digit code';
}

/** A site's postal address: optional, at most 300 characters. */
export function address(value: string): string | null {
	if (chars(value) > ADDRESS_MAX_CHARS) {
		return 'at most 300 characters';
	}
	return null;
}

/** A role slug: lowercase words joined by single hyphens, 2 to 64 characters. */
export function role_slug(value: string): string | null {
	const length = chars(value);
	if (length < SLUG_MIN_CHARS) {
		return 'at least 2 characters';
	}
	if (length > SLUG_MAX_CHARS) {
		return 'at most 64 characters';
	}
	if (!ROLE_SLUG_PATTERN.test(value)) {
		return 'lowercase words with single dashes';
	}
	return null;
}

/** A permission slug: `resource:action`, 2 to 64 characters. */
export function permission_slug(value: string): string | null {
	const length = chars(value);
	if (length < SLUG_MIN_CHARS) {
		return 'at least 2 characters';
	}
	if (length > SLUG_MAX_CHARS) {
		return 'at most 64 characters';
	}
	if (!PERMISSION_SLUG_PATTERN.test(value)) {
		return 'write it as resource:action';
	}
	return null;
}

/**
 * An email address, or an empty string to remove it.
 *
 * Shape only — one `@`, a dot in the domain, no whitespace. Anything stricter
 * rejects addresses that are valid.
 */
export function email(value: string): string | null {
	if (value === '') {
		return null;
	}
	if (chars(value) > EMAIL_MAX_CHARS) {
		return 'at most 254 characters';
	}
	if (!EMAIL_PATTERN.test(value)) {
		return 'write it as name@example.com';
	}
	return null;
}

/**
 * A phone number, or an empty string to remove it.
 *
 * The field holds the **national** part only — digits, no dial code — because the
 * country is chosen beside it and joined on submit. Accepting a leading `+` here
 * would let the two disagree, which is what the join exists to prevent.
 *
 * **Stored format:** `ID+628123456789` — ISO 3166-1 alpha-2, then the dial code,
 * then the number. One string, so no schema change was needed, and the country is
 * recoverable without inferring it from the dial code, which cannot identify one
 * (nine dial codes are shared between countries). `parsePhone`/`formatPhone` in
 * `country.ts` are the only places that read or write it.
 */
export function phone(value: string): string | null {
	if (value === '') {
		return null;
	}
	if (!PHONE_PATTERN.test(value)) {
		return 'digits only, with an optional leading +';
	}
	return null;
}
