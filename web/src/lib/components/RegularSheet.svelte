<script lang="ts">
	// Adds or changes a regular: a payment that comes back every month,
	// quarter or year. Months from now on follow the change; months already
	// dealt with (paid, adjusted, changed by hand) keep what they have.
	import { Trash2 } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { changed, data, reloadRegulars } from '$lib/data.svelte';
	import { amountInputValue, parseAmount, thisMonth } from '$lib/format';
	import { privacy } from '$lib/privacy.svelte';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Regular } from '$lib/types';
	import { confirmDialog, ui } from '$lib/ui.svelte';
	import GroupIcon from './GroupIcon.svelte';
	import Modal from './Modal.svelte';
	import MonthField from './MonthField.svelte';
	import Switch from './Switch.svelte';

	let { edit, preset }: { edit?: Regular; preset?: Partial<Regular> } = $props();
	// The form starts from the regular (or the suggestion) as the sheet opened.
	const from: Partial<Regular> = untrack(() => edit ?? preset ?? {});

	let amount = $state(from.amount !== undefined ? amountInputValue(from.amount) : '');
	let name = $state(from.name ?? '');
	let groupId = $state(from.group_id ?? data.groups[0]?.id ?? '');
	let dueDay = $state(from.due_day ?? 5);
	let note = $state(from.note ?? '');
	let varies = $state(from.varies ?? false);
	let every = $state(from.every_months ?? 1);
	let start = $state<string | null>(from.start_month ?? thisMonth());
	let end = $state<string | null>(from.end_month ?? null);
	let busy = $state(false);

	const EVERY: { n: number; key: MessageKey }[] = [
		{ n: 1, key: 'every.monthly' },
		{ n: 2, key: 'every.two' },
		{ n: 3, key: 'every.quarterly' },
		{ n: 6, key: 'every.six' },
		{ n: 12, key: 'every.yearly' }
	];

	const close = () => (ui.regular = null);

	async function save(e: SubmitEvent) {
		e.preventDefault();
		const paise = parseAmount(amount, true);
		if (paise === null) return toast(t('item.badAmount'), 'error');
		busy = true;
		const body = { group_id: groupId, name, note: note || null, amount: paise, varies, due_day: dueDay, every_months: every, start_month: start, end_month: end };
		try {
			if (edit) await api.updateRegular(edit.id, body);
			else await api.createRegular(body);
			await reloadRegulars();
			changed();
			toast(t(edit ? 'regular.saved' : 'regular.added'), 'success');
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
			title: t('regular.stopTitle'),
			message: t('regular.stopConfirm', { name: edit.name }),
			confirmLabel: t('regular.stop'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deleteRegular(edit.id);
			await reloadRegulars();
			changed();
			close();
		} catch (e) {
			reportError(e);
		}
	}
</script>

<Modal title={edit ? edit.name : t('regular.addTitle')} onclose={close}>
	<form id="regular-form" class="space-y-4" onsubmit={save}>
		<div>
			<label class="label" for="r-name">{t('item.name')}</label>
			<!-- svelte-ignore a11y_autofocus -->
			<input id="r-name" class="input" bind:value={name} maxlength="60" required placeholder={t('regular.namePlaceholder')} autofocus={!name} />
		</div>

		<div>
			<label class="label" for="r-amt">{varies ? t('regular.amountUsual') : t('item.amount')}</label>
			<div class="relative">
				<span class="absolute left-4 top-1/2 -translate-y-1/2 text-xl font-semibold text-muted">₹</span>
				<input id="r-amt" class="input h-12 pl-9 text-xl font-semibold tabular-nums" inputmode="decimal" type={privacy.hidden ? 'password' : 'text'} autocomplete="off" bind:value={amount} placeholder="0" required />
			</div>
		</div>

		<div class="rounded-2xl bg-surface-2 p-3.5">
			<Switch bind:checked={varies} label={t('regular.varies')} hint={t('regular.variesHint')} />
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
				<label class="label" for="r-due">{t('item.dueDay')}</label>
				<input id="r-due" class="input tabular-nums" type="number" min="1" max="31" bind:value={dueDay} required />
			</div>
			<div>
				<label class="label" for="r-every">{t('regular.every')}</label>
				<select id="r-every" class="input" bind:value={every}>
					{#each EVERY as e (e.n)}<option value={e.n}>{t(e.key)}</option>{/each}
				</select>
			</div>
		</div>

		<div class="grid sm:grid-cols-2 gap-3">
			<MonthField id="r-start" label={t('regular.start')} bind:value={start} />
			<MonthField id="r-end" label={t('regular.end')} bind:value={end} allowEmpty emptyLabel={t('regular.noEnd')} />
		</div>

		<div>
			<label class="label" for="r-note">{t('item.note')}</label>
			<input id="r-note" class="input" bind:value={note} maxlength="200" placeholder={t('regular.notePlaceholder')} />
		</div>

		{#if edit}<p class="text-xs text-muted">{t('regular.editHint')}</p>{/if}
	</form>

	{#snippet footer()}
		{#if edit}
			<button class="btn-ghost text-danger mr-auto" onclick={remove}><Trash2 size={17} />{t('regular.stop')}</button>
		{/if}
		<button class="btn-primary" form="regular-form" disabled={busy}>{edit ? t('common.save') : t('regular.addButton')}</button>
	{/snippet}
</Modal>
