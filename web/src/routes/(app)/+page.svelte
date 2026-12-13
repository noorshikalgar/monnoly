<script lang="ts">
	// The month: every payment on one list, grouped, with the verdict on top.
	import { ArrowDownWideNarrow, ArrowRight, CalendarClock, ChevronDown, Info, ListChecks, Plus } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import GroupIcon from '$lib/components/GroupIcon.svelte';
	import ItemRow from '$lib/components/ItemRow.svelte';
	import Menu from '$lib/components/Menu.svelte';
	import MonthPicker from '$lib/components/MonthPicker.svelte';
	import Starter from '$lib/components/Starter.svelte';
	import { STATUS_STYLE } from '$lib/components/StatusPill.svelte';
	import VerdictCard from '$lib/components/VerdictCard.svelte';
	import { changed, changes, data, setMonth, view } from '$lib/data.svelte';
	import { amountInputValue, formatMoney, monthLabel, parseAmount, shiftMonth, today } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { applyFilter, totals as sum, type Filter } from '$lib/month';
	import { privacy } from '$lib/privacy.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { Item, MonthTotals, MonthView, Status } from '$lib/types';
	import { promptDialog, ui } from '$lib/ui.svelte';

	type Sort = 'due' | 'amount' | 'flat';

	const me = $derived(currentMe());
	let mv = $state<MonthView | null>(null);
	let next = $state<MonthTotals | null>(null);
	let filter = $state<Filter>(load('monnoly-filter', 'all') as Filter);
	let sort = $state<Sort>(load('monnoly-sort', 'due') as Sort);
	let closed = $state<Record<string, boolean>>({});
	let sortMenu = $state<{ x: number; y: number } | null>(null);
	const day = today();

	function load(key: string, fallback: string) {
		try {
			return localStorage.getItem(key) ?? fallback;
		} catch {
			return fallback;
		}
	}
	function remember(key: string, value: string) {
		try {
			localStorage.setItem(key, value);
		} catch {
			/* ignore */
		}
	}

	$effect(() => {
		const month = view.month;
		void changes.version;
		untrack(() => {
			api.month(month).then((m) => {
				if (m.month === view.month) mv = m;
			}).catch(reportError);
			api.outlook(shiftMonth(month, 1), 1).then(([n]) => (next = n)).catch(() => (next = null));
		});
	});

	const ahead = $derived(!!mv && mv.month > mv.today);
	const past = $derived(!!mv && mv.month < mv.today);
	const extra = $derived(mv ? mv.extra_income.reduce((a, i) => a + i.amount, 0) : 0);
	const totals = $derived(mv ? sum(mv.items, mv.income + extra, mv.cushion_pct, mv.spent) : null);
	const shown = $derived(mv ? applyFilter(mv.items, filter) : []);
	const ordered = $derived(
		sort === 'amount' ? [...shown].sort((a, b) => b.amount - a.amount) : [...shown].sort((a, b) => a.due_day - b.due_day || a.name.localeCompare(b.name))
	);
	const sections = $derived(
		sort === 'flat'
			? [{ group: null, items: ordered }]
			: data.groups.map((g) => ({ group: g, items: ordered.filter((i) => i.group_id === g.id) })).filter((s) => s.items.length)
	);
	const estimates = $derived(mv ? mv.items.filter((i) => i.estimated && i.status !== 'adjusted').length : 0);
	const empty = $derived(!!mv && mv.items.length === 0);

	const FILTERS: { id: Filter; key: MessageKey }[] = [
		{ id: 'all', key: 'filter.all' },
		{ id: 'todo', key: 'status.todo' },
		{ id: 'paid', key: 'status.paid' },
		{ id: 'adjusted', key: 'status.adjusted' },
		{ id: 'not_paid', key: 'status.not_paid' }
	];

	const money = (p: number) => formatMoney(p, me.currency);

	async function setStatus(item: Item, status: Status) {
		if (!mv) return;
		const before = item.status;
		// Show it at once; put it back if the server says no.
		mv.items = mv.items.map((i) => (i.id === item.id ? { ...i, status } : i));
		try {
			await api.updateItem(item.id, { status });
			changed();
		} catch (e) {
			mv.items = mv.items.map((i) => (i.id === item.id ? { ...i, status: before } : i));
			reportError(e);
		}
	}

	async function editIncome() {
		if (!mv) return;
		const value = await promptDialog({
			title: t('month.incomeTitle', { month: monthLabel(mv.month) }),
			label: t('month.incomeLabel'),
			value: amountInputValue(mv.income),
			confirmLabel: t('common.save'),
			inputType: privacy.hidden ? 'password' : 'text',
			allowEmpty: true
		});
		if (value === null) return;
		const paise = value.trim() === '' ? null : parseAmount(value, true);
		if (value.trim() !== '' && paise === null) return toast(t('item.badAmount'), 'error');
		try {
			await api.setIncome(mv.month, paise);
			changed();
		} catch (e) {
			reportError(e);
		}
	}

	function pickFilter(f: Filter) {
		filter = f;
		remember('monnoly-filter', f);
	}
	function pickSort(s: Sort) {
		sort = s;
		remember('monnoly-sort', s);
	}
	function count(f: Filter) {
		return f === 'all' ? (mv?.items.length ?? 0) : (totals?.count[f] ?? 0);
	}
</script>

<svelte:head><title>{monthLabel(view.month)} · Monnoly</title></svelte:head>

<div class="pt-3 lg:pt-6 lg:grid lg:grid-cols-[minmax(0,1fr)_20rem] lg:gap-6 lg:items-start">
	<div class="space-y-4 min-w-0">
		<div class="flex items-center justify-center lg:justify-start gap-2 flex-wrap">
			<MonthPicker />
		</div>

		{#if mv && totals && !empty}
			{#if ahead}
				<div class="flex gap-2.5 items-start p-3 rounded-2xl bg-accent-soft text-accent text-sm">
					<CalendarClock size={18} class="shrink-0 mt-0.5" />
					<span>{estimates ? t('month.aheadEst', { n: estimates }) : t('month.ahead')}</span>
				</div>
			{:else if past && totals.count.todo}
				<div class="flex gap-2.5 items-start p-3 rounded-2xl bg-warning-soft text-warning text-sm">
					<Info size={18} class="shrink-0 mt-0.5" />
					<span>{t('month.pastTodo', { n: totals.count.todo })}</span>
				</div>
			{/if}

			<VerdictCard {totals} income={mv.income + extra} {extra} incomeOwn={mv.income_own} {ahead} onincome={editIncome} />

			<!-- Filters, then sort. Scrolls sideways on a narrow phone. -->
			<div class="flex items-center gap-2">
				<div class="flex gap-1.5 overflow-x-auto no-scrollbar -mx-4 px-4 lg:mx-0 lg:px-0 flex-1" role="radiogroup" aria-label={t('filter.label')}>
					{#each FILTERS as f (f.id)}
						{@const on = filter === f.id}
						<button
							role="radio"
							aria-checked={on}
							class="chip h-9 px-3 shrink-0 {on ? 'chip-on' : ''}"
							onclick={() => pickFilter(f.id)}
						>
							{#if f.id !== 'all'}<span class="size-2 rounded-full {STATUS_STYLE[f.id].dot}"></span>{/if}
							{t(f.key)}
							<span class="text-xs tabular-nums {on ? '' : 'text-muted'}">{count(f.id)}</span>
						</button>
					{/each}
				</div>
				<button
					class="chip h-9 px-2.5 shrink-0"
					aria-label={t('sort.label')}
					onclick={(e) => {
						const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
						sortMenu = { x: r.right - 220, y: r.bottom + 6 };
					}}
				>
					<ArrowDownWideNarrow size={16} /><span class="hidden sm:inline">{t(`sort.${sort}` as MessageKey)}</span>
				</button>
			</div>

			<div class="card overflow-hidden">
				{#if shown.length === 0}
					<p class="text-center text-sm text-muted py-10 px-6">{t('filter.none', { status: t(`status.${filter}` as MessageKey) })}</p>
				{/if}
				{#each sections as s (s.group?.id ?? 'flat')}
					{@const isClosed = s.group ? closed[s.group.id] : false}
					{#if s.group}
						{@const g = s.group}
						<button
							class="w-full flex items-center gap-2.5 px-4 h-11 bg-surface-2/60 border-b border-border text-sm font-semibold"
							aria-expanded={!isClosed}
							onclick={() => (closed[g.id] = !closed[g.id])}
						>
							<GroupIcon icon={g.icon} color={g.color} size={24} />
							<span class="truncate">{g.name}</span>
							<span class="text-xs text-muted font-medium">{s.items.length}</span>
							<span class="ml-auto tabular-nums">{money(s.items.filter((i) => i.status !== 'adjusted').reduce((a, i) => a + i.amount, 0))}</span>
							<ChevronDown size={16} class="text-muted transition-transform {isClosed ? '-rotate-90' : ''}" />
						</button>
					{/if}
					{#if !isClosed}
						<div class="divide-y divide-border border-b border-border last:border-b-0">
							{#each s.items as item (item.id)}
								<ItemRow
									{item}
									today={day}
									color={s.group ? undefined : data.groups.find((g) => g.id === item.group_id)?.color}
									onopen={() => (ui.item = { month: mv!.month, edit: item })}
									onstatus={(st) => setStatus(item, st)}
								/>
							{/each}
						</div>
					{/if}
				{/each}
				<div class="flex items-center justify-between px-4 py-3 bg-surface-2 font-bold tabular-nums">
					{#if filter === 'all'}
						<span>{t('month.total')}</span><span>{money(totals.out)}</span>
					{:else}
						<span>{t('month.totalOf', { status: t(`status.${filter}` as MessageKey) })}</span>
						<span>{money(shown.reduce((a, i) => a + i.amount, 0))}</span>
					{/if}
				</div>
			</div>
		{:else if empty && mv}
			{#if totals && (mv.spent || extra)}
				<div class="w-full"><VerdictCard {totals} income={mv.income + extra} {extra} incomeOwn={mv.income_own} {ahead} onincome={editIncome} /></div>
			{/if}
			{#if data.regulars.length === 0}
				<Starter />
			{:else}
				<EmptyState title={t('month.emptyTitle')} body={t('month.emptyBody')}>
					{#snippet icon()}<ListChecks size={36} />{/snippet}
					<button class="btn-primary" onclick={() => (ui.item = { month: mv!.month })}><Plus size={18} />{t('item.add')}</button>
				</EmptyState>
			{/if}
		{:else}
			<div class="card h-64 animate-pulse"></div>
		{/if}
	</div>

	<!-- Beside the list on a computer, below it on a phone. -->
	{#if mv && totals && !empty}
		<aside class="space-y-4 mt-4 lg:mt-0 lg:sticky lg:top-6">
			<section class="card p-4">
				<h2 class="font-semibold text-sm">{t('month.whereItGoes')}</h2>
				<ul class="mt-2 divide-y divide-dashed divide-border text-sm">
					{#each data.groups as g (g.id)}
						{@const total = mv.items.filter((i) => i.group_id === g.id && i.status !== 'adjusted').reduce((a, i) => a + i.amount, 0)}
						{#if total}
							<li class="flex items-center gap-2.5 py-2">
								<GroupIcon icon={g.icon} color={g.color} size={22} />
								<span class="flex-1 truncate text-muted">{g.name}</span>
								<b class="font-semibold tabular-nums">{money(total)}</b>
							</li>
						{/if}
					{/each}
				</ul>
			</section>
			{#if next}
				<button class="card p-4 w-full text-left flex items-center gap-3 hover:bg-surface-2 transition-colors" onclick={() => {
					setMonth(next!.month);
					window.scrollTo({ top: 0 });
				}}>
					<span class="flex-1 min-w-0">
						<span class="block text-xs text-muted">{t('month.nextMonth', { month: monthLabel(next.month) })}</span>
						<span class="block font-semibold tabular-nums {next.left < 0 ? 'text-danger' : next.verdict === 'tight' ? 'text-warning' : 'text-success'}">
							{t('month.leavesLeft', { amount: money(next.left) })}
						</span>
						<span class="block text-xs text-muted">{t(`verdict.${next.verdict}` as MessageKey)}{#if next.estimated}{' · '}{t('month.estCount', { n: next.estimated })}{/if}</span>
					</span>
					<ArrowRight size={18} class="text-muted" />
				</button>
			{/if}
		</aside>
	{/if}
</div>

{#if sortMenu}
	<Menu
		x={sortMenu.x}
		y={sortMenu.y}
		onclose={() => (sortMenu = null)}
		items={[
			{ label: t('sort.due'), run: () => pickSort('due') },
			{ label: t('sort.amount'), run: () => pickSort('amount') },
			{ label: t('sort.flat'), run: () => pickSort('flat') }
		]}
	/>
{/if}
