<script lang="ts" module>
	import type { Status } from '$lib/types';

	/** Colours for each status: the same in pills, chips and the bar. */
	export const STATUS_STYLE: Record<Status, { pill: string; dot: string }> = {
		todo: { pill: 'bg-surface-2 text-muted', dot: 'bg-primary' },
		paid: { pill: 'bg-success-soft text-success', dot: 'bg-success' },
		adjusted: { pill: 'bg-warning-soft text-warning', dot: 'bg-warning' },
		not_paid: { pill: 'bg-danger-soft text-danger', dot: 'bg-danger' }
	};
</script>

<script lang="ts">
	// A row's status. Tapping it opens the four choices right there, so
	// marking a month off is one tap per row.
	import { Check, ChevronDown } from '@lucide/svelte';
	import { scale } from 'svelte/transition';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { STATUSES } from '$lib/types';

	const label = (s: Status) => t(`status.${s}` as MessageKey);
	const hint = (s: Status) => t(`status.${s}Hint` as MessageKey);

	let { status, onpick, disabled = false }: { status: Status; onpick: (s: Status) => void; disabled?: boolean } = $props();

	let open = $state(false);
	let btn: HTMLButtonElement;
	let menu = $state<HTMLDivElement>();
	let pos = $state({ left: 0, top: 0 });

	function toggle(e: MouseEvent) {
		e.stopPropagation();
		if (open) return (open = false);
		const r = btn.getBoundingClientRect();
		pos = { left: Math.max(8, Math.min(r.right - 232, window.innerWidth - 240)), top: r.bottom + 6 };
		open = true;
	}

	$effect(() => {
		if (!open || !menu) return;
		const r = menu.getBoundingClientRect();
		if (r.bottom > window.innerHeight - 8) pos = { ...pos, top: Math.max(8, btn.getBoundingClientRect().top - r.height - 6) };
		menu.querySelector<HTMLButtonElement>('[aria-checked="true"]')?.focus();
		const close = (e: Event) => {
			if (e.type === 'keydown' && (e as KeyboardEvent).key !== 'Escape') return;
			if (e.type === 'pointerdown' && (menu?.contains(e.target as Node) || btn.contains(e.target as Node))) return;
			open = false;
		};
		const id = setTimeout(() => {
			window.addEventListener('pointerdown', close);
			window.addEventListener('keydown', close);
			window.addEventListener('scroll', close, true);
		});
		return () => {
			clearTimeout(id);
			window.removeEventListener('pointerdown', close);
			window.removeEventListener('keydown', close);
			window.removeEventListener('scroll', close, true);
		};
	});
</script>

<button
	bind:this={btn}
	type="button"
	{disabled}
	class="inline-flex items-center justify-center gap-1 h-7 pl-2.5 pr-1.5 sm:min-w-[6.5rem] sm:justify-between rounded-lg text-xs font-semibold whitespace-nowrap
		{STATUS_STYLE[status].pill} disabled:opacity-60"
	aria-haspopup="menu"
	aria-expanded={open}
	aria-label={t('status.change', { status: label(status) })}
	onclick={toggle}
>
	{label(status)}<ChevronDown size={13} />
</button>

{#if open}
	<div
		bind:this={menu}
		role="menu"
		tabindex="-1"
		class="fixed z-[55] w-58 py-1.5 rounded-2xl bg-surface border border-border shadow-xl"
		style="left:{pos.left}px;top:{pos.top}px"
		transition:scale={{ start: 0.95, duration: 110 }}
	>
		{#each STATUSES as s (s)}
			<button
				role="menuitemradio"
				aria-checked={s === status}
				class="w-full flex items-center gap-3 px-3.5 py-2 text-left hover:bg-surface-2 focus:bg-surface-2 focus:outline-none"
				onclick={(e) => {
					e.stopPropagation();
					open = false;
					if (s !== status) onpick(s);
				}}
			>
				<span class="size-2.5 rounded-full shrink-0 {STATUS_STYLE[s].dot}"></span>
				<span class="flex-1 min-w-0">
					<span class="block text-sm font-medium">{label(s)}</span>
					<span class="block text-xs text-muted">{hint(s)}</span>
				</span>
				{#if s === status}<Check size={16} class="text-primary" />{/if}
			</button>
		{/each}
	</div>
{/if}
