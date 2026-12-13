<script lang="ts">
	// The month at a glance: what comes in, what goes out, what is left, and
	// the answer to "can I carry this month?".
	import { Check, Pencil, TriangleAlert, X } from '@lucide/svelte';
	import { formatMoney } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import type { Totals } from '$lib/month';
	import { privacy } from '$lib/privacy.svelte';
	import { currentMe } from '$lib/stores.svelte';

	let {
		totals,
		income,
		extra = 0,
		incomeOwn,
		ahead,
		onincome
	}: { totals: Totals; income: number; extra?: number; incomeOwn: boolean; ahead: boolean; onincome: () => void } = $props();

	const me = $derived(currentMe());
	const money = (p: number) => formatMoney(p, me.currency);

	const V = {
		bearable: { cls: 'bg-success-soft text-success', icon: Check },
		tight: { cls: 'bg-warning-soft text-warning', icon: TriangleAlert },
		not_bearable: { cls: 'bg-danger-soft text-danger', icon: X }
	};
	const v = $derived(V[totals.verdict]);
	const base = $derived(Math.max(income, totals.out + totals.adjusted, 1));
	const pct = (p: number) => `${Math.max(0, (p / base) * 100)}%`;
</script>

<section class="card p-4 sm:p-5">
	<div class="flex items-center gap-4">
		<div class="shrink-0 size-[4.5rem] rounded-2xl grid place-items-center text-center {v.cls}">
			<div>
				<v.icon size={24} strokeWidth={2.6} class="mx-auto" />
				<div class="text-[0.7rem] font-bold leading-tight mt-0.5 px-1">{t(`verdict.${totals.verdict}`)}</div>
			</div>
		</div>
		<div class="flex-1 min-w-0">
			<div class="text-xs text-muted">{t('month.leftOver')}</div>
			<div class="text-[1.7rem] leading-tight font-bold tracking-tight tabular-nums {totals.left < 0 ? 'text-danger' : 'text-success'}">
				{money(totals.left)}
				{#if income > 0 && !privacy.hidden}<span class="text-sm font-semibold text-muted">{Math.round(totals.leftShare * 100)}%</span>{/if}
			</div>
			<div class="text-sm text-muted mt-0.5 flex flex-wrap gap-x-3">
				<button class="inline-flex items-center gap-1 hover:text-text" onclick={onincome}>
					{t(ahead ? 'month.incomeExpected' : 'month.income')}
					<b class="text-text tabular-nums">{money(income)}</b><Pencil size={12} />
				</button>
				<span>{t('month.goesOut')} <b class="text-text tabular-nums">{money(totals.out)}</b></span>
			</div>
		</div>
	</div>

	<div class="mt-4 h-2.5 rounded-full bg-surface-2 overflow-hidden flex" aria-hidden="true">
		<span class="h-full bg-success" style="width:{pct(totals.paid - totals.spent)}"></span>
		<span class="h-full bg-accent" style="width:{pct(totals.spent)}"></span>
		<span class="h-full bg-primary" style="width:{pct(totals.todo)}"></span>
		<span class="h-full bg-danger" style="width:{pct(totals.notPaid)}"></span>
		<span class="h-full bg-warning/40" style="width:{pct(totals.adjusted)}"></span>
	</div>
	<div class="flex flex-wrap gap-x-4 gap-y-1 mt-2 text-xs text-muted tabular-nums">
		<span><i class="dot bg-success"></i>{t('status.paid')} {money(totals.paid - totals.spent)}</span>
		{#if totals.spent}<a href="/spend" class="hover:text-text"><i class="dot bg-accent"></i>{t('month.spentDaily')} {money(totals.spent)}</a>{/if}
		<span><i class="dot bg-primary"></i>{t('status.todo')} {money(totals.todo)}</span>
		{#if totals.notPaid}<span><i class="dot bg-danger"></i>{t('status.not_paid')} {money(totals.notPaid)}</span>{/if}
		{#if totals.adjusted}<span><i class="dot bg-warning"></i>{t('month.skipped')} {money(totals.adjusted)}</span>{/if}
	</div>
	{#if extra}<p class="text-xs text-muted mt-2"><a href="/regulars#income" class="hover:text-text">{t('month.incomeIncludes', { amount: money(extra) })}</a></p>{/if}
	{#if incomeOwn}<p class="text-xs text-muted mt-2">{t('month.incomeOwn')}</p>{/if}
</section>

<style>
	.dot {
		display: inline-block;
		width: 0.5rem;
		height: 0.5rem;
		border-radius: 9999px;
		margin-right: 0.35rem;
		vertical-align: 0.05rem;
	}
</style>
