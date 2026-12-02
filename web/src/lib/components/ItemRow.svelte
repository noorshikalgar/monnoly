<script lang="ts">
	// One row of a month's list: name, due day, amount and status. Tapping the
	// row opens it; tapping the status changes it in place.
	import { ArrowRightFromLine, Repeat } from '@lucide/svelte';
	import { dueLabel, formatMoney, monthName } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { urgency } from '$lib/month';
	import { currentMe } from '$lib/stores.svelte';
	import type { Item, Status } from '$lib/types';
	import StatusPill from './StatusPill.svelte';

	let {
		item,
		today,
		color,
		onopen,
		onstatus
	}: { item: Item; today: string; color?: string; onopen: () => void; onstatus: (s: Status) => void } = $props();

	const me = $derived(currentMe());
	const urgent = $derived(urgency(item, today));
	const dim = $derived(item.status === 'adjusted');
	const every = $derived(
		item.every_months === 12 ? t('every.yearlyShort') : item.every_months > 1 ? t('every.monthsShort', { n: item.every_months }) : null
	);
</script>

<div
	class="group flex items-center gap-3 px-4 min-h-[3.75rem] sm:min-h-[3.25rem] py-2 hover:bg-surface-2/60 cursor-pointer"
	role="button"
	tabindex="0"
	onclick={onopen}
	onkeydown={(e) => {
		if (e.key === 'Enter' && e.target === e.currentTarget) onopen();
	}}
>
	{#if color}<span class="w-1 self-stretch rounded-full shrink-0" style="background:{color}" aria-hidden="true"></span>{/if}
	<div class="flex-1 min-w-0">
		<div class="flex items-center gap-1.5 min-w-0">
			<span class="truncate font-medium {dim ? 'text-muted' : ''}">{item.name}</span>
			{#if item.estimated}<span class="tag bg-accent-soft text-accent">{t('item.est')}</span>{/if}
			{#if every}<span class="tag bg-surface-2 text-muted"><Repeat size={10} />{every}</span>{/if}
			{#if item.carried_from}<span class="tag bg-danger-soft text-danger" title={t('item.carriedFrom', { month: monthName(item.carried_from, 'long') })}><ArrowRightFromLine size={10} />{monthName(item.carried_from)}</span>{/if}
		</div>
		<div class="text-xs truncate mt-0.5 {urgent === 'late' ? 'text-danger font-semibold' : urgent ? 'text-warning font-semibold' : 'text-muted'}">
			{#if urgent === 'late'}{t('due.late', { date: dueLabel(item.month, item.due_day) })}
			{:else if urgent === 'today'}{t('due.today')}
			{:else if urgent === 'soon'}{t('due.inDays', { n: item.due_day - Number(today.slice(8, 10)) })}
			{:else}{t('due.on', { date: dueLabel(item.month, item.due_day) })}{/if}
			{#if item.note}<span class="text-muted font-normal"> · {item.note}</span>{/if}
		</div>
	</div>
	<div class="flex flex-col items-end gap-1 shrink-0 sm:flex-row sm:items-center sm:gap-3">
		<span class="font-semibold tabular-nums sm:min-w-24 sm:text-right {dim ? 'line-through text-muted' : ''}">{formatMoney(item.amount, me.currency)}</span>
		<StatusPill status={item.status} onpick={onstatus} />
	</div>
</div>
