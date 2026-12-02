<script lang="ts">
	// Five years side by side: an average tracked month in each year, income
	// next to what went out. Averages, not totals, so a year that was only
	// partly tracked compares fairly.
	import { niceTicks, yearSum } from '$lib/overview';
	import { t } from '$lib/i18n/index.svelte';
	import type { YearStat } from '$lib/types';

	let {
		years,
		dark,
		hidden,
		money,
		moneyShort,
		pct
	}: {
		years: YearStat[];
		dark: boolean;
		hidden: boolean;
		money: (p: number) => string;
		moneyShort: (p: number) => string;
		pct: (x: number) => string;
	} = $props();

	let width = $state(600);
	let hover = $state<number | null>(null);

	const H = 170;
	const TOP = 18;
	const BOTTOM = 40;
	const padL = $derived(hidden ? 6 : 48);
	const plotW = $derived(Math.max(120, width - padL - 4));
	const slot = $derived(plotW / years.length);
	const barW = $derived(Math.min(24, slot * 0.28));

	const OUT = $derived(dark ? '#9085e9' : '#6d28d9');
	const INCOME = $derived(dark ? '#6b7190' : '#8a8fa3');

	const sums = $derived(years.map(yearSum));
	const max = $derived(Math.max(1, ...sums.map((s) => Math.max(s.avgOut ?? 0, s.avgIncome ?? 0))));
	const ticks = $derived(niceTicks(max, 4));
	const top = $derived(ticks[ticks.length - 1] || 1);
	const y = (v: number) => TOP + H - (v / top) * H;
	const cx = (i: number) => padL + slot * (i + 0.5);
	const lastTracked = $derived(sums.findLastIndex((s) => s.months > 0));

	function col(x: number, v: number): string {
		const h = (v / top) * H;
		if (h <= 0.5) return '';
		const yy = TOP + H - h;
		const r = Math.min(4, h, barW / 2);
		return `M${x},${yy + h}V${yy + r}Q${x},${yy} ${x + r},${yy}H${x + barW - r}Q${x + barW},${yy} ${x + barW},${yy + r}V${yy + h}Z`;
	}
	const tipLeft = $derived(hover != null ? Math.min(Math.max(cx(hover) - 90, 0), width - 180) : 0);
</script>

<div class="relative select-none min-w-0 overflow-hidden" bind:clientWidth={width}>
	<svg {width} height={TOP + H + BOTTOM} role="img" aria-label={t('ov.yearsLabel')}>
		{#each ticks as tk (tk)}
			<line x1={padL} x2={padL + plotW} y1={y(tk)} y2={y(tk)} class="stroke-border" stroke-width="1" />
			{#if !hidden}<text x={padL - 8} y={y(tk)} dy="0.32em" text-anchor="end" class="fill-muted text-[10.5px] tabular-nums">{moneyShort(tk)}</text>{/if}
		{/each}
		{#each years as yr, i (yr.year)}
			{@const s = sums[i]}
			{#if s.months > 0}
				<path d={col(cx(i) - barW - 1, s.avgIncome ?? 0)} fill={INCOME} />
				<path d={col(cx(i) + 1, s.avgOut ?? 0)} fill={OUT} />
				{#if i === lastTracked && !hidden}
					<text x={cx(i) + 1 + barW / 2} y={y(s.avgOut ?? 0) - 6} text-anchor="middle" class="fill-text text-[11px] font-semibold tabular-nums">{moneyShort(s.avgOut ?? 0)}</text>
				{/if}
			{:else}
				<text x={cx(i)} y={TOP + H - 5} text-anchor="middle" class="fill-muted text-xs">–</text>
			{/if}
			<text x={cx(i)} y={TOP + H + 16} text-anchor="middle" class="fill-text text-xs font-semibold">{yr.year}</text>
			<text x={cx(i)} y={TOP + H + 31} text-anchor="middle" class="fill-muted text-[10.5px]">
				{s.months === 0 ? t('ov.noData') : s.kept != null ? t('ov.keptShort', { pct: pct(s.kept) }) : t('ov.monthsN', { n: s.months })}
			</text>
			<rect
				x={cx(i) - slot / 2}
				y={0}
				width={slot}
				height={TOP + H + BOTTOM}
				fill="transparent"
				role="presentation"
				onpointerenter={() => (hover = i)}
				onpointerleave={() => (hover = null)}
			/>
		{/each}
		<line x1={padL} x2={padL + plotW} y1={TOP + H} y2={TOP + H} class="stroke-border" stroke-width="1" />
	</svg>

	{#if hover != null}
		{@const s = sums[hover]}
		<div class="pointer-events-none absolute top-0 z-10 w-[180px] rounded-xl border border-border bg-surface shadow-lg p-2.5 text-xs" style="left:{tipLeft}px">
			<div class="font-semibold text-sm">{years[hover].year}</div>
			{#if s.months}
				<div class="text-muted mb-1">{t('ov.avgOf', { n: s.months })}</div>
				<div class="flex justify-between gap-2"><span class="text-muted">{t('ov.out')}</span><b class="tabular-nums">{money(s.avgOut ?? 0)}</b></div>
				<div class="flex justify-between gap-2"><span class="text-muted">{t('ov.income')}</span><span class="tabular-nums">{money(s.avgIncome ?? 0)}</span></div>
				{#if s.kept != null}<div class="flex justify-between gap-2"><span class="text-muted">{t('ov.kept')}</span><span class="tabular-nums">{pct(s.kept)}</span></div>{/if}
			{:else}
				<div class="text-muted">{t('ov.notTracked')}</div>
			{/if}
		</div>
	{/if}

	<div class="flex flex-wrap gap-x-4 gap-y-1.5 text-xs text-muted">
		<span class="inline-flex items-center gap-1.5"><i class="size-2.5 rounded-[3px]" style="background:{OUT}"></i>{t('ov.outAvg')}</span>
		<span class="inline-flex items-center gap-1.5"><i class="size-2.5 rounded-[3px]" style="background:{INCOME}"></i>{t('ov.incomeAvg')}</span>
	</div>
</div>
