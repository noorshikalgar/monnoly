<script lang="ts">
	import { ArrowDown, ArrowUp, Check, Download, LockKeyhole, Monitor, Moon, Plus, Smartphone, Sparkles, Sun, Sunrise, Trash2, Wallet } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import BackupsCard from '$lib/components/BackupsCard.svelte';
	import GroupIcon from '$lib/components/GroupIcon.svelte';
	import InstallHelp from '$lib/components/InstallHelp.svelte';
	import Modal from '$lib/components/Modal.svelte';
	import MonthField from '$lib/components/MonthField.svelte';
	import { changed, data, reloadGroups } from '$lib/data.svelte';
	import { amountInputValue, parseAmount, shiftMonth, thisMonth } from '$lib/format';
	import { COLORS, ICONS } from '$lib/icons';
	import { LANGUAGES, setLocale, t } from '$lib/i18n/index.svelte';
	import { install } from '$lib/install.svelte';
	import { hide, privacy, setHideOnOpen } from '$lib/privacy.svelte';
	import Switch from '$lib/components/Switch.svelte';
	import { applyTheme, currentMe, session, theme, toast } from '$lib/stores.svelte';
	import type { Group, Locale, ThemeChoice } from '$lib/types';
	import { confirmDialog, ui } from '$lib/ui.svelte';

	const me = $derived(currentMe());
	let name = $state(session.me?.display_name ?? '');
	let current = $state('');
	let next = $state('');
	let version = $state('');
	let income = $state('');
	let cushion = $state(10);
	let from = $state<string | null>(shiftMonth(thisMonth(), -11));
	let to = $state<string | null>(thisMonth());
	let editing = $state<{ group?: Group; name: string; icon: string; color: string } | null>(null);

	$effect(() => {
		api.setupStatus().then((s) => (version = s.version)).catch(() => {});
		api.settings()
			.then((s) => {
				income = s.income ? amountInputValue(s.income) : '';
				cushion = s.cushion_pct;
			})
			.catch(reportError);
	});

	const themes: { id: ThemeChoice; label: () => string; icon: typeof Sun; swatch: string }[] = [
		{ id: 'system', label: () => t('settings.themeSystem'), icon: Monitor, swatch: 'linear-gradient(135deg,#f6f6fa 50%,#16161d 50%)' },
		{ id: 'light', label: () => t('settings.themeLight'), icon: Sun, swatch: '#f6f6fa' },
		{ id: 'dark', label: () => t('settings.themeDark'), icon: Moon, swatch: '#16161d' },
		{ id: 'saffron', label: () => t('settings.themeSaffron'), icon: Sunrise, swatch: '#fdebd6' }
	];

	async function save(patch: Parameters<typeof api.updateMe>[0]) {
		try {
			session.me = await api.updateMe(patch);
			toast(t('settings.saved'), 'success');
		} catch (e) {
			reportError(e);
		}
	}

	async function saveMoney(e: SubmitEvent) {
		e.preventDefault();
		const paise = income.trim() ? parseAmount(income, true) : 0;
		if (paise === null) return toast(t('item.badAmount'), 'error');
		try {
			await api.updateSettings({ income: paise, cushion_pct: Number(cushion) });
			changed();
			toast(t('settings.saved'), 'success');
		} catch (err) {
			reportError(err);
		}
	}

	let newPin = $state('');
	let pinPassword = $state('');

	async function savePin(e: SubmitEvent) {
		e.preventDefault();
		try {
			await api.setPin(newPin, pinPassword);
			privacy.hasPin = true;
			newPin = pinPassword = '';
			toast(t('privacy.pinSaved'), 'success');
		} catch (err) {
			reportError(err);
		}
	}

	async function removePin() {
		if (!pinPassword) return toast(t('privacy.needPassword'), 'error');
		try {
			await api.removePin(pinPassword);
			privacy.hasPin = false;
			pinPassword = '';
			toast(t('privacy.pinRemoved'), 'success');
		} catch (err) {
			reportError(err);
		}
	}

	async function changePassword(e: SubmitEvent) {
		e.preventDefault();
		try {
			await api.changePassword(current, next);
			current = next = '';
			toast(t('settings.passwordChanged'), 'success');
		} catch (err) {
			reportError(err);
		}
	}

	async function move(i: number, by: number) {
		const ids = data.groups.map((g) => g.id);
		const j = i + by;
		if (j < 0 || j >= ids.length) return;
		[ids[i], ids[j]] = [ids[j], ids[i]];
		try {
			await api.reorderGroups(ids);
			await reloadGroups();
		} catch (e) {
			reportError(e);
		}
	}

	async function saveGroup(e: SubmitEvent) {
		e.preventDefault();
		if (!editing) return;
		const body = { name: editing.name, icon: editing.icon, color: editing.color };
		try {
			if (editing.group) await api.updateGroup(editing.group.id, body);
			else await api.createGroup(body);
			await reloadGroups();
			changed();
			editing = null;
		} catch (err) {
			reportError(err);
		}
	}

	async function deleteGroup() {
		const g = editing?.group;
		if (!g) return;
		const ok = await confirmDialog({ title: t('groups.deleteTitle'), message: t('groups.deleteConfirm', { name: g.name }), confirmLabel: t('common.delete'), danger: true });
		if (!ok) return;
		try {
			await api.deleteGroup(g.id);
			await reloadGroups();
			editing = null;
		} catch (err) {
			reportError(err);
		}
	}
</script>

<svelte:head><title>{t('settings.title')} · Monnoly</title></svelte:head>

<div class="max-w-2xl pt-4 lg:pt-6 space-y-5">
	<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('settings.title')}</h1>

	<section class="card p-5">
		<h2 class="font-semibold mb-1 flex items-center gap-2"><Wallet size={18} />{t('settings.money')}</h2>
		<p class="text-sm text-muted mb-4">{t('settings.moneyHint')}</p>
		<form class="grid sm:grid-cols-2 gap-3" onsubmit={saveMoney}>
			<div>
				<label class="label" for="income">{t('settings.income')}</label>
				<div class="relative">
					<span class="absolute left-3.5 top-1/2 -translate-y-1/2 font-semibold text-muted">₹</span>
					<input id="income" class="input pl-8 tabular-nums" type={privacy.hidden ? 'password' : 'text'} inputmode="decimal" bind:value={income} placeholder="0" />
				</div>
				<p class="text-xs text-muted mt-1">{t('settings.incomeFrom')}</p>
			</div>
			<div>
				<label class="label" for="cushion">{t('settings.cushion')}</label>
				<div class="relative">
					<input id="cushion" class="input pr-9 tabular-nums" type="number" min="0" max="90" bind:value={cushion} />
					<span class="absolute right-3.5 top-1/2 -translate-y-1/2 text-muted">%</span>
				</div>
			</div>
			<p class="sm:col-span-2 text-xs text-muted -mt-1">{t('settings.cushionHint', { n: cushion })}</p>
			<div class="sm:col-span-2"><button class="btn-primary">{t('common.save')}</button></div>
		</form>
	</section>

	<section class="card p-5">
		<h2 class="font-semibold mb-1 flex items-center gap-2"><LockKeyhole size={18} />{t('privacy.title')}</h2>
		<p class="text-sm text-muted mb-4">{t('privacy.hint')}</p>
		<div class="space-y-4">
			<Switch checked={privacy.hideOnOpen} label={t('privacy.onOpen')} hint={t('privacy.onOpenHint')} onchange={(on) => { setHideOnOpen(on); if (on) hide(); }} />
			<form class="grid sm:grid-cols-2 gap-3" onsubmit={savePin}>
				<div>
					<label class="label" for="pin">{privacy.hasPin ? t('privacy.newPin') : t('privacy.pin')}</label>
					<input id="pin" class="input tracking-widest" type="password" inputmode="numeric" pattern={'[0-9]{4,6}'} maxlength="6" autocomplete="off" bind:value={newPin} />
				</div>
				<div>
					<label class="label" for="pin-pw">{t('privacy.password')}</label>
					<input id="pin-pw" class="input" type="password" autocomplete="current-password" bind:value={pinPassword} />
				</div>
				<p class="sm:col-span-2 text-xs text-muted -mt-1">{privacy.hasPin ? t('privacy.hasPin') : t('privacy.noPin')}</p>
				<div class="sm:col-span-2 flex flex-wrap gap-2">
					<button class="btn-primary" disabled={newPin.length < 4 || !pinPassword}>{privacy.hasPin ? t('privacy.changePin') : t('privacy.setPin')}</button>
					{#if privacy.hasPin}<button type="button" class="btn-ghost text-danger" onclick={removePin}>{t('privacy.removePin')}</button>{/if}
				</div>
			</form>
		</div>
	</section>

	<section class="card overflow-hidden">
		<div class="flex items-center justify-between gap-3 px-5 pt-4 pb-3">
			<div>
				<h2 class="font-semibold">{t('groups.title')}</h2>
				<p class="text-sm text-muted">{t('groups.subtitle')}</p>
			</div>
			<button class="btn-outline h-9 px-3 shrink-0" onclick={() => (editing = { name: '', icon: 'wallet', color: COLORS[4] })}><Plus size={16} />{t('groups.add')}</button>
		</div>
		<ul class="divide-y divide-border border-t border-border">
			{#each data.groups as g, i (g.id)}
				<li class="flex items-center gap-2 pl-5 pr-2 py-1.5">
					<button class="flex-1 flex items-center gap-3 py-1.5 text-left min-w-0" onclick={() => (editing = { group: g, name: g.name, icon: g.icon, color: g.color })}>
						<GroupIcon icon={g.icon} color={g.color} size={30} /><span class="truncate font-medium">{g.name}</span>
					</button>
					<button class="icon-btn" disabled={i === 0} aria-label={t('groups.up', { name: g.name })} onclick={() => move(i, -1)}><ArrowUp size={17} /></button>
					<button class="icon-btn" disabled={i === data.groups.length - 1} aria-label={t('groups.down', { name: g.name })} onclick={() => move(i, 1)}><ArrowDown size={17} /></button>
				</li>
			{/each}
		</ul>
	</section>

	<section class="card p-5">
		<h2 class="font-semibold mb-4">{t('settings.language')}</h2>
		<div class="grid grid-cols-3 gap-2">
			{#each LANGUAGES as lang (lang.code)}
				<button
					class="h-14 rounded-2xl border text-[0.95rem] font-medium flex items-center justify-center gap-2 transition-colors
						{me.locale === lang.code ? 'border-primary bg-primary-soft text-primary' : 'border-border hover:bg-surface-2'}"
					aria-pressed={me.locale === lang.code}
					onclick={() => {
						setLocale(lang.code as Locale);
						save({ locale: lang.code });
					}}
				>
					{#if me.locale === lang.code}<Check size={17} />{/if}{lang.label}
				</button>
			{/each}
		</div>
	</section>

	<section class="card p-5">
		<h2 class="font-semibold mb-4">{t('settings.theme')}</h2>
		<div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
			{#each themes as th (th.id)}
				<button
					class="rounded-2xl border p-3 text-left transition-colors {theme.choice === th.id ? 'border-primary ring-2 ring-primary/25' : 'border-border hover:bg-surface-2'}"
					aria-pressed={theme.choice === th.id}
					onclick={() => {
						applyTheme(th.id);
						save({ theme: th.id });
					}}
				>
					<span class="block h-12 rounded-xl border border-border mb-2.5" style="background:{th.swatch}"></span>
					<span class="flex items-center gap-1.5 text-sm font-medium"><th.icon size={15} />{th.label()}</span>
				</button>
			{/each}
		</div>
	</section>

	<section class="card p-5">
		<h2 class="font-semibold mb-1 flex items-center gap-2"><Download size={18} />{t('export.title')}</h2>
		<p class="text-sm text-muted mb-4">{t('export.hint')}</p>
		<div class="grid sm:grid-cols-2 gap-3">
			<MonthField id="ex-from" label={t('export.from')} bind:value={from} />
			<MonthField id="ex-to" label={t('export.to')} bind:value={to} />
		</div>
		<div class="flex flex-wrap gap-2 mt-4">
			<a class="btn-outline" href={from && to ? api.exportUrl(from, to) : undefined} download><Download size={16} />{t('export.button')}</a>
			<a class="btn-outline" href={from && to ? api.exportSpendsUrl(from, to) : undefined} download><Download size={16} />{t('export.spendsButton')}</a>
		</div>
	</section>

	<BackupsCard />

	<section class="card p-5">
		<h2 class="font-semibold mb-4">{t('settings.profile')}</h2>
		<form
			class="flex gap-2 items-end"
			onsubmit={(e) => {
				e.preventDefault();
				save({ display_name: name });
			}}
		>
			<div class="flex-1">
				<label class="label" for="dn">{t('settings.displayName')}</label>
				<input id="dn" class="input" bind:value={name} maxlength="64" required />
			</div>
			<button class="btn-primary h-11" disabled={name.trim() === me.display_name}>{t('common.save')}</button>
		</form>
		<p class="text-xs text-muted mt-2">@{me.username}</p>
		<form class="grid sm:grid-cols-2 gap-3 mt-5" onsubmit={changePassword}>
			<div>
				<label class="label" for="cur">{t('settings.currentPassword')}</label>
				<input id="cur" class="input" type="password" bind:value={current} autocomplete="current-password" required />
			</div>
			<div>
				<label class="label" for="new">{t('settings.newPassword')}</label>
				<input id="new" class="input" type="password" bind:value={next} autocomplete="new-password" minlength="8" required />
			</div>
			<div class="sm:col-span-2"><button class="btn-outline">{t('settings.changePassword')}</button></div>
		</form>
	</section>

	<section class="card p-5">
		<h2 class="font-semibold mb-2 flex items-center gap-2"><Smartphone size={18} />{t('settings.install')}</h2>
		{#if !install.installed}<p class="text-sm text-muted mb-4">{t('settings.installHint')}</p>{/if}
		<InstallHelp />
	</section>

	<section class="card p-5">
		<h2 class="font-semibold mb-2 flex items-center gap-2"><Sparkles size={18} />{t('tour.again')}</h2>
		<p class="text-sm text-muted mb-4">{t('tour.againHint')}</p>
		<button class="btn-outline" onclick={() => (ui.tour = true)}>{t('tour.againButton')}</button>
	</section>

	<p class="text-center text-xs text-muted pb-6">{t('settings.version', { v: version })} · AGPL-3.0</p>
</div>

{#if editing}
	<Modal title={editing.group ? editing.group.name : t('groups.add')} onclose={() => (editing = null)}>
		<form id="group-form" class="space-y-4" onsubmit={saveGroup}>
			<div class="flex items-center gap-3">
				<GroupIcon icon={editing.icon} color={editing.color} size={44} />
				<div class="flex-1">
					<label class="label" for="g-name">{t('groups.name')}</label>
					<input id="g-name" class="input" bind:value={editing.name} maxlength="40" required />
				</div>
			</div>
			<fieldset>
				<legend class="label">{t('groups.icon')}</legend>
				<div class="grid grid-cols-6 sm:grid-cols-9 gap-2">
					{#each Object.entries(ICONS) as [key, Icon] (key)}
						<button
							type="button"
							class="h-10 rounded-xl border grid place-items-center {editing.icon === key ? 'border-primary bg-primary-soft text-primary' : 'border-border text-muted hover:bg-surface-2'}"
							aria-label={key}
							aria-pressed={editing.icon === key}
							onclick={() => (editing!.icon = key)}><Icon size={18} /></button
						>
					{/each}
				</div>
			</fieldset>
			<fieldset>
				<legend class="label">{t('groups.color')}</legend>
				<div class="flex flex-wrap gap-2">
					{#each COLORS as c (c)}
						<button
							type="button"
							class="size-9 rounded-full grid place-items-center text-white {editing.color === c ? 'ring-4 ring-offset-2 ring-offset-surface' : ''}"
							style="background:{c};--tw-ring-color:{c}55"
							aria-label={c}
							aria-pressed={editing.color === c}
							onclick={() => (editing!.color = c)}>{#if editing.color === c}<Check size={16} />{/if}</button
						>
					{/each}
				</div>
			</fieldset>
		</form>
		{#snippet footer()}
			{#if editing?.group}<button class="btn-ghost text-danger mr-auto" onclick={deleteGroup}><Trash2 size={17} />{t('common.delete')}</button>{/if}
			<button class="btn-primary" form="group-form">{t('common.save')}</button>
		{/snippet}
	</Modal>
{/if}
