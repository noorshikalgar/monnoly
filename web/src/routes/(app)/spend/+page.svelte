<script lang="ts">
	// Day-to-day spending: groceries, fuel, a meal out. Quick to add, summed
	// by category, and counted in the month's left over. For this month it
	// also says how much can still be spent each day.
	import { Gauge, Plus, Settings2, Wallet } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import CategorySheet from '$lib/components/CategorySheet.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import GroupIcon from '$lib/components/GroupIcon.svelte';
	import MonthPicker from '$lib/components/MonthPicker.svelte';
	import SpendSheet from '$lib/components/SpendSheet.svelte';
	import { category, changed, changes, data, view } from '$lib/data.svelte';
	import { dayLabel, formatMoney, monthLabel, parseAmount, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { totals as sum } from '$lib/month';
	import { privacy } from '$lib/privacy.svelte';
	import { byCategory, byDay, safePerDay } from '$lib/spend';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { MonthView, Spend } from '$lib/types';

	const me = $derived(currentMe());
	const money = (p: number) => formatMoney(p, me.currency);

	let spends = $state<Spend[] | null>(null);
	let mv = $state<MonthView | null>(null);
	let editing = $state<Spend | null>(null);
	let managing = $state(false);

	$effect(() => {
		const month = view.month;
		void changes.version;
		untrack(() => {
			Promise.all([api.spends(month), api.month(month)])
				.then(([s, m]) => {
					if (m.month !== view.month) return;
					spends = s;
					mv = m;
				})
				.catch(reportError);
		});
	});

	const visible = $derived(data.categories.filter((c) => !c.hidden));
	const total = $derived((spends ?? []).reduce((a, s) => a + s.amount, 0));
	const days = $derived(byDay(spends ?? []));
	const cats = $derived(byCategory(spends ?? []));
	const left = $derived.by(() => {
		if (!mv) return null;
		const extra = mv.extra_income.reduce((a, i) => a + i.amount, 0);
		return sum(mv.items, mv.income + extra, mv.cushion_pct, mv.spent).left;
	});
	const perDay = $derived(left === null || !mv ? null : safePerDay(left, mv.month, today()));

	// Quick add. The date stays in the month being looked at.
	let amount = $state('');
	let catId = $state('');
	let note = $state('');
	let date = $state(today());
	let busy = $state(false);
	$effect(() => {
		if (!catId && visible.length) catId = visible[0].id;
	});
	$effect(() => {
		const month = view.month;
		untrack(() => {
			if (date.slice(0, 7) !== month) date = today().slice(0, 7) === month ? today() : `${month}-01`;
		});
	});
	const first = $derived(`${view.month}-01`);
	const last = $derived.by(() => {
		const [y, m] = view.month.split('-').map(Number);
		return `${view.month}-${String(new Date(y, m, 0).getDate()).padStart(2, '0')}`;
	});

	async function add(e: SubmitEvent) {
		e.preventDefault();
		const paise = parseAmount(amount);
		if (paise === null) return toast(t('item.badAmount'), 'error');
		if (!catId) return toast(t('spend.pickCategory'), 'error');
		busy = true;
		try {
			await api.createSpend({ date, category_id: catId, amount: paise, note: note.trim() || null });
			amount = '';
			note = '';
			changed();
			toast(t('spend.added'), 'success');
		} catch (err) {
			reportError(err);
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head><title>{t('nav.spend')} · Monnoly</title></svelte:head>

<div class="pt-4 lg:pt-6 max-w-3xl space-y-4">
	<div class="flex flex-wrap items-center gap-3">
		<div class="flex-1 min-w-[12rem]">
			<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('nav.spend')}</h1>
			<p class="text-sm text-muted">{t('spend.subtitle')}</p>
		</div>
		<div class="flex items-center"><MonthPicker /></div>
	</div>

	<div class="grid sm:grid-cols-2 gap-3">
		<div class="card p-4 flex items-center gap-3">
			<span class="size-10 rounded-xl bg-accent-soft text-accent grid place-items-center shrink-0"><Wallet size={20} /></span>
			<div class="min-w-0">
				<div class="text-xs text-muted">{t('spend.total', { month: monthLabel(view.month) })}</div>
				<div class="text-xl font-bold tabular-nums">{money(total)}</div>
			</div>
		</div>
		{#if perDay !== null}
			<div class="card p-4 flex items-center gap-3">
				<span class="size-10 rounded-xl grid place-items-center shrink-0 {perDay > 0 ? 'bg-success-soft text-success' : 'bg-danger-soft text-danger'}"><Gauge size={20} /></span>
				<div class="min-w-0">
					<div class="text-xs text-muted">{t('spend.perDay')}</div>
					<div class="text-xl font-bold tabular-nums {perDay > 0 ? '' : 'text-danger'}">{money(Math.floor(perDay / 100) * 100)}</div>
					<div class="text-xs text-muted">{perDay > 0 ? t('spend.perDayHint') : t('spend.perDayNone')}</div>
				</div>
			</div>
		{/if}
	</div>

	<form class="card p-4 space-y-3" onsubmit={add} aria-label={t('spend.add')}>
		<div class="grid grid-cols-[1fr_auto] gap-3">
			<div class="relative">
				<label class="sr-only" for="s-amt">{t('item.amount')}</label>
				<span class="absolute left-4 top-1/2 -translate-y-1/2 text-xl font-semibold text-muted">₹</span>
				<input id="s-amt" class="input h-12 pl-9 text-xl font-semibold tabular-nums" inputmode="decimal" type={privacy.hidden ? 'password' : 'text'} autocomplete="off" bind:value={amount} placeholder="0" required />
			</div>
			<div>
				<label class="sr-only" for="s-date">{t('spend.date')}</label>
				<input id="s-date" class="input h-12 tabular-nums" type="date" min={first} max={last} bind:value={date} required />
			</div>
		</div>
		<fieldset>
			<legend class="sr-only">{t('spend.category')}</legend>
			<div class="flex flex-wrap gap-2">
				{#each visible as c (c.id)}
					<button type="button" class="chip h-9 px-2.5 {catId === c.id ? 'chip-on' : ''}" aria-pressed={catId === c.id} onclick={() => (catId = c.id)}>
						<GroupIcon icon={c.icon} color={c.color} size={20} />{c.name}
					</button>
				{/each}
				<button type="button" class="chip h-9 px-2.5 text-muted" onclick={() => (managing = true)}><Settings2 size={16} />{t('spend.categories')}</button>
			</div>
		</fieldset>
		<div class="flex gap-3">
			<label class="sr-only" for="s-note">{t('item.note')}</label>
			<input id="s-note" class="input flex-1" bind:value={note} maxlength="200" placeholder={t('spend.notePlaceholder')} />
			<button class="btn-primary shrink-0" disabled={busy}><Plus size={18} />{t('spend.addButton')}</button>
		</div>
	</form>

	{#if spends && spends.length}
		<section class="card p-4 sm:p-5" aria-labelledby="by-cat">
			<h2 id="by-cat" class="font-semibold mb-3">{t('spend.byCategory')}</h2>
			<ul class="space-y-2.5">
				{#each cats as c (c.id)}
					{@const info = category(c.id)}
					<li>
						<div class="flex items-center gap-2.5 text-sm">
							<GroupIcon icon={info?.icon ?? 'receipt'} color={info?.color ?? '#64748b'} size={24} />
							<span class="flex-1 truncate font-medium">{info?.name ?? '?'}</span>
							<span class="tabular-nums font-semibold">{money(c.total)}</span>
							{#if !privacy.hidden}<span class="w-10 text-right text-xs text-muted tabular-nums">{Math.round(c.share * 100)}%</span>{/if}
						</div>
						<div class="mt-1 ml-[2.125rem] h-1.5 rounded-full bg-surface-2 overflow-hidden" aria-hidden="true">
							<span class="block h-full rounded-full" style="width:{c.share * 100}%;background:{info?.color ?? '#64748b'}"></span>
						</div>
					</li>
				{/each}
			</ul>
		</section>

		<div class="card overflow-hidden">
			{#each days as d (d.date)}
				<div class="flex items-center justify-between px-4 h-10 bg-surface-2/60 border-b border-border text-sm font-semibold">
					<span>{dayLabel(d.date)}{#if d.date === today()}<span class="text-muted font-medium">{' · '}{t('spend.today')}</span>{/if}</span>
					<span class="tabular-nums">{money(d.total)}</span>
				</div>
				<ul class="divide-y divide-border border-b border-border last:border-b-0">
					{#each d.items as s (s.id)}
						{@const c = category(s.category_id)}
						<li>
							<button class="w-full flex items-center gap-3 px-4 py-2.5 text-left hover:bg-surface-2/60" onclick={() => (editing = s)}>
								<GroupIcon icon={c?.icon ?? 'receipt'} color={c?.color ?? '#64748b'} size={30} />
								<span class="flex-1 min-w-0">
									<span class="block font-medium truncate">{s.note || c?.name}</span>
									{#if s.note}<span class="block text-xs text-muted truncate">{c?.name}</span>{/if}
								</span>
								<span class="font-semibold tabular-nums">{money(s.amount)}</span>
							</button>
						</li>
					{/each}
				</ul>
			{/each}
		</div>
		<p class="text-xs text-muted px-1">{t('spend.howItWorks')}</p>
	{:else if spends}
		<EmptyState title={t('spend.emptyTitle')} body={t('spend.emptyBody')}>
			{#snippet icon()}<Wallet size={28} />{/snippet}
		</EmptyState>
	{/if}
</div>

{#if editing}<SpendSheet spend={editing} onclose={() => (editing = null)} />{/if}
{#if managing}<CategorySheet onclose={() => (managing = false)} />{/if}
