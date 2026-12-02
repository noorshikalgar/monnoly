<script lang="ts">
	// The months ahead: will each one be bearable? Card bills come in before
	// their month starts, so this is where the next months get planned.
	import { ChevronRight } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { changes, setMonth } from '$lib/data.svelte';
	import { formatMoney, monthName, thisMonth } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { MonthTotals } from '$lib/types';

	const me = $derived(currentMe());
	let months = $state<MonthTotals[] | null>(null);
	let n = $state(6);

	$effect(() => {
		void changes.version;
		const count = n;
		untrack(() => api.outlook(thisMonth(), count).then((m) => (months = m)).catch(reportError));
	});

	const money = (p: number) => formatMoney(p, me.currency);
	const scale = $derived(Math.max(1, ...(months ?? []).map((m) => Math.max(m.income, m.out))));
	const COLOR = { bearable: 'text-success', tight: 'text-warning', not_bearable: 'text-danger' };
	const DOT = { bearable: 'bg-success', tight: 'bg-warning', not_bearable: 'bg-danger' };

	function open(month: string) {
		setMonth(month);
		goto('/');
	}
</script>

<svelte:head><title>{t('nav.ahead')} · Monnoly</title></svelte:head>

<div class="pt-4 lg:pt-6 max-w-3xl space-y-4">
	<div>
		<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('ahead.title')}</h1>
		<p class="text-sm text-muted">{t('ahead.subtitle')}</p>
	</div>

	{#if months}
		<ul class="card divide-y divide-border overflow-hidden">
			{#each months as m, i (m.month)}
				<li>
					<button class="w-full flex items-center gap-3 px-4 py-3.5 text-left hover:bg-surface-2/60" onclick={() => open(m.month)}>
						<span class="w-12 shrink-0">
							<span class="block font-semibold">{monthName(m.month)}</span>
							<span class="block text-xs text-muted">{i === 0 ? t('ahead.now') : m.month.slice(0, 4)}</span>
						</span>
						<span class="flex-1 min-w-0">
							<span class="relative block h-2.5 rounded-full bg-surface-2 overflow-hidden">
								<span class="absolute inset-y-0 left-0 rounded-full {i === 0 ? 'bg-primary' : 'bg-accent'}" style="width:{Math.min(100, (m.out / scale) * 100)}%"></span>
								{#if m.income}<span class="absolute inset-y-0 w-0.5 bg-success" style="left:{Math.min(99.5, (m.income / scale) * 100)}%"></span>{/if}
							</span>
							<span class="block text-xs text-muted mt-1.5 truncate">
								{t('ahead.out', { amount: money(m.out) })}{#if m.estimated}{' · '}<span class="text-accent">{t('month.estCount', { n: m.estimated })}</span>{/if}
							</span>
						</span>
						<span class="text-right shrink-0">
							<span class="block font-semibold tabular-nums {COLOR[m.verdict]}">{money(m.left)}</span>
							<span class="flex items-center justify-end gap-1 text-xs text-muted"><span class="size-1.5 rounded-full {DOT[m.verdict]}"></span>{t(`verdict.${m.verdict}` as MessageKey)}</span>
						</span>
						<ChevronRight size={16} class="text-muted shrink-0" />
					</button>
				</li>
			{/each}
		</ul>
		{#if n < 12}<button class="btn-outline w-full" onclick={() => (n = 12)}>{t('ahead.more')}</button>{/if}
		<p class="text-xs text-muted px-1 leading-relaxed">{t('ahead.hint')}</p>
	{:else}
		<div class="card h-72 animate-pulse"></div>
	{/if}
</div>
