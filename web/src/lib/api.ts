import type { BackupFile, BackupInfo, Group, Income, IncomeInput, Item, Spend, SpendCategory, SpendInput, Me, MonthTotals, MonthView, Overview, Reflection, Regular, RegularInput, Settings, Status } from './types';

export class ApiError extends Error {
	constructor(
		public status: number,
		public code: string,
		message: string
	) {
		super(message);
	}
}

export async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
	const res = await fetch(`/api${path}`, {
		method,
		headers: body !== undefined ? { 'content-type': 'application/json' } : undefined,
		body: body !== undefined ? JSON.stringify(body) : undefined,
		credentials: 'same-origin'
	});
	if (!res.ok) {
		let code = 'error';
		let message = res.statusText;
		try {
			const data = await res.json();
			code = data.error ?? code;
			message = data.message ?? message;
		} catch {
			/* not JSON */
		}
		throw new ApiError(res.status, code, message);
	}
	return res.status === 204 ? (undefined as T) : res.json();
}

const get = <T>(p: string) => request<T>('GET', p);
const post = <T>(p: string, b?: unknown) => request<T>('POST', p, b ?? {});
const patch = <T>(p: string, b: unknown) => request<T>('PATCH', p, b);
const put = <T>(p: string, b?: unknown) => request<T>('PUT', p, b ?? {});
const del = <T>(p: string) => request<T>('DELETE', p);

export type CategoryInput = { name: string; icon: string; color: string; hidden: boolean };

export interface ItemPatch {
	name?: string;
	note?: string;
	amount?: number;
	due_day?: number;
	group_id?: string;
	status?: Status;
}

export const api = {
	setupStatus: () => get<{ needs_setup: boolean; version: string }>('/setup'),
	setup: (b: { username: string; display_name: string; password: string; locale: string }) => post<Me>('/setup', b),
	login: (username: string, password: string) => post<Me>('/auth/login', { username, password }),
	logout: () => post('/auth/logout'),
	me: () => get<Me>('/me'),
	updateMe: (b: Partial<Pick<Me, 'display_name' | 'locale' | 'theme' | 'tour_seen'>>) => patch<Me>('/me', b),
	changePassword: (current: string, next: string) => post('/me/password', { current, new: next }),
	settings: () => get<Settings>('/settings'),
	updateSettings: (b: Partial<Settings>) => patch<Settings>('/settings', b),

	groups: () => get<Group[]>('/groups'),
	createGroup: (b: { name: string; icon: string; color: string }) => post<Group>('/groups', b),
	updateGroup: (id: string, b: { name: string; icon: string; color: string }) => put<Group>(`/groups/${id}`, b),
	reorderGroups: (ids: string[]) => put('/groups/order', ids),
	deleteGroup: (id: string) => del(`/groups/${id}`),

	regulars: () => get<Regular[]>('/regulars'),
	createRegular: (b: RegularInput) => post<Regular>('/regulars', b),
	updateRegular: (id: string, b: RegularInput) => put<Regular>(`/regulars/${id}`, b),
	deleteRegular: (id: string) => del(`/regulars/${id}`),

	incomes: () => get<Income[]>('/incomes'),
	createIncome: (b: IncomeInput) => post<Income>('/incomes', b),
	updateIncome: (id: string, b: IncomeInput) => put<Income>(`/incomes/${id}`, b),
	deleteIncome: (id: string) => del(`/incomes/${id}`),

	spendCategories: () => get<SpendCategory[]>('/spend-categories'),
	createSpendCategory: (b: CategoryInput) => post<SpendCategory>('/spend-categories', b),
	updateSpendCategory: (id: string, b: CategoryInput) => put<SpendCategory>(`/spend-categories/${id}`, b),
	deleteSpendCategory: (id: string) => del(`/spend-categories/${id}`),

	spends: (m: string) => get<Spend[]>(`/spends?month=${m}`),
	createSpend: (b: SpendInput) => post<Spend>('/spends', b),
	updateSpend: (id: string, b: SpendInput) => put<Spend>(`/spends/${id}`, b),
	deleteSpend: (id: string) => del(`/spends/${id}`),

	month: (m: string) => get<MonthView>(`/months/${m}`),
	setIncome: (m: string, amount: number | null) => put(`/months/${m}/income`, { amount }),
	addItem: (m: string, b: { group_id: string; name: string; note: string | null; amount: number; due_day: number }) =>
		post<Item>(`/months/${m}/items`, b),
	updateItem: (id: string, b: ItemPatch) => patch<Item>(`/items/${id}`, b),
	deleteItem: (id: string) => del(`/items/${id}`),
	carryItem: (id: string) => post<Item>(`/items/${id}/carry`),
	outlook: (from: string, n = 6) => get<MonthTotals[]>(`/outlook?from=${from}&n=${n}`),
	overview: (year: number) => get<Overview>(`/overview?year=${year}`),
	saveReflection: (year: number, r: Reflection) => put<Reflection>(`/reflections/${year}`, r),
	exportUrl: (from: string, to: string) => `/api/export/items.csv?from=${from}&to=${to}`,
	exportSpendsUrl: (from: string, to: string) => `/api/export/spends.csv?from=${from}&to=${to}`,

	privacy: () => get<{ has_pin: boolean }>('/privacy'),
	setPin: (pin: string, password: string) => put<{ has_pin: boolean }>('/privacy/pin', { pin, password }),
	removePin: (password: string) => request<{ has_pin: boolean }>('DELETE', '/privacy/pin', { password }),
	unlock: (pin: string) => post('/privacy/unlock', { pin }),

	backups: () => get<BackupInfo>('/backups'),
	backupNow: () => post<BackupFile>('/backups'),
	backupUrl: (name: string) => `/api/backups/${encodeURIComponent(name)}`
};
