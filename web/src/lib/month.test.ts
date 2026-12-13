import { describe, expect, it } from 'vitest';
import { applyFilter, totals, urgency, verdictOf } from './month';
import type { Item, Status } from './types';

const item = (status: Status, amount: number, extra: Partial<Item> = {}): Item => ({
	id: Math.random().toString(),
	month: '2026-12',
	group_id: 'bills',
	regular_id: null,
	name: 'x',
	note: null,
	amount,
	due_day: 10,
	status,
	estimated: false,
	carried_from: null,
	every_months: 1,
	varies: false,
	...extra
});

describe('totals', () => {
	it('counts everything but adjusted rows as going out', () => {
		const t = totals([item('paid', 100), item('todo', 200), item('adjusted', 400), item('not_paid', 50)], 1000, 10);
		expect(t.out).toBe(350);
		expect(t.left).toBe(650);
		expect(t.adjusted).toBe(400);
		expect(t.count.adjusted).toBe(1);
		expect(t.verdict).toBe('bearable');
	});

	it('counts day-to-day spending as going out and paid', () => {
		const t = totals([item('paid', 100), item('todo', 200)], 1000, 10, 150);
		expect([t.out, t.paid, t.spent, t.left]).toEqual([450, 250, 150, 550]);
	});

	it('gives the same verdict as the server', () => {
		expect(verdictOf(100_000, 90_000, 10)).toBe('bearable');
		expect(verdictOf(100_000, 90_001, 10)).toBe('tight');
		expect(verdictOf(100_000, 100_001, 10)).toBe('not_bearable');
		expect(verdictOf(0, 0, 10)).toBe('bearable');
	});
});

describe('filters', () => {
	it('keep only the status asked for', () => {
		const rows = [item('paid', 1), item('not_paid', 2), item('todo', 3)];
		expect(applyFilter(rows, 'all')).toHaveLength(3);
		expect(applyFilter(rows, 'not_paid').map((r) => r.amount)).toEqual([2]);
	});
});

describe('urgency', () => {
	it('reads the due day against today', () => {
		expect(urgency(item('todo', 1, { due_day: 1 }), '2026-12-02')).toBe('late');
		expect(urgency(item('todo', 1, { due_day: 2 }), '2026-12-02')).toBe('today');
		expect(urgency(item('todo', 1, { due_day: 5 }), '2026-12-02')).toBe('soon');
		expect(urgency(item('todo', 1, { due_day: 20 }), '2026-12-02')).toBeNull();
		expect(urgency(item('paid', 1, { due_day: 1 }), '2026-12-02')).toBeNull();
		expect(urgency(item('todo', 1, { month: '2027-01', due_day: 1 }), '2026-12-02')).toBeNull();
		expect(urgency(item('todo', 1, { month: '2026-11', due_day: 28 }), '2026-12-02')).toBe('late');
	});
});
