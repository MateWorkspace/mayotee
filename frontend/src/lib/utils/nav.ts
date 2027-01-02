import { resolve } from '$app/paths';

export type ListRoute =
	| '/(app)/dashboard'
	| '/(app)/users'
	| '/(app)/roles'
	| '/(app)/permissions'
	| '/(app)/api-keys'
	| '/(app)/profile/api-keys';

export function list_href(route: ListRoute, query = ''): string {
	return `${new URL(resolve(route), 'http://local').pathname}${query}`;
}

interface InFlight {
	readonly type: string | null;
	readonly to: { readonly route: { readonly id: string | null } | null } | null;
}

export function is_same_route_refresh(navigation: InFlight, routeId: string | null): boolean {
	if (routeId === null || navigation.type === null) return false;
	if (navigation.type === 'enter' || navigation.type === 'leave') return false;
	return navigation.to?.route?.id === routeId;
}

export interface NavItem {
	readonly href: string;
	readonly label: string;
	readonly permissions?: readonly string[];
}
export interface NavGroup {
	readonly label: string;
	readonly items: readonly NavItem[];
}

export const NAV_GROUPS: readonly NavGroup[] = [
	{ label: 'Overview', items: [{ href: '/dashboard', label: 'Dashboard' }] },
	{
		label: 'Administration',
		items: [
			{ href: '/users', label: 'Users', permissions: ['user:list'] },
			{ href: '/roles', label: 'Roles', permissions: ['role:list'] },
			{ href: '/permissions', label: 'Permissions', permissions: ['permission:list'] },
			{ href: '/api-keys', label: 'API keys', permissions: ['apikey:list'] }
		]
	}
];

export const OFF_NAV_ROUTES: readonly { href: string; label: string }[] = [
	{ href: '/profile', label: 'My account' }
];

export function breadcrumb_for(pathname: string, fallback: string): readonly { label: string }[] {
	for (const group of NAV_GROUPS) {
		for (const item of group.items) {
			if (pathname === item.href || pathname.startsWith(`${item.href}/`)) {
				return [{ label: group.label }, { label: item.label }];
			}
		}
	}
	for (const route of OFF_NAV_ROUTES) {
		if (pathname === route.href || pathname.startsWith(`${route.href}/`)) {
			return [{ label: route.label }];
		}
	}
	return [{ label: fallback }];
}
