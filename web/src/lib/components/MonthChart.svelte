<script lang="ts">
	// A year, month by month: one column per month, stacked by group (what
	// goes out), with the month's income as a short line across it. Months
	// still ahead are drawn faint; months never opened show a dash, because
	// Monnoly does not fill in what it does not know.
	import { chartColor } from '$lib/icons';
	import { niceTicks } from '$lib/overview';
	import { t } from '$lib/i18n/index.svelte';
	import type { Group, MonthStat } from '$lib/types';

	let {
		months,
		groups,
		dark,
		hidden,
		selected = $bindable(),
		money,
		moneyShort,
		label
	}: {
		months: MonthStat[];
		groups: Group[];
		dark: boolean;
		hidden: boolean;
		selected: number;
		money: (p: number) => string;
		moneyShort: (p: number) => string;
		label: (month: string) => string;
	} = $props();

	let width = $state(600);
	let hover = $state<number | null>(null);

	const H = 210; // plot height
	const BOTTOM = 26;
	const TOP = 8;
	const GAP = 2;
	const padL = $derived(hidden ? 6 : 48);
	const plotW = $derived(Math.max(120, width - padL - 4));
	const slot = $derived(plotW / months.length);
	const barW = $derived(Math.min(24, slot * 0.58));

	const max = $derived(Math.max(1, ...months.map((m) => Math.max(m.out, m.income))));
	const ticks = $derived(niceTicks(max, 4));
	const top = $derived(ticks[ticks.length - 1] || 1);
	const y = (v: number) => TOP + H - (v / top) * H;
	const cx = (i: number) => padL + slot * (i + 0.5);

	const order = $derived(groups.map((g) => g.id));
	const colorOf = $derived(Object.fromEntries(groups.map((g) => [g.id, chartColor(g.color, dark)])));
	const nameOf = $derived(Object.fromEntries(groups.map((g) => [g.id, g.name])));

	interface Seg {
		id: string;
		y: number;
		h: number;
		top: boolean;
	}
	function segments(m: MonthStat): Seg[] {
		const ids = [...order.filter((id) => m.by_group[id]), ...Object.keys(m.by_group).filter((id) => !order.includes(id) && m.by_group[id])];
		const segs: Seg[] = [];
		let base = TOP + H;
		ids.forEach((id, k) => {
			const h = (m.by_group[id] / top) * H;
			segs.push({ id, y: base - h, h, top: k === ids.length - 1 });
			base -= h;
		});
		return segs;
	}

	/** A column piece; only the top of the stack gets the 4px rounded end. */
	function shape(x: number, s: Seg): string {
		const h = s.top ? s.h : s.h - GAP;
		if (h <= 0.5) return '';
		const yy = s.top ? s.y : s.y + GAP;
		if (!s.top) return `M${x},${yy}h${barW}v${h}h${-barW}Z`;
		const r = Math.min(4, h, barW / 2);
		return `M${x},${yy + h}V${yy + r}Q${x},${yy} ${x + r},${yy}H${x + barW - r}Q${x + barW},${yy} ${x + barW},${yy + r}V${yy + h}Z`;
	}

	const tip = $derived(hover != null ? months[hover] : null);
	const tipLeft = $derived(hover != null ? Math.min(Math.max(cx(hover) - 90, 0), width - 180) : 0);
</script>

<div class="relative select-none min-w-0 overflow-hidden" bind:clientWidth={width}>
	<svg {width} height={TOP + H + BOTTOM} role="img" aria-label={t('ov.chartLabel')}>
		<!-- grid -->
		{#each ticks as tk (tk)}
			<line x1={padL} x2={padL + plotW} y1={y(tk)} y2={y(tk)} class="stroke-border" stroke-width="1" />
			{#if !hidden}
				<text x={padL - 8} y={y(tk)} dy="0.32em" text-anchor="end" class="fill-muted text-[10.5px] tabular-nums">{moneyShort(tk)}</text>
			{/if}
		{/each}

		{#each months as m, i (m.month)}
			{@const x = cx(i) - barW / 2}
			{#if i === selected}
				<rect x={cx(i) - slot / 2 + 1} y={TOP} width={slot - 2} height={H} rx="6" class="fill-surface-2" />
			{/if}
			<g opacity={m.kind === 'ahead' ? 0.38 : 1}>
				{#each segments(m) as s (s.id)}
					<path d={shape(x, s)} fill={colorOf[s.id] ?? '#64748b'} />
				{/each}
				{#if m.has_data && m.income > 0}
					<line x1={x - 4} x2={x + barW + 4} y1={y(m.income)} y2={y(m.income)} class="stroke-text" stroke-width="2" stroke-linecap="round" />
				{/if}
			</g>
			{#if !m.has_data}
				<text x={cx(i)} y={TOP + H - 5} text-anchor="middle" class="fill-muted text-xs">–</text>
			{/if}
			<text x={cx(i)} y={TOP + H + 17} text-anchor="middle" class="text-[11px] {i === selected ? 'fill-text font-semibold' : 'fill-muted'}">{label(m.month)}</text>
			<!-- hit target: the whole slot -->
			<rect
				x={cx(i) - slot / 2}
				y={0}
				width={slot}
				height={TOP + H + BOTTOM}
				fill="transparent"
				role="button"
				tabindex="0"
				aria-label={label(m.month)}
				aria-pressed={i === selected}
				class="cursor-pointer outline-none focus-visible:stroke-primary"
				onpointerenter={(e) => e.pointerType === 'mouse' && (hover = i)}
				onpointerleave={() => (hover = null)}
				onclick={() => (selected = i)}
				onkeydown={(e) => (e.key === 'Enter' || e.key === ' ') && (e.preventDefault(), (selected = i))}
			/>
		{/each}
		<line x1={padL} x2={padL + plotW} y1={TOP + H} y2={TOP + H} class="stroke-border" stroke-width="1" />
	</svg>

	{#if tip}
		<div class="pointer-events-none absolute top-1 z-10 w-[180px] rounded-xl border border-border bg-surface shadow-lg p-2.5 text-xs" style="left:{tipLeft}px">
			<div class="font-semibold text-sm mb-1">{label(tip.month)} {tip.month.slice(0, 4)}</div>
			{#if tip.has_data}
				<div class="flex justify-between gap-2"><span class="text-muted">{t('ov.out')}</span><b class="tabular-nums">{money(tip.out)}</b></div>
				<div class="flex justify-between gap-2"><span class="text-muted">{t('ov.income')}</span><span class="tabular-nums">{money(tip.income)}</span></div>
				<div class="flex justify-between gap-2"><span class="text-muted">{t('ov.left')}</span><span class="tabular-nums">{money(tip.income - tip.out)}</span></div>
				{#if tip.kind === 'ahead'}<div class="text-muted mt-1">{t('ov.planned')}</div>{/if}
			{:else}
				<div class="text-muted">{t('ov.notTracked')}</div>
			{/if}
		</div>
	{/if}

	<!-- legend: every group in the year, then income and "planned" -->
	<div class="flex flex-wrap gap-x-4 gap-y-1.5 mt-2 text-xs text-muted">
		{#each groups.filter((g) => months.some((m) => m.by_group[g.id])) as g (g.id)}
			<span class="inline-flex items-center gap-1.5"><i class="size-2.5 rounded-[3px]" style="background:{colorOf[g.id]}"></i>{nameOf[g.id]}</span>
		{/each}
		<span class="inline-flex items-center gap-1.5"><i class="w-3 h-0.5 rounded-full bg-text"></i>{t('ov.income')}</span>
		{#if months.some((m) => m.kind === 'ahead' && m.has_data)}
			<span class="inline-flex items-center gap-1.5"><i class="size-2.5 rounded-[3px] bg-muted/40"></i>{t('ov.planned')}</span>
		{/if}
	</div>
</div>
