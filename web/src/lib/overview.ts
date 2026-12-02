// Looking back: sums, comparisons and plain-language insights for the
// Overview page. Pure functions over what /api/overview sends, so they are
// easy to test and never guess: a month without rows is "not tracked", and
// comparisons use the average of tracked months, so a year that started in
// August is not "cheaper" than a full one.

import type { MessageKey } from './i18n/index.svelte';
import type { Group, MonthStat, Overview, Paise, RowStat, Verdict, YearStat } from './types';

/** An average per month, to the whole rupee: paise in an average are noise. */
export function avg(total: Paise, months: number): Paise {
	return Math.round(total / months / 100) * 100;
}

export interface Sum {
	/** Tracked months that count. */
	months: number;
	income: Paise;
	out: Paise;
	paid: Paise;
	adjusted: Paise;
	notPaid: Paise;
	left: Paise;
	/** Share of income left over (null without income). */
	kept: number | null;
	/** What goes out in an average tracked month (null without months). */
	avgOut: Paise | null;
	avgIncome: Paise | null;
	byGroup: Record<string, Paise>;
}

/** The months of a year that count "so far": tracked, not ahead, up to `upto`. */
export function counted(months: MonthStat[], upto: number): MonthStat[] {
	return months.filter((m, i) => i < upto && m.has_data && m.kind !== 'ahead');
}

export function sum(months: MonthStat[]): Sum {
	const s = { months: 0, income: 0, out: 0, paid: 0, adjusted: 0, notPaid: 0, byGroup: {} as Record<string, Paise> };
	for (const m of months) {
		if (!m.has_data) continue;
		s.months++;
		s.income += m.income;
		s.out += m.out;
		s.paid += m.paid;
		s.adjusted += m.adjusted;
		s.notPaid += m.not_paid;
		for (const [g, a] of Object.entries(m.by_group)) s.byGroup[g] = (s.byGroup[g] ?? 0) + a;
	}
	const left = s.income - s.out;
	return {
		...s,
		left,
		kept: s.income > 0 ? left / s.income : null,
		avgOut: s.months ? avg(s.out, s.months) : null,
		avgIncome: s.months ? avg(s.income, s.months) : null
	};
}

export function yearSum(y: YearStat): Sum {
	const left = y.income - y.out;
	return {
		months: y.months,
		income: y.income,
		out: y.out,
		paid: y.paid,
		adjusted: y.adjusted,
		notPaid: y.not_paid,
		byGroup: y.by_group,
		left,
		kept: y.income > 0 ? left / y.income : null,
		avgOut: y.months ? avg(y.out, y.months) : null,
		avgIncome: y.months ? avg(y.income, y.months) : null
	};
}

/** Relative change from `before` to `now`; null when there is nothing to compare. */
export function change(now: number | null, before: number | null): number | null {
	if (now == null || before == null || before <= 0) return null;
	return (now - before) / before;
}

export function verdictCounts(months: MonthStat[]): Record<Verdict, number> {
	const c: Record<Verdict, number> = { bearable: 0, tight: 0, not_bearable: 0 };
	for (const m of months) if (m.verdict) c[m.verdict]++;
	return c;
}

export interface GroupLine {
	id: string;
	total: Paise;
	/** Share of everything that went out (0..1). */
	share: number;
	avgNow: Paise | null;
	avgBefore: Paise | null;
	change: number | null;
}

/** Each group's part of the year, biggest first, against last year's same months. */
export function groupLines(now: Sum, before: Sum, groups: Group[]): GroupLine[] {
	const ids = new Set([...groups.map((g) => g.id), ...Object.keys(now.byGroup)]);
	const lines: GroupLine[] = [];
	for (const id of ids) {
		const total = now.byGroup[id] ?? 0;
		const prev = before.byGroup[id] ?? 0;
		if (!total && !prev) continue;
		const avgNow = now.months ? avg(total, now.months) : null;
		const avgBefore = before.months ? avg(prev, before.months) : null;
		lines.push({ id, total, share: now.out > 0 ? total / now.out : 0, avgNow, avgBefore, change: change(avgNow, avgBefore) });
	}
	return lines.sort((a, b) => b.total - a.total);
}

/** Round, readable axis steps from 0 to at least `max`. */
export function niceTicks(max: number, count = 4): number[] {
	if (max <= 0) return [0];
	const raw = max / count;
	const mag = 10 ** Math.floor(Math.log10(raw));
	const step = [1, 2, 2.5, 5, 10].map((f) => f * mag).find((s) => s >= raw) ?? 10 * mag;
	const ticks: number[] = [];
	for (let v = 0; v < max + step * 0.999; v += step) ticks.push(Math.round(v));
	return ticks;
}

// ---- Insights ---------------------------------------------------------------

export type InsightTone = 'good' | 'watch' | 'neutral';

export interface Insight {
	key: MessageKey;
	tone: InsightTone;
	params: Record<string, string | number>;
}

export interface Fmt {
	money: (p: Paise) => string;
	/** A share, like 0.34 → "34%". */
	pct: (x: number) => string;
	/** A change, like 0.12 → "+12%". */
	delta: (x: number) => string;
	month: (m: string) => string;
	group: (id: string) => string;
}

/** Plain sentences about the year, most useful first. Only what the data supports. */
export function insights(ov: Overview, groups: Group[], fmt: Fmt, period: string): Insight[] {
	const out: Insight[] = [];
	const now = counted(ov.months, ov.upto);
	const before = counted(ov.prev_months, ov.upto);
	const s = sum(now);
	const p = sum(before);
	if (!s.months) return out;

	// 1. What was kept.
	if (s.income > 0) {
		if (s.left >= 0) out.push({ key: 'ov.i.kept', tone: s.kept! >= ov.cushion_pct / 100 ? 'good' : 'watch', params: { period, pct: fmt.pct(s.kept!), amount: fmt.money(s.left) } });
		else out.push({ key: 'ov.i.over', tone: 'watch', params: { period, amount: fmt.money(-s.left) } });
	}

	// 2. An average month against last year's same months.
	const c = change(s.avgOut, p.avgOut);
	if (c != null) {
		const params = { year: ov.year - 1, pct: fmt.delta(c), now: fmt.money(s.avgOut!), before: fmt.money(p.avgOut!) };
		if (Math.abs(c) < 0.02) out.push({ key: 'ov.i.same', tone: 'neutral', params });
		else out.push({ key: c > 0 ? 'ov.i.more' : 'ov.i.less', tone: c > 0 ? 'watch' : 'good', params });
	}

	// 3. The group that changed most (per average month).
	if (p.months) {
		const moved = groupLines(s, p, groups)
			.filter((g) => g.avgNow != null && g.avgBefore != null && g.avgBefore > 0)
			.sort((a, b) => Math.abs(b.avgNow! - b.avgBefore!) - Math.abs(a.avgNow! - a.avgBefore!))[0];
		if (moved && Math.abs(moved.change ?? 0) >= 0.05) {
			out.push({
				key: moved.avgNow! > moved.avgBefore! ? 'ov.i.groupUp' : 'ov.i.groupDown',
				tone: 'neutral',
				params: { group: fmt.group(moved.id), before: fmt.money(moved.avgBefore!), now: fmt.money(moved.avgNow!) }
			});
		}
	}

	// 4. Easiest and hardest month.
	const withIncome = now.filter((m) => m.income > 0);
	if (withIncome.length >= 2) {
		const share = (m: MonthStat) => (m.income - m.out) / m.income;
		const sorted = [...withIncome].sort((a, b) => share(b) - share(a));
		const best = sorted[0];
		const worst = sorted[sorted.length - 1];
		if (share(best) !== share(worst)) {
			out.push({
				key: 'ov.i.bestWorst',
				tone: 'neutral',
				params: { best: fmt.month(best.month), bestPct: fmt.pct(share(best)), worst: fmt.month(worst.month), worstPct: fmt.pct(share(worst)) }
			});
		}
	}

	// 5. The biggest payment.
	const rows = ov.rows.filter((r) => r.total > 0);
	if (rows.length >= 2 && s.out > 0) {
		const top = rows[0];
		out.push({ key: 'ov.i.top', tone: 'neutral', params: { name: top.name, amount: fmt.money(top.total), pct: fmt.pct(top.total / s.out) } });
	}

	// 6. Skipped on purpose.
	const skipped = ov.rows.filter((r) => r.adjusted_count > 0);
	if (skipped.length) {
		const n = skipped.reduce((a, r) => a + r.adjusted_count, 0);
		const most = [...skipped].sort((a, b) => b.adjusted_count - a.adjusted_count || b.adjusted_total - a.adjusted_total)[0];
		out.push({ key: 'ov.i.skipped', tone: 'neutral', params: { n, amount: fmt.money(s.adjusted), name: most.name, k: most.adjusted_count } });
	}

	// 7. Missed, or rows never marked.
	const missed = ov.rows.reduce((a, r: RowStat) => a + r.not_paid_count, 0);
	if (missed) out.push({ key: 'ov.i.missed', tone: 'watch', params: { n: missed } });
	const unmarked = now.filter((m) => m.kind === 'past' && m.out - m.paid - m.not_paid > 0).length;
	if (unmarked) out.push({ key: 'ov.i.unmarked', tone: 'watch', params: { n: unmarked } });
	if (!missed && !unmarked && s.months >= 3) out.push({ key: 'ov.i.noMissed', tone: 'good', params: {} });

	return out;
}

/** The five-year story in one or two sentences. */
export function yearsInsight(years: YearStat[], fmt: Fmt): Insight | null {
	const tracked = years.filter((y) => y.months > 0);
	if (tracked.length < 2) return null;
	const a = yearSum(tracked[0]);
	const b = yearSum(tracked[tracked.length - 1]);
	const out = change(b.avgOut, a.avgOut);
	if (out == null) return null;
	const inc = change(b.avgIncome, a.avgIncome);
	const params: Record<string, string | number> = {
		from: tracked[0].year,
		to: tracked[tracked.length - 1].year,
		a: fmt.money(a.avgOut!),
		b: fmt.money(b.avgOut!),
		pct: fmt.delta(out)
	};
	if (inc != null) {
		params.incPct = fmt.delta(inc);
		return { key: 'ov.i.years', tone: inc >= out ? 'good' : 'watch', params };
	}
	return { key: 'ov.i.yearsOut', tone: 'neutral', params };
}
