<script lang="ts">
	// Regulars: what comes back every month, quarter or year. Added once,
	// they fill every month by themselves.
	import { Plus, Repeat } from '@lucide/svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import GroupIcon from '$lib/components/GroupIcon.svelte';
	import Starter from '$lib/components/Starter.svelte';
	import { data } from '$lib/data.svelte';
	import { formatMoney, monthLabel, thisMonth } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { Regular } from '$lib/types';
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
</div>
