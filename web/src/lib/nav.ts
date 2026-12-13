// The app's sections. The sidebar and the phone's bottom bar both read this
// list, so a new section is added in one place.

import { CalendarRange, ChartColumnBig, ListChecks, Repeat, Settings, Wallet } from '@lucide/svelte';
import type { Component } from 'svelte';
import type { MessageKey } from './i18n/index.svelte';

export interface NavItem {
	href: string;
	label: MessageKey;
	icon: Component;
}

export const NAV: NavItem[] = [
	{ href: '/', label: 'nav.month', icon: ListChecks },
	{ href: '/spend', label: 'nav.spend', icon: Wallet },
	{ href: '/regulars', label: 'nav.regulars', icon: Repeat },
	{ href: '/ahead', label: 'nav.ahead', icon: CalendarRange },
	{ href: '/overview', label: 'nav.overview', icon: ChartColumnBig },
	{ href: '/settings', label: 'nav.settings', icon: Settings }
];

export function isActive(href: string, path: string): boolean {
	return href === '/' ? path === '/' : path === href || path.startsWith(href + '/');
}
