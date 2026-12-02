<script lang="ts">
	// Adds a row to a month, or opens one to change it. A new row can be made
	// a regular right here ("comes back every month"), so it never has to be
	// typed again.
	import { ArrowRightFromLine, Repeat, Trash2 } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { changed, data, reloadRegulars } from '$lib/data.svelte';
	import { amountInputValue, monthLabel, parseAmount } from '$lib/format';
	import { privacy } from '$lib/privacy.svelte';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import { STATUSES, type Item, type Status } from '$lib/types';
	import { confirmDialog, ui } from '$lib/ui.svelte';
	import GroupIcon from './GroupIcon.svelte';
	import Modal from './Modal.svelte';
	import { STATUS_STYLE } from './StatusPill.svelte';
	import Switch from './Switch.svelte';

	let { month, edit }: { month: string; edit?: Item } = $props();
	// The form starts from the row as it was when the sheet opened.
	const start = untrack(() => edit);

	let amount = $state(start ? amountInputValue(start.amount) : '');
	let name = $state(start?.name ?? '');
	let groupId = $state(start?.group_id ?? data.groups[0]?.id ?? '');
	let dueDay = $state(start?.due_day ?? Math.min(new Date().getDate(), 28));
	let note = $state(start?.note ?? '');
	let status = $state<Status>(start?.status ?? 'todo');
	let repeat = $state(false);
	let varies = $state(false);
	let busy = $state(false);

	const regular = $derived(edit?.regular_id ? data.regulars.find((r) => r.id === edit.regular_id) : undefined);
	const close = () => (ui.item = null);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		const paise = parseAmount(amount, true);
		if (paise === null) return toast(t('item.badAmount'), 'error');
		busy = true;
		try {
			if (edit) {
				const patch: Parameters<typeof api.updateItem>[1] = {};
				if (paise !== edit.amount) patch.amount = paise;
				if (name.trim() !== edit.name) patch.name = name;
				if (groupId !== edit.group_id) patch.group_id = groupId;
				if (dueDay !== edit.due_day) patch.due_day = dueDay;
				if (note.trim() !== (edit.note ?? '')) patch.note = note;
				if (status !== edit.status) patch.status = status;
				if (Object.keys(patch).length) await api.updateItem(edit.id, patch);
			} else if (repeat) {
				await api.createRegular({ group_id: groupId, name, note: note || null, amount: paise, varies, due_day: dueDay, every_months: 1, start_month: month });
				await reloadRegulars();
				toast(t('item.addedRegular'), 'success');
			} else {
				const it = await api.addItem(month, { group_id: groupId, name, note: note || null, amount: paise, due_day: dueDay });
				if (status !== 'todo') await api.updateItem(it.id, { status });
			}
			changed();
			close();
		} catch (err) {
			reportError(err);
		} finally {
			busy = false;
		}
	}

	async function remove() {
		if (!edit) return;
		const ok = await confirmDialog({
			title: t('item.removeTitle'),
			message: t(edit.regular_id ? 'item.removeRegularRow' : 'item.removeOneOff', { name: edit.name, month: monthLabel(month) }),
			confirmLabel: t('item.remove'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deleteItem(edit.id);
			changed();
			close();
		} catch (e) {
			reportError(e);
		}
	}

	async function carry() {
		if (!edit) return;
		try {
			await api.carryItem(edit.id);
			toast(t('item.carried', { month: monthLabel(nextMonth(month)) }), 'success');
			changed();
			close();
		} catch (e) {
			reportError(e);
		}
	}

	function nextMonth(m: string) {
		const [y, mo] = m.split('-').map(Number);
		return mo === 12 ? `${y + 1}-01` : `${y}-${String(mo + 1).padStart(2, '0')}`;
	}

	function openRegular() {
		if (!regular) return;
		ui.item = null;
		ui.regular = { edit: regular };
	}
</script>

<Modal title={edit ? edit.name : t('item.addTitle', { month: monthLabel(month) })} onclose={close}>
	<form id="item-form" class="space-y-4" onsubmit={save}>
		<div>
			<label class="label" for="amt">{t('item.amount')}</label>
			<div class="relative">
				<span class="absolute left-4 top-1/2 -translate-y-1/2 text-2xl font-semibold text-muted">₹</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					id="amt"
					class="input h-14 pl-10 text-2xl font-semibold tabular-nums"
					inputmode="decimal" type={privacy.hidden ? 'password' : 'text'}
					autocomplete="off"
					bind:value={amount}
					placeholder="0"
					required
					autofocus={!edit}
				/>
			</div>
			{#if edit?.estimated}<p class="text-xs text-accent mt-1.5">{t('item.estHint')}</p>{/if}
		</div>

		<div>
			<label class="label" for="nm">{t('item.name')}</label>
			<input id="nm" class="input" bind:value={name} maxlength="60" required placeholder={t('item.namePlaceholder')} />
		</div>

		<fieldset>
			<legend class="label">{t('item.group')}</legend>
			<div class="flex flex-wrap gap-2">
				{#each data.groups as g (g.id)}
					<button type="button" class="chip h-9 px-2.5 {groupId === g.id ? 'chip-on' : ''}" aria-pressed={groupId === g.id} onclick={() => (groupId = g.id)}>
						<GroupIcon icon={g.icon} color={g.color} size={20} />{g.name}
					</button>
				{/each}
			</div>
		</fieldset>

		<div class="grid grid-cols-[7rem_1fr] gap-3">
			<div>
				<label class="label" for="due">{t('item.dueDay')}</label>
				<input id="due" class="input tabular-nums" type="number" min="1" max="31" bind:value={dueDay} required />
			</div>
			<div>
				<label class="label" for="note">{t('item.note')}</label>
				<input id="note" class="input" bind:value={note} maxlength="200" placeholder={t('item.notePlaceholder')} />
			</div>
		</div>

		<fieldset>
			<legend class="label">{t('item.status')}</legend>
			<div class="grid grid-cols-2 sm:grid-cols-4 gap-2">
				{#each STATUSES as s (s)}
					<button
						type="button"
						class="h-10 rounded-xl border text-sm font-semibold transition-colors
							{status === s ? `${STATUS_STYLE[s].pill} border-current` : 'border-border text-muted hover:bg-surface-2'}"
						aria-pressed={status === s}
						onclick={() => (status = s)}
					>
						{t(`status.${s}` as MessageKey)}
					</button>
				{/each}
			</div>
			<p class="text-xs text-muted mt-1.5">{t(`status.${status}Hint` as MessageKey)}</p>
		</fieldset>

		{#if !edit}
			<div class="rounded-2xl bg-surface-2 p-3.5 space-y-3">
				<Switch bind:checked={repeat} label={t('item.repeat')} hint={t('item.repeatHint')} />
				{#if repeat}
					<Switch bind:checked={varies} label={t('regular.varies')} hint={t('regular.variesHint')} />
				{/if}
			</div>
		{:else}
			{#if regular}
				<button type="button" class="w-full flex items-center gap-2 text-sm text-primary font-medium" onclick={openRegular}>
					<Repeat size={16} />{t('item.fromRegular')}
				</button>
			{/if}
			{#if edit.status === 'not_paid'}
				<button type="button" class="btn-outline w-full" onclick={carry}><ArrowRightFromLine size={17} />{t('item.carry')}</button>
			{/if}
		{/if}
	</form>

	{#snippet footer()}
		{#if edit}
			<button class="btn-ghost text-danger mr-auto" onclick={remove}><Trash2 size={17} />{t('item.remove')}</button>
		{/if}
		<button class="btn-primary" form="item-form" disabled={busy}>{edit ? t('common.save') : t('item.addButton')}</button>
	{/snippet}
</Modal>
