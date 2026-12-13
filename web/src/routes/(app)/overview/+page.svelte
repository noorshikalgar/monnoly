<script lang="ts">
	// Overview: look back at a year (and the last five). What went out, how
	// each month felt, where the money went, and a few plain sentences about
	// it, then the person's own notes on the year. Only tracked months count;
	// nothing is filled in.
	import {
		ChartColumnBig,
		Check,
		ChevronDown,
		ChevronLeft,
		ChevronRight,
		Eye,
		Lightbulb,
		Quote,
		ThumbsUp,
		TrendingDown,
		TrendingUp,
		TriangleAlert,
		X
	} from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { untrack } from 'svelte';
	import { reportError } from '$lib/actions';
	import { api } from '$lib/api';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import GroupIcon from '$lib/components/GroupIcon.svelte';
	import MonthChart from '$lib/components/MonthChart.svelte';
	import YearsChart from '$lib/components/YearsChart.svelte';
	import { changes, data, setMonth } from '$lib/data.svelte';
	import { formatMoney, formatMoneyShort, monthLabel, monthName, relativeTime, thisMonth } from '$lib/format';
	import { i18n, t, type MessageKey } from '$lib/i18n/index.svelte';
	import { chartColor } from '$lib/icons';
	import { change, counted, groupLines, insights, sum, verdictCounts, yearsInsight, type Fmt, type InsightTone } from '$lib/overview';
	import { privacy } from '$lib/privacy.svelte';
	import { currentMe, theme } from '$lib/stores.svelte';
	import type { Group, Overview, Verdict } from '$lib/types';

	const me = $derived(currentMe());
	const thisYear = Number(thisMonth().slice(0, 4));
	let year = $state(thisYear);
	let ov = $state<Overview | null>(null);
	let selected = $state(0);
	let open = $state<string | null>(null);

	$effect(() => {
		void changes.version;
		const y = year;
		untrack(() =>
			api
				.overview(y)
				.then((o) => {
					if (o.year !== year) return;
					ov = o;
					const last = o.months.findLastIndex((m, i) => m.has_data && i < Math.max(o.upto, 1));
					selected = o.upto > 0 ? o.upto - 1 : Math.max(0, last);
					notes = { went_well: o.reflection.went_well ?? '', surprised: o.reflection.surprised ?? '', next_time: o.reflection.next_time ?? '' };
					savedAt = o.reflection.updated_at ?? null;
				})
				.catch(reportError)
		);
	});

	// ---- formatting (all of it respects the privacy lock) ----
	const money = (p: number) => formatMoney(Math.round(p), me.currency);
	const moneyShort = (p: number) => formatMoneyShort(p, me.currency);
	const locale = $derived(i18n.locale === 'en' ? 'en-IN' : `${i18n.locale}-IN`);
	const pct = (x: number) => (privacy.hidden ? '••%' : new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: 0 }).format(x));
	const delta = (x: number) =>
		privacy.hidden ? '••%' : new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: 0, signDisplay: 'exceptZero' }).format(x);
	// Day-to-day spending is drawn as one more group (the server sums it under "spending").
	const groups = $derived<Group[]>([...data.groups, { id: 'spending', name: t('nav.spend'), icon: 'wallet', color: '#0f766e', position: 999 }]);
	const groupById = $derived(Object.fromEntries(groups.map((g) => [g.id, g])));
	const fmt: Fmt = {
		money,
		pct,
		delta,
		month: (m) => monthName(m, 'long'),
		group: (id) => groupById[id]?.name ?? id
	};
	const dark = $derived(theme.resolved === 'dark');

	// ---- the year ----
	const now = $derived(ov ? counted(ov.months, ov.upto) : []);
	const before = $derived(ov ? counted(ov.prev_months, ov.upto) : []);
	const s = $derived(sum(now));
	const p = $derived(sum(before));
	const cmp = $derived(change(s.avgOut, p.avgOut));
	const vc = $derived(verdictCounts(now));
	const lines = $derived(groupLines(s, p, groups));
	const maxLine = $derived(Math.max(1, ...lines.map((l) => l.total)));
	const missed = $derived(ov ? ov.rows.reduce((a, r) => a + r.not_paid_count, 0) : 0);
	const skippedCount = $derived(ov ? ov.rows.reduce((a, r) => a + r.adjusted_count, 0) : 0);
	const period = $derived(ov && ov.upto < 12 ? t('ov.soFar', { year }) : String(year));
	const range = $derived(ov && ov.upto > 0 ? `${monthName(`${year}-01`)}–${monthName(`${year}-${String(ov.upto).padStart(2, '0')}`)}` : '');
	const list = $derived(ov ? insights(ov, groups, fmt, period) : []);
	const story = $derived(ov ? yearsInsight(ov.years, fmt) : null);
	const firstYear = $derived(ov?.first_month ? Number(ov.first_month.slice(0, 4)) : thisYear);
	const anyYears = $derived(ov ? ov.years.some((y) => y.months > 0) : false);
	const sel = $derived(ov ? ov.months[selected] : null);

	const V: Record<Verdict, { cls: string; icon: typeof Check }> = {
		bearable: { cls: 'bg-success-soft text-success', icon: Check },
		tight: { cls: 'bg-warning-soft text-warning', icon: TriangleAlert },
		not_bearable: { cls: 'bg-danger-soft text-danger', icon: X }
	};
	const TONE: Record<InsightTone, { cls: string; icon: typeof Check }> = {
		good: { cls: 'bg-success-soft text-success', icon: ThumbsUp },
		watch: { cls: 'bg-warning-soft text-warning', icon: Eye },
		neutral: { cls: 'bg-primary-soft text-primary', icon: Lightbulb }
	};

	function openMonth(month: string) {
		setMonth(month);
		goto('/');
	}

	// ---- notes ----
	let notes = $state({ went_well: '', surprised: '', next_time: '' });
	let savedAt = $state<number | null>(null);
	let saving = $state(false);
	const dirty = $derived(
		!!ov &&
			(notes.went_well !== (ov.reflection.went_well ?? '') ||
				notes.surprised !== (ov.reflection.surprised ?? '') ||
				notes.next_time !== (ov.reflection.next_time ?? ''))
	);
	async function saveNotes() {
		if (!ov) return;
		saving = true;
		try {
			const r = await api.saveReflection(year, notes);
			ov.reflection = r;
			savedAt = r.updated_at ?? Date.now();
		} catch (e) {
			reportError(e);
		} finally {
			saving = false;
		}
	}
	const PROMPTS = [
		{ key: 'went_well', label: 'ov.q.wentWell', hint: 'ov.q.wentWellHint' },
		{ key: 'surprised', label: 'ov.q.surprised', hint: 'ov.q.surprisedHint' },
		{ key: 'next_time', label: 'ov.q.nextTime', hint: 'ov.q.nextTimeHint' }
	] as const;
</script>

<svelte:head><title>{t('nav.overview')} · Monnoly</title></svelte:head>

<div class="pt-4 lg:pt-6 max-w-5xl space-y-4 pb-8">
	<div class="flex items-end justify-between gap-3 flex-wrap">
		<div>
			<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('ov.title')}</h1>
			<p class="text-sm text-muted">{t('ov.subtitle')}</p>
		</div>
		<div class="card flex items-center p-1 shadow-none">
			<button class="btn-icon" aria-label={t('ov.prevYear')} disabled={year <= Math.min(firstYear, thisYear) - 4} onclick={() => (year -= 1)}><ChevronLeft size={18} /></button>
			<span class="px-3 font-semibold tabular-nums">{year}</span>
			<button class="btn-icon" aria-label={t('ov.nextYear')} disabled={year >= thisYear} onclick={() => (year += 1)}><ChevronRight size={18} /></button>
		</div>
	</div>

	{#if !ov || ov.year !== year}
		<div class="card h-48 animate-pulse"></div>
		<div class="card h-72 animate-pulse"></div>
	{:else}
		{#if s.months === 0}
			<div class="card">
				<EmptyState title={t('ov.emptyTitle', { year })} body={t('ov.emptyBody')}>
					{#snippet icon()}<ChartColumnBig size={36} />{/snippet}
				</EmptyState>
			</div>
		{:else}
			<!-- The year at a glance -->
			<section class="card p-4 sm:p-5">
				<div class="text-xs text-muted">{t('ov.wentOut', { period })}{#if range && ov.upto < 12}{' · '}{range}{/if}</div>
				<div class="flex items-baseline gap-3 flex-wrap mt-0.5">
					<div class="text-[2.1rem] leading-tight font-bold tracking-tight">{money(s.out)}</div>
					{#if cmp != null}
						<span class="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-xs font-semibold {cmp > 0.02 ? 'bg-warning-soft text-warning' : cmp < -0.02 ? 'bg-success-soft text-success' : 'bg-surface-2 text-muted'}">
							{#if cmp > 0.02}<TrendingUp size={13} />{:else if cmp < -0.02}<TrendingDown size={13} />{/if}
							{t('ov.vsLast', { pct: delta(cmp), year: year - 1 })}
						</span>
					{/if}
				</div>
				<p class="text-xs text-muted mt-1">{t('ov.trackedMonths', { n: s.months })}</p>

				<div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5 mt-4">
					<div class="rounded-xl bg-surface-2/70 p-3">
						<div class="text-xs text-muted">{t('ov.income')}</div>
						<div class="font-semibold mt-0.5">{money(s.income)}</div>
					</div>
					<div class="rounded-xl bg-surface-2/70 p-3">
						<div class="text-xs text-muted">{s.left >= 0 ? t('ov.kept') : t('ov.overBy')}</div>
						<div class="font-semibold mt-0.5 {s.left < 0 ? 'text-danger' : ''}">{money(Math.abs(s.left))}</div>
						{#if s.kept != null && s.left >= 0}<div class="text-xs text-muted">{t('ov.ofIncome', { pct: pct(s.kept) })}</div>{/if}
					</div>
					<div class="rounded-xl bg-surface-2/70 p-3">
						<div class="text-xs text-muted">{t('ov.skipped')}</div>
						<div class="font-semibold mt-0.5">{money(s.adjusted)}</div>
						<div class="text-xs text-muted">{t('ov.times', { n: skippedCount })}</div>
					</div>
					<div class="rounded-xl bg-surface-2/70 p-3">
						<div class="text-xs text-muted">{t('ov.missed')}</div>
						<div class="font-semibold mt-0.5">{t('ov.payments', { n: missed })}</div>
						{#if s.notPaid}<div class="text-xs text-muted">{money(s.notPaid)}</div>{/if}
					</div>
				</div>

				<!-- How each month felt -->
				<div class="mt-5">
					<div class="flex items-center justify-between gap-2 flex-wrap">
						<div class="text-sm font-semibold">{t('ov.felt')}</div>
						<div class="flex gap-3 text-xs text-muted">
							{#each ['bearable', 'tight', 'not_bearable'] as const as v (v)}
								{@const I = V[v].icon}
								<span class="inline-flex items-center gap-1"><span class="size-4 rounded grid place-items-center {V[v].cls}"><I size={10} strokeWidth={3} /></span>{vc[v]} {t(`verdict.${v}` as MessageKey)}</span>
							{/each}
						</div>
					</div>
					<div class="grid grid-cols-12 gap-1 mt-2">
						{#each ov.months as m, i (m.month)}
							{@const counts = m.has_data && i < ov.upto && m.verdict}
							<button class="flex flex-col items-center gap-1 group" onclick={() => (selected = i)} aria-label="{monthName(m.month, 'long')}: {m.verdict && counts ? t(`verdict.${m.verdict}` as MessageKey) : t('ov.notTracked')}">
								{#if counts && m.verdict}
									{@const I = V[m.verdict].icon}
									<span class="w-full aspect-square max-w-8 rounded-md grid place-items-center {V[m.verdict].cls} {i === selected ? 'ring-2 ring-primary/60' : ''}"><I size={12} strokeWidth={3} /></span>
								{:else}
									<span class="w-full aspect-square max-w-8 rounded-md border border-dashed border-border {m.kind === 'ahead' ? 'opacity-40' : ''} {i === selected ? 'ring-2 ring-primary/60' : ''}"></span>
								{/if}
								<span class="text-[10px] text-muted">{monthName(m.month, 'short').slice(0, 3)}</span>
							</button>
						{/each}
					</div>
				</div>
			</section>
		{/if}

		{#if ov.months.some((m) => m.has_data)}
			<div class="grid grid-cols-1 gap-4 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)] items-start">
				<!-- Month by month -->
				<section class="card p-4 sm:p-5">
					<h2 class="font-semibold">{t('ov.byMonth')}</h2>
					<p class="text-xs text-muted mb-3">{t('ov.byMonthHint')}</p>
					<MonthChart months={ov.months} groups={groups} {dark} hidden={privacy.hidden} bind:selected {money} {moneyShort} label={(m) => monthName(m, 'short').slice(0, 3)} />

					{#if sel}
						<div class="mt-4 rounded-xl bg-surface-2/60 p-3.5">
							<div class="flex items-center justify-between gap-2">
								<div class="font-semibold">{monthLabel(sel.month)}</div>
								{#if sel.has_data && sel.verdict}
									{@const I = V[sel.verdict].icon}
									<span class="inline-flex items-center gap-1 text-xs font-semibold rounded-full px-2 py-0.5 {V[sel.verdict].cls}"><I size={12} strokeWidth={3} />{t(`verdict.${sel.verdict}` as MessageKey)}</span>
								{/if}
							</div>
							{#if sel.has_data}
								<ul class="mt-2 space-y-1.5 text-sm">
									{#each groups.filter((g) => sel.by_group[g.id]) as g (g.id)}
										<li class="flex items-center gap-2">
											<i class="size-2.5 rounded-[3px] shrink-0" style="background:{chartColor(g.color, dark)}"></i>
											<span class="flex-1 truncate">{g.name}</span>
											<span class="tabular-nums">{money(sel.by_group[g.id])}</span>
										</li>
									{/each}
								</ul>
								<div class="border-t border-border mt-2 pt-2 text-sm space-y-1">
									<div class="flex justify-between"><span class="text-muted">{t('ov.out')}</span><b class="tabular-nums">{money(sel.out)}</b></div>
									<div class="flex justify-between"><span class="text-muted">{t('ov.income')}</span><span class="tabular-nums">{money(sel.income)}</span></div>
									<div class="flex justify-between"><span class="text-muted">{t('ov.left')}</span><span class="tabular-nums {sel.income - sel.out < 0 ? 'text-danger' : ''}">{money(sel.income - sel.out)}</span></div>
									{#if sel.adjusted}<div class="flex justify-between"><span class="text-muted">{t('ov.skipped')}</span><span class="tabular-nums">{money(sel.adjusted)}</span></div>{/if}
								</div>
								{#if sel.kind === 'ahead'}<p class="text-xs text-muted mt-2">{t('ov.plannedHint')}</p>{/if}
							{:else}
								<p class="text-sm text-muted mt-1">{t('ov.notTrackedHint')}</p>
							{/if}
							<button class="btn-outline w-full mt-3" onclick={() => openMonth(sel.month)}>{t('ov.openMonth', { month: monthName(sel.month, 'long') })}</button>
						</div>
					{/if}

					<details class="mt-3 text-sm">
						<summary class="cursor-pointer text-muted text-xs">{t('ov.asTable')}</summary>
						<div class="overflow-x-auto mt-2">
							<table class="w-full text-xs tabular-nums">
								<thead class="text-muted text-left"><tr><th class="py-1 font-medium">{t('ov.month')}</th><th class="font-medium text-right">{t('ov.out')}</th><th class="font-medium text-right">{t('ov.income')}</th><th class="font-medium text-right">{t('ov.left')}</th></tr></thead>
								<tbody>
									{#each ov.months as m (m.month)}
										<tr class="border-t border-border">
											<td class="py-1">{monthName(m.month, 'long')}{m.kind === 'ahead' && m.has_data ? ` (${t('ov.planned').toLowerCase()})` : ''}</td>
											{#if m.has_data}
												<td class="text-right">{money(m.out)}</td><td class="text-right">{money(m.income)}</td><td class="text-right">{money(m.income - m.out)}</td>
											{:else}
												<td class="text-right text-muted" colspan="3">{t('ov.notTracked')}</td>
											{/if}
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</details>
				</section>

				<!-- Where it went -->
				{#if lines.length}
					<section class="card p-4 sm:p-5">
						<h2 class="font-semibold">{t('ov.whereTitle')}</h2>
						<p class="text-xs text-muted mb-3">{p.months ? t('ov.whereHint', { period, year: year - 1 }) : t('ov.whereHintNoPrev', { period })}</p>
						<ul class="space-y-1">
							{#each lines as l (l.id)}
								{@const g = groupById[l.id]}
								<li>
									<button class="w-full text-left rounded-xl px-2 py-2 -mx-2 hover:bg-surface-2/60" aria-expanded={open === l.id} onclick={() => (open = open === l.id ? null : l.id)}>
										<div class="flex items-center gap-2.5">
											<GroupIcon icon={g?.icon ?? 'wallet'} color={g?.color ?? '#64748b'} size={28} />
											<span class="flex-1 min-w-0 font-medium truncate">{g?.name ?? l.id}</span>
											<span class="font-semibold tabular-nums">{money(l.total)}</span>
											<ChevronDown size={15} class="text-muted transition-transform {open === l.id ? 'rotate-180' : ''}" />
										</div>
										<div class="ml-[38px] mt-1.5">
											<div class="h-2 rounded-full bg-surface-2 overflow-hidden">
												<div class="h-full rounded-full" style="width:{(l.total / maxLine) * 100}%;background:{chartColor(g?.color ?? '#64748b', dark)}"></div>
											</div>
											<div class="flex items-center gap-2 mt-1 text-xs text-muted flex-wrap">
												<span>{t('ov.share', { pct: pct(l.share) })}</span>
												{#if l.avgNow != null}<span>· {t('ov.perMonth', { amount: money(l.avgNow) })}</span>{/if}
												{#if l.change != null && Math.abs(l.change) >= 0.01}
													<span class="inline-flex items-center gap-0.5 font-medium text-text">
														· {#if l.change > 0}<TrendingUp size={12} />{:else}<TrendingDown size={12} />{/if}{t('ov.vsYear', { pct: delta(l.change), year: year - 1 })}
													</span>
												{:else if l.avgBefore === 0 && p.months}<span>· {t('ov.new')}</span>{/if}
											</div>
										</div>
									</button>
									{#if open === l.id}
										<ul class="ml-[38px] mb-2 mt-1 rounded-xl border border-border divide-y divide-border text-sm">
											{#each ov.rows.filter((r) => r.group_id === l.id) as r (r.name)}
												{@const rc = change(r.total, r.prev_total)}
												<li class="px-3 py-2 flex items-center gap-2">
													<span class="flex-1 min-w-0">
														<span class="block truncate">{r.name}</span>
														<span class="block text-xs text-muted">
															{t('ov.monthsN', { n: r.months })}{#if r.adjusted_count}{' · '}{t('ov.skippedN', { n: r.adjusted_count })}{/if}{#if r.not_paid_count}{' · '}{t('ov.missedN', { n: r.not_paid_count })}{/if}
														</span>
													</span>
													<span class="text-right">
														<span class="block tabular-nums">{money(r.total)}</span>
														{#if rc != null && Math.abs(rc) >= 0.01}<span class="block text-xs text-muted">{delta(rc)}</span>{/if}
													</span>
												</li>
											{/each}
										</ul>
									{/if}
								</li>
							{/each}
						</ul>
					</section>
				{/if}
			</div>
		{/if}

		<!-- Five years -->
		{#if anyYears}
			<section class="card p-4 sm:p-5">
				<h2 class="font-semibold">{t('ov.yearsTitle')}</h2>
				<p class="text-xs text-muted mb-3">{t('ov.yearsHint')}</p>
				<YearsChart years={ov.years} {dark} hidden={privacy.hidden} {money} {moneyShort} {pct} />
				{#if story}
					{@const T = TONE[story.tone]}
					<div class="mt-4 flex gap-3 items-start rounded-xl bg-surface-2/60 p-3">
						<span class="size-8 shrink-0 rounded-lg grid place-items-center {T.cls}"><T.icon size={16} /></span>
						<p class="text-sm leading-relaxed">{t(story.key, story.params)}</p>
					</div>
				{/if}
			</section>
		{/if}

		<!-- Looking back -->
		<section class="card p-4 sm:p-5">
			<h2 class="font-semibold">{t('ov.reflectTitle', { year })}</h2>
			<p class="text-xs text-muted mb-3">{t('ov.reflectHint')}</p>
			{#if list.length}
				<ul class="space-y-2">
					{#each list as ins (ins.key)}
						{@const T = TONE[ins.tone]}
						<li class="flex gap-3 items-start">
							<span class="size-8 shrink-0 rounded-lg grid place-items-center {T.cls}"><T.icon size={16} /></span>
							<p class="text-sm leading-relaxed pt-1">{t(ins.key, ins.params)}</p>
						</li>
					{/each}
				</ul>
			{/if}

			<div class="mt-5 border-t border-border pt-4">
				<h3 class="font-semibold text-sm">{t('ov.notesTitle')}</h3>
				<p class="text-xs text-muted">{t('ov.notesHint')}</p>
				{#if ov.prev_reflection.next_time}
					<div class="mt-3 flex gap-2.5 rounded-xl bg-primary-soft/60 p-3 text-sm">
						<Quote size={16} class="text-primary shrink-0 mt-0.5" />
						<div>
							<div class="text-xs text-muted">{t('ov.lastYearWrote', { year: year - 1 })}</div>
							<p class="whitespace-pre-line {privacy.hidden ? 'blur-sm select-none' : ''}">{ov.prev_reflection.next_time}</p>
						</div>
					</div>
				{/if}
				<div class="space-y-3 mt-3">
					{#each PROMPTS as q (q.key)}
						<label class="block">
							<span class="text-sm font-medium">{t(q.label, { year: year + 1 })}</span>
							<textarea
								class="input mt-1 min-h-20 resize-y {privacy.hidden ? 'blur-sm' : ''}"
								maxlength="2000"
								readonly={privacy.hidden}
								placeholder={t(q.hint)}
								bind:value={notes[q.key]}
							></textarea>
						</label>
					{/each}
				</div>
				<div class="flex items-center gap-3 mt-3">
					<button class="btn-primary" disabled={!dirty || saving || privacy.hidden} onclick={saveNotes}>{t('ov.saveNotes')}</button>
					{#if privacy.hidden}
						<span class="text-xs text-muted">{t('ov.notesHidden')}</span>
					{:else if savedAt && !dirty}
						<span class="text-xs text-muted">{t('ov.savedAt', { when: relativeTime(new Date(savedAt).toISOString()) })}</span>
					{/if}
				</div>
			</div>
		</section>

		<details class="px-1 text-xs text-muted leading-relaxed">
			<summary class="cursor-pointer">{t('ov.howTitle')}</summary>
			<ul class="list-disc pl-5 mt-2 space-y-1">
				<li>{t('ov.how1')}</li>
				<li>{t('ov.how2')}</li>
				<li>{t('ov.how3')}</li>
				<li>{t('ov.how4')}</li>
			</ul>
		</details>
	{/if}
</div>
