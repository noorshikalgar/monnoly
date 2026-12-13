// Icons a group or a spending category can have. The server accepts exactly these keys
// (crates/monnoly-server/src/routes/groups.rs).

import {
	Bus,
	Car,
	Coffee,
	Film,
	Shirt,
	ShoppingBag,
	Utensils,
	CreditCard,
	Gift,
	GraduationCap,
	HeartPulse,
	House,
	Landmark,
	PiggyBank,
	Plane,
	Receipt,
	Shield,
	ShoppingCart,
	Smartphone,
	Sprout,
	Users,
	Wallet,
	Wifi,
	Zap
} from '@lucide/svelte';
import type { Component } from 'svelte';

export const ICONS: Record<string, Component<{ size?: number }>> = {
	'credit-card': CreditCard,
	house: House,
	sprout: Sprout,
	zap: Zap,
	wifi: Wifi,
	smartphone: Smartphone,
	car: Car,
	'graduation-cap': GraduationCap,
	'heart-pulse': HeartPulse,
	landmark: Landmark,
	'piggy-bank': PiggyBank,
	shield: Shield,
	users: Users,
	'shopping-cart': ShoppingCart,
	plane: Plane,
	gift: Gift,
	wallet: Wallet,
	receipt: Receipt,
	utensils: Utensils,
	'shopping-bag': ShoppingBag,
	film: Film,
	bus: Bus,
	coffee: Coffee,
	shirt: Shirt
};

export const COLORS = ['#6d28d9', '#c2410c', '#15803d', '#b45309', '#0f766e', '#be185d', '#4338ca', '#0369a1', '#4d7c0f', '#64748b'];

// The same colours one step lighter for charts on the dark theme, chosen
// (and checked with a colour-blind validator) so the starter groups stay
// apart: cards, home, savings and bills.
const DARK: Record<string, string> = {
	'#6d28d9': '#9085e9',
	'#c2410c': '#d95926',
	'#15803d': '#199e70',
	'#b45309': '#c98500',
	'#0f766e': '#1f9e89',
	'#be185d': '#d55181',
	'#4338ca': '#7b83eb',
	'#0369a1': '#3987e5',
	'#4d7c0f': '#6f9a1c',
	'#64748b': '#8a93a8'
};

/** A group's colour for chart marks in the current theme. */
export function chartColor(hex: string, dark: boolean): string {
	return dark ? (DARK[hex.toLowerCase()] ?? hex) : hex;
}

export function iconFor(key: string): Component<{ size?: number }> {
	return ICONS[key] ?? Wallet;
}
