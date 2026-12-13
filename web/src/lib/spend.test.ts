import { describe, expect, it } from 'vitest';
import { byCategory, byDay, safePerDay } from './spend';
import type { Spend } from './types';

const s = (date: string, category_id: string, amount: number): Spend => ({ id: `${date}${category_id}${amount}`, date, category_id, amount, note: null });

describe('spending', () => {
	const list = [s('2030-01-05', 'food', 300), s('2030-01-03', 'fuel', 1000), s('2030-01-05', 'fuel', 200)];

	it('groups by day, newest first', () => {
		const days = byDay(list);
		expect(days.map((d) => [d.date, d.total, d.items.length])).toEqual([
			['2030-01-05', 500, 2],
			['2030-01-03', 1000, 1]
		]);
	});

	it('sums by category, biggest first', () => {
		expect(byCategory(list)).toEqual([
			{ id: 'fuel', total: 1200, share: 0.8 },
			{ id: 'food', total: 300, share: 0.2 }
		]);
		expect(byCategory([])).toEqual([]);
	});

	it('spreads what is left over the days left, today included', () => {
		expect(safePerDay(31_000, '2030-01', '2030-01-01')).toBe(1000);
		expect(safePerDay(10_000, '2030-01', '2030-01-31')).toBe(10_000);
		expect(safePerDay(2_900, '2030-02', '2030-02-01')).toBe(103); // 28 days, rounded down
		expect(safePerDay(-5, '2030-01', '2030-01-10')).toBe(0);
		expect(safePerDay(100, '2030-02', '2030-01-10')).toBeNull();
	});
});
