// Day-to-day spending sums. Pure functions, so they are easy to test.

import type { Paise, Spend } from './types';

export interface Day {
	date: string;
	total: Paise;
	items: Spend[];
}

/** Spends grouped by date, newest day first (keeps the order within a day). */
export function byDay(spends: Spend[]): Day[] {
	const days = new Map<string, Day>();
	for (const s of spends) {
		const d = days.get(s.date) ?? { date: s.date, total: 0, items: [] };
		d.total += s.amount;
		d.items.push(s);
		days.set(s.date, d);
	}
	return [...days.values()].sort((a, b) => b.date.localeCompare(a.date));
}

export interface CategoryTotal {
	id: string;
	total: Paise;
	/** Share of all spending (0..1). */
	share: number;
}

/** Totals per category, biggest first. */
export function byCategory(spends: Spend[]): CategoryTotal[] {
	const all = spends.reduce((a, s) => a + s.amount, 0);
	const m = new Map<string, Paise>();
	for (const s of spends) m.set(s.category_id, (m.get(s.category_id) ?? 0) + s.amount);
	return [...m.entries()].map(([id, total]) => ({ id, total, share: all ? total / all : 0 })).sort((a, b) => b.total - a.total);
}

/**
 * What can still be spent each day, today included, so the month ends at
 * zero: `left` (income minus everything planned and spent) over the days
 * left. Null when `month` is not the month of `todayYmd`; 0 when nothing is
 * left.
 */
export function safePerDay(left: Paise, month: string, todayYmd: string): Paise | null {
	if (todayYmd.slice(0, 7) !== month) return null;
	const [y, m] = month.split('-').map(Number);
	const days = new Date(y, m, 0).getDate();
	const daysLeft = days - Number(todayYmd.slice(8, 10)) + 1;
	return left > 0 ? Math.floor(left / daysLeft) : 0;
}
