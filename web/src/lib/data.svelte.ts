// Data shared by several screens: groups and regulars (loaded once per
// sign-in), and the month being looked at.

import { api } from './api';
import { thisMonth } from './format';
import type { Group, Income, Regular, SpendCategory } from './types';

export const data = $state<{ loaded: boolean; groups: Group[]; regulars: Regular[]; incomes: Income[]; categories: SpendCategory[] }>({
	loaded: false,
	groups: [],
	regulars: [],
	incomes: [],
	categories: []
});

/** The month the Month screen shows; kept when moving between screens. */
export const view = $state<{ month: string }>({ month: thisMonth() });

export function setMonth(month: string) {
	view.month = month;
}

/** Bumped after every change, so screens reload what they show. */
export const changes = $state({ version: 0 });

export function changed() {
	changes.version++;
}

export async function loadShared() {
	const [groups, regulars, incomes, categories] = await Promise.all([api.groups(), api.regulars(), api.incomes(), api.spendCategories()]);
	data.groups = groups;
	data.regulars = regulars;
	data.incomes = incomes;
	data.categories = categories;
	data.loaded = true;
}

export async function reloadGroups() {
	data.groups = await api.groups();
}

export async function reloadIncomes() {
	data.incomes = await api.incomes();
}

export async function reloadCategories() {
	data.categories = await api.spendCategories();
}

export function category(id: string): SpendCategory | undefined {
	return data.categories.find((c) => c.id === id);
}

export async function reloadRegulars() {
	data.regulars = await api.regulars();
}

export function group(id: string): Group | undefined {
	return data.groups.find((g) => g.id === id);
}
