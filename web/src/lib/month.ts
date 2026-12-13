// Sums and verdict for one month's list. Pure functions, so the home screen
// updates the moment a row changes, and they are easy to test.

import type { Item, Paise, Status, Verdict } from './types';

export interface Totals {
	/** Everything that goes out: all rows except the adjusted ones. */
	out: Paise;
	paid: Paise;
	todo: Paise;
	adjusted: Paise;
	notPaid: Paise;
	/** Day-to-day spending (counted as going out and paid). */
	spent: Paise;
	left: Paise;
	/** Left over as a share of income (0..1); 0 when there is no income. */
	leftShare: number;
	verdict: Verdict;
	count: Record<Status, number>;
}

export function totals(items: Item[], income: Paise, cushionPct: number, spent: Paise = 0): Totals {
	const sum: Record<Status, Paise> = { todo: 0, paid: 0, adjusted: 0, not_paid: 0 };
	const count: Record<Status, number> = { todo: 0, paid: 0, adjusted: 0, not_paid: 0 };
	for (const it of items) {
		sum[it.status] += it.amount;
		count[it.status]++;
	}
	const out = sum.todo + sum.paid + sum.not_paid + spent;
	const left = income - out;
	return {
		out,
		paid: sum.paid + spent,
		spent,
		todo: sum.todo,
		adjusted: sum.adjusted,
		notPaid: sum.not_paid,
		left,
		leftShare: income > 0 ? left / income : 0,
		verdict: verdictOf(income, out, cushionPct),
		count
	};
}

/** Same rule as the server (monnoly-core): below zero is short,
 * below the cushion is tight. */
export function verdictOf(income: Paise, out: Paise, cushionPct: number): Verdict {
	const left = income - out;
	if (left < 0) return 'not_bearable';
	if (left * 100 < income * cushionPct) return 'tight';
	return 'bearable';
}

export type Filter = 'all' | Status;

export function applyFilter(items: Item[], filter: Filter): Item[] {
	return filter === 'all' ? items : items.filter((i) => i.status === filter);
}

/** How a row's due day reads against today: late, today, soon, or nothing. */
export function urgency(item: Item, today: string): 'late' | 'today' | 'soon' | null {
	if (item.status !== 'todo') return null;
	const [ty, tm, td] = today.split('-').map(Number);
	const month = `${ty}-${String(tm).padStart(2, '0')}`;
	if (item.month < month) return 'late';
	if (item.month > month) return null;
	const diff = item.due_day - td;
	if (diff < 0) return 'late';
	if (diff === 0) return 'today';
	return diff <= 3 ? 'soon' : null;
}
