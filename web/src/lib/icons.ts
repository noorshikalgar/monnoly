// Icons a group can have. The server accepts exactly these keys
// (crates/monnoly-server/src/routes/groups.rs).

import {
	Car,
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
	receipt: Receipt
};

export const COLORS = ['#6d28d9', '#c2410c', '#15803d', '#b45309', '#0f766e', '#be185d', '#4338ca', '#0369a1', '#4d7c0f', '#64748b'];

export function iconFor(key: string): Component<{ size?: number }> {
	return ICONS[key] ?? Wallet;
}
