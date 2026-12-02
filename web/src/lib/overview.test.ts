import { describe, expect, it } from 'vitest';
import { change, counted, groupLines, insights, niceTicks, sum, yearsInsight, type Fmt } from './overview';
import type { MonthStat, Overview, YearStat } from './types';

const ms = (month: string, out: number, income: number, extra: Partial<MonthStat> = {}): MonthStat => ({
	month,
	kind: 'past',
	has_data: true,
	income,
	out,
	paid: out,
	adjusted: 0,
	not_paid: 0,
	by_group: { cards: out },
	verdict: 'bearable',
	...extra
});
const empty = (month: string): MonthStat => ({ ...ms(month, 0, 0), has_data: false, by_group: {}, verdict: null });
const year = (y: number, f: (m: string) => MonthStat): MonthStat[] =>
	Array.from({ length: 12 }, (_, i) => f(`${y}-${String(i + 1).padStart(2, '0')}`));

const fmt: Fmt = {
	money: (p) => `₹${Math.round(p / 100)}`,
	pct: (x) => `${Math.round(x * 100)}%`,
	delta: (x) => `${x > 0 ? '+' : ''}${Math.round(x * 100)}%`,
	month: (m) => m,
	group: (id) => id
};

describe('counting', () => {
	it('counts only tracked months up to today, never ahead ones', () => {
		const months = year(2026, (m) => (m === '2026-02' ? empty(m) : ms(m, 100, 200, { kind: m > '2026-05' ? 'ahead' : 'past' })));
		const c = counted(months, 5);
		expect(c.map((m) => m.month)).toEqual(['2026-01', '2026-03', '2026-04', '2026-05']);
		const s = sum(c);
		expect(s.months).toBe(4);
		expect(s.avgOut).toBe(100);
		expect(s.kept).toBe(0.5);
	});

	it('compares averages, so a short year is not "cheaper"', () => {
		expect(change(120, 100)).toBeCloseTo(0.2);
		expect(change(100, 0)).toBeNull();
		expect(change(null, 100)).toBeNull();
	});

	it('splits by group against last year', () => {
		const now = sum([ms('2026-01', 300, 1000, { by_group: { cards: 200, home: 100 } })]);
		const before = sum([ms('2025-01', 200, 1000, { by_group: { cards: 200 } })]);
		const lines = groupLines(now, before, []);
		expect(lines.map((l) => l.id)).toEqual(['cards', 'home']);
		expect(lines[0].change).toBe(0);
		expect(lines[1].change).toBeNull();
		expect(lines[1].share).toBeCloseTo(1 / 3);
	});

	it('makes round axis ticks', () => {
		expect(niceTicks(9_000_000)).toEqual([0, 2_500_000, 5_000_000, 7_500_000, 10_000_000]);
		expect(niceTicks(0)).toEqual([0]);
	});
});

function overview(over: Partial<Overview>): Overview {
	return {
		year: 2026,
		today: '2026-06',
		cushion_pct: 10,
		upto: 6,
		first_month: '2025-01',
		months: year(2026, (m) => ms(m, 60_000, 100_000)),
		prev_months: year(2025, (m) => ms(m, 50_000, 100_000)),
		rows: [],
		years: [],
		reflection: { went_well: null, surprised: null, next_time: null },
		prev_reflection: { went_well: null, surprised: null, next_time: null },
		...over
	};
}

describe('insights', () => {
	it('says what was kept and how a month compares with last year', () => {
		const list = insights(overview({}), [], fmt, '2026');
		expect(list[0]).toMatchObject({ key: 'ov.i.kept', params: { pct: '40%', amount: '₹2400' } });
		expect(list[1]).toMatchObject({ key: 'ov.i.more', params: { pct: '+20%', now: '₹600', before: '₹500' } });
		expect(list.at(-1)?.key).toBe('ov.i.noMissed');
	});

	it('names the easiest and hardest month, skips and misses', () => {
		const months = year(2026, (m) => ms(m, m === '2026-03' ? 95_000 : 60_000, 100_000));
		const list = insights(
			overview({
				months,
				rows: [
					{ name: 'Card', group_id: 'cards', total: 300_000, prev_total: 0, months: 6, adjusted_count: 0, adjusted_total: 0, not_paid_count: 1 },
					{ name: 'SIP', group_id: 'savings', total: 50_000, prev_total: 0, months: 6, adjusted_count: 2, adjusted_total: 20_000, not_paid_count: 0 }
				]
			}),
			[],
			fmt,
			'2026'
		);
		const keys = list.map((i) => i.key);
		expect(keys).toContain('ov.i.bestWorst');
		expect(list.find((i) => i.key === 'ov.i.bestWorst')?.params.worst).toBe('2026-03');
		expect(list.find((i) => i.key === 'ov.i.skipped')?.params).toMatchObject({ n: 2, name: 'SIP', k: 2 });
		expect(keys).toContain('ov.i.missed');
		expect(keys).not.toContain('ov.i.noMissed');
	});

	it('says nothing about a year with no tracked months', () => {
		const list = insights(overview({ months: year(2026, empty) }), [], fmt, '2026');
		expect(list).toEqual([]);
	});

	it('flags past months still marked To pay', () => {
		const months = year(2026, (m) => ms(m, 60_000, 100_000, { paid: m === '2026-02' ? 10_000 : 60_000 }));
		const list = insights(overview({ months }), [], fmt, '2026');
		expect(list.find((i) => i.key === 'ov.i.unmarked')?.params.n).toBe(1);
	});

	it('tells the five-year story from the first and last tracked years', () => {
		const y = (year: number, months: number, out: number, income: number): YearStat => ({
			year,
			months,
			income,
			out,
			paid: out,
			adjusted: 0,
			not_paid: 0,
			by_group: {}
		});
		const story = yearsInsight([y(2022, 0, 0, 0), y(2023, 6, 30000, 60000), y(2024, 12, 72000, 120000), y(2025, 12, 84000, 132000), y(2026, 6, 48000, 72000)], fmt);
		expect(story).toMatchObject({ key: 'ov.i.years', params: { from: 2023, to: 2026, pct: '+60%', incPct: '+20%' }, tone: 'watch' });
		expect(yearsInsight([y(2026, 6, 480, 720)], fmt)).toBeNull();
	});
});
