<script lang="ts">
	// Regulars: what comes back every month, quarter or year. Added once,
	// they fill every month by themselves.
	import { HandCoins, Plus, Repeat } from '@lucide/svelte';
	import IncomeSheet from '$lib/components/IncomeSheet.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import GroupIcon from '$lib/components/GroupIcon.svelte';
	import Starter from '$lib/components/Starter.svelte';
	import { data } from '$lib/data.svelte';
	import { formatMoney, monthLabel, thisMonth } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { Income, Regular } from '$lib/types';
	import { ui } from '$lib/ui.svelte';

	const me = $derived(currentMe());
	const now = thisMonth();
	const active = $derived(data.regulars.filter((r) => !r.end_month || r.end_month >= now));
	const ended = $derived(data.regulars.filter((r) => r.end_month && r.end_month < now));
	/** What the regulars cost in an average month (a yearly one counts 1/12). */
	const perMonth = $derived(active.reduce((a, r) => a + r.amount / r.every_months, 0));
	const sections = $derived(data.groups.map((g) => ({ g, items: active.filter((r) => r.group_id === g.id) })).filter((s) => s.items.length));

	const EVERY: Record<number, MessageKey> = { 1: 'every.monthly', 2: 'every.two', 3: 'every.quarterly', 6: 'every.six', 12: 'every.yearly' };
	const money = (p: number) => formatMoney(Math.round(p / 100) * 100, me.currency);

	// Other income: what still comes (or came this month), and what is over.
	let incomeSheet = $state<{ edit?: Income } | null>(null);
	const incomeOver = (i: Income) => (i.every_months === 0 ? i.start_month < now : !!i.end_month && i.end_month < now);
	const incomes = $derived(data.incomes.filter((i) => !incomeOver(i)));
	const incomesOver = $derived(data.incomes.filter(incomeOver));
	const incomePerMonth = $derived(incomes.filter((i) => i.every_months > 0).reduce((a, i) => a + i.amount / i.every_months, 0));
	function incomeLine(i: Income) {
		if (i.every_months === 0) return t('income.onceIn', { month: monthLabel(i.start_month, 'short') });
		const parts = [t(EVERY[i.every_months])];
		if (i.start_month > now) parts.push(t('regular.from', { month: monthLabel(i.start_month, 'short') }));
		if (i.end_month) parts.push(t('regular.until', { month: monthLabel(i.end_month, 'short') }));
		return parts.join(' · ');
	}

	function line(r: Regular) {
		const parts = [t(EVERY[r.every_months]), t('regular.dueDay', { day: r.due_day })];
		if (r.start_month > now) parts.push(t('regular.from', { month: monthLabel(r.start_month, 'short') }));
		if (r.end_month) parts.push(t('regular.until', { month: monthLabel(r.end_month, 'short') }));
		return parts.join(' · ');
	}
</script>

<svelte:head><title>{t('nav.regulars')} · Monnoly</title></svelte:head>

<div class="pt-4 lg:pt-6 max-w-3xl space-y-4">
	<div class="flex items-center gap-3">
		<div class="flex-1 min-w-0">
			<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('nav.regulars')}</h1>
			<p class="text-sm text-muted">{t('regular.subtitle')}</p>
		</div>
		<button class="btn-primary hidden lg:inline-flex" onclick={() => (ui.regular = {})}><Plus size={18} />{t('regular.add')}</button>
	</div>

	{#if active.length}
		<div class="card p-4 flex items-center gap-3">
			<span class="size-10 rounded-xl bg-primary-soft text-primary grid place-items-center"><Repeat size={20} /></span>
			<div>
				<div class="text-xs text-muted">{t('regular.perMonth')}</div>
				<div class="text-xl font-bold tabular-nums">{money(perMonth)}</div>
			</div>
		</div>

		<div class="card overflow-hidden">
			{#each sections as s (s.g.id)}
				<div class="flex items-center gap-2.5 px-4 h-11 bg-surface-2/60 border-b border-border text-sm font-semibold">
					<GroupIcon icon={s.g.icon} color={s.g.color} size={24} />{s.g.name}
					<span class="text-xs text-muted font-medium">{s.items.length}</span>
				</div>
				<ul class="divide-y divide-border border-b border-border last:border-b-0">
					{#each s.items as r (r.id)}
						<li>
							<button class="w-full flex items-center gap-3 px-4 py-3 text-left hover:bg-surface-2/60" onclick={() => (ui.regular = { edit: r })}>
								<span class="flex-1 min-w-0">
									<span class="flex items-center gap-1.5">
										<span class="font-medium truncate">{r.name}</span>
										{#if r.varies}<span class="tag bg-accent-soft text-accent">{t('regular.variesTag')}</span>{/if}
									</span>
									<span class="block text-xs text-muted truncate mt-0.5">{line(r)}{#if r.note}{' · '}{r.note}{/if}</span>
								</span>
								<span class="font-semibold tabular-nums">{r.varies ? '~' : ''}{money(r.amount)}</span>
							</button>
						</li>
					{/each}
				</ul>
			{/each}
		</div>
		<p class="text-xs text-muted px-1">{t('regular.howItWorks')}</p>
	{:else}
		<Starter />
	{/if}

	{#if ended.length}
		<details class="card overflow-hidden">
			<summary class="px-4 h-11 flex items-center text-sm font-semibold text-muted">{t('regular.ended', { n: ended.length })}</summary>
			<ul class="divide-y divide-border border-t border-border">
				{#each ended as r (r.id)}
					<li>
						<button class="w-full flex items-center gap-3 px-4 py-3 text-left text-muted hover:bg-surface-2/60" onclick={() => (ui.regular = { edit: r })}>
							<span class="flex-1 truncate">{r.name}{' · '}{line(r)}</span><span class="tabular-nums">{money(r.amount)}</span>
						</button>
					</li>
				{/each}
			</ul>
		</details>
	{/if}
	<section id="income" class="card overflow-hidden scroll-mt-20" aria-labelledby="income-h">
		<div class="flex items-center gap-3 p-4">
			<span class="size-10 rounded-xl bg-success-soft text-success grid place-items-center shrink-0"><HandCoins size={20} /></span>
			<div class="flex-1 min-w-0">
				<h2 id="income-h" class="font-semibold">{t('income.title')}</h2>
				<p class="text-xs text-muted">{incomes.some((i) => i.every_months > 0) ? t('income.perMonth', { amount: money(incomePerMonth) }) : t('income.subtitle')}</p>
			</div>
			<button class="btn-outline h-9 px-3 shrink-0" onclick={() => (incomeSheet = {})}><Plus size={16} />{t('income.add')}</button>
		</div>
		{#if incomes.length}
			<ul class="divide-y divide-border border-t border-border">
				{#each incomes as i (i.id)}
					<li>
						<button class="w-full flex items-center gap-3 px-4 py-3 text-left hover:bg-surface-2/60" onclick={() => (incomeSheet = { edit: i })}>
							<span class="flex-1 min-w-0">
								<span class="block font-medium truncate">{i.name}</span>
								<span class="block text-xs text-muted truncate mt-0.5">{incomeLine(i)}{#if i.note}{' · '}{i.note}{/if}</span>
							</span>
							<span class="font-semibold tabular-nums text-success">+{money(i.amount)}</span>
						</button>
					</li>
				{/each}
			</ul>
		{/if}
		{#if incomesOver.length}
			<details class="border-t border-border">
				<summary class="px-4 h-10 flex items-center text-sm font-semibold text-muted">{t('income.over', { n: incomesOver.length })}</summary>
				<ul class="divide-y divide-border border-t border-border">
					{#each incomesOver as i (i.id)}
						<li>
							<button class="w-full flex items-center gap-3 px-4 py-2.5 text-left text-muted hover:bg-surface-2/60" onclick={() => (incomeSheet = { edit: i })}>
								<span class="flex-1 truncate">{i.name}{' · '}{incomeLine(i)}</span><span class="tabular-nums">{money(i.amount)}</span>
							</button>
						</li>
					{/each}
				</ul>
			</details>
		{/if}
	</section>
</div>

{#if incomeSheet}<IncomeSheet edit={incomeSheet.edit} onclose={() => (incomeSheet = null)} />{/if}

