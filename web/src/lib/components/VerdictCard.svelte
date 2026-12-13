<script lang="ts">
	// The month at a glance. One number matters most (what is left), so it
	// leads; the verdict sits beside it as a small status. One bar shows how
	// much of the income is used, and a two-column ledger says where money
	// comes from and goes to. Lines that are zero are left out.
	import { Check, Pencil, TriangleAlert, X } from '@lucide/svelte';
	import { formatMoney } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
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

	// What goes out, in the order the bar draws it. Planned rows paid and
	// day-to-day spending are both money already gone.
	const out = $derived(
		[
			{ key: 'status.paid' as MessageKey, amount: totals.paid - totals.spent, color: 'bg-success' },
			{ key: 'month.outDaily' as MessageKey, amount: totals.spent, color: 'bg-accent' },
			{ key: 'status.todo' as MessageKey, amount: totals.todo, color: 'bg-primary' },
			{ key: 'status.not_paid' as MessageKey, amount: totals.notPaid, color: 'bg-danger' }
		].filter((l) => l.amount > 0)
	);
	// The bar is the income; when more goes out than comes in, it is what goes out.
	const base = $derived(Math.max(income, totals.out, 1));
	const usedPct = $derived(income > 0 ? Math.round((totals.out / income) * 100) : null);
</script>

<section class="card p-4 sm:p-5" aria-label={t('month.summary')}>
	<div class="flex items-start gap-3">
		<div class="flex-1 min-w-0">
			<div class="text-[0.8125rem] font-medium text-muted">{t('month.leftOver')}</div>
			<div class="text-[2rem] leading-tight font-bold tracking-tight tabular-nums {totals.left < 0 ? 'text-danger' : ''}">{money(totals.left)}</div>
		</div>
		<span class="shrink-0 inline-flex items-center gap-1.5 h-8 pl-2 pr-3 rounded-full text-[0.8125rem] font-semibold {v.cls}">
			<v.icon size={16} strokeWidth={2.6} />{t(`verdict.${totals.verdict}`)}
		</span>
	</div>

	<div class="mt-4">
		<div class="relative" aria-hidden="true">
			<div class="h-2 rounded-full bg-surface-2 overflow-hidden flex">
				{#each out as l (l.key)}
					<span class="h-full {l.color}" style="width:{(l.amount / base) * 100}%"></span>
				{/each}
			</div>
			<!-- Where the income runs out, when more goes out than comes in. -->
			{#if income > 0 && totals.out > income}
				<span class="absolute -top-1 -bottom-1 w-0.5 rounded-full bg-text ring-2 ring-surface" style="left:calc({(income / base) * 100}% - 1px)"></span>
			{/if}
		</div>
		{#if usedPct !== null && !privacy.hidden}
			<div class="mt-1.5 text-[0.8125rem] text-muted tabular-nums">{t('month.usedOfIncome', { pct: usedPct })}</div>
		{/if}
	</div>

	<div class="mt-4 pt-4 border-t border-border grid grid-cols-2 gap-x-5 sm:gap-x-8 text-[0.8125rem]">
		<div class="min-w-0">
			<button class="group w-full flex items-center justify-between gap-2 text-left" onclick={onincome} aria-label={t('month.editIncome')}>
				<span class="font-medium text-muted inline-flex items-center gap-1.5">
					{t(ahead ? 'month.comesInExpected' : 'month.comesIn')}<Pencil size={13} class="opacity-60 group-hover:opacity-100" />
				</span>
			</button>
			<div class="text-lg font-bold tabular-nums mt-0.5">{money(income)}</div>
			{#if extra > 0}
				<dl class="mt-2 space-y-1">
					<div class="flex justify-between gap-2"><dt class="text-muted min-w-0">{t(incomeOwn ? 'month.incomeThisMonth' : 'month.incomeUsual')}</dt><dd class="tabular-nums whitespace-nowrap">{money(income - extra)}</dd></div>
					<div class="flex justify-between gap-2"><dt class="text-muted min-w-0"><a href="/regulars#income" class="hover:text-text">{t('month.incomeOther')}</a></dt><dd class="tabular-nums whitespace-nowrap">{money(extra)}</dd></div>
				</dl>
			{:else if incomeOwn}
				<p class="mt-2 text-muted">{t('month.incomeOwn')}</p>
			{/if}
		</div>

		<div class="min-w-0">
			<div class="font-medium text-muted">{t('month.goesOut')}</div>
			<div class="text-lg font-bold tabular-nums mt-0.5">{money(totals.out)}</div>
			{#if out.length}
				<dl class="mt-2 space-y-1">
					{#each out as l (l.key)}
						<div class="flex justify-between gap-2">
							<dt class="text-muted min-w-0 flex items-baseline gap-1.5"><i class="size-2 rounded-full shrink-0 translate-y-[-1px] {l.color}"></i>{t(l.key)}</dt>
							<dd class="tabular-nums whitespace-nowrap">{money(l.amount)}</dd>
						</div>
					{/each}
					{#if totals.adjusted}
						<div class="flex justify-between gap-2 text-muted">
							<dt class="min-w-0 flex items-baseline gap-1.5"><i class="size-2 rounded-full shrink-0 translate-y-[-1px] border border-current"></i>{t('month.skipped')}</dt>
							<dd class="tabular-nums whitespace-nowrap line-through">{money(totals.adjusted)}</dd>
						</div>
					{/if}
				</dl>
			{/if}
		</div>
	</div>
</section>
