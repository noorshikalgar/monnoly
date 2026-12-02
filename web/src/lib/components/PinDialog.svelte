<script lang="ts">
	// Asks for the privacy PIN before amounts are shown again.
	import { LockKeyhole } from '@lucide/svelte';
	import { api, ApiError } from '$lib/api';
	import { t } from '$lib/i18n/index.svelte';
	import { privacy, reveal } from '$lib/privacy.svelte';
	import Modal from './Modal.svelte';

	let pin = $state('');
	let error = $state('');
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await api.unlock(pin);
			reveal();
		} catch (err) {
			pin = '';
			error = err instanceof ApiError && err.status === 429 ? t('privacy.tooMany') : t('privacy.wrong');
		} finally {
			busy = false;
		}
	}
</script>

<Modal title={t('privacy.unlockTitle')} size="sm" onclose={() => (privacy.asking = false)}>
	<form id="pin-form" class="space-y-3 text-center" onsubmit={submit}>
		<span class="mx-auto size-14 rounded-2xl bg-primary-soft text-primary grid place-items-center"><LockKeyhole size={28} /></span>
		<p class="text-sm text-muted">{t('privacy.unlockHint')}</p>
		<!-- svelte-ignore a11y_autofocus -->
		<input
			class="input h-14 text-center text-2xl tracking-[0.5em] font-semibold"
			type="password"
			inputmode="numeric"
			autocomplete="off"
			maxlength="6"
			pattern="[0-9]*"
			aria-label={t('privacy.pin')}
			bind:value={pin}
			autofocus
			required
		/>
		{#if error}<p class="text-sm text-danger" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button class="btn-primary" form="pin-form" disabled={busy || pin.length < 4}>{t('privacy.show')}</button>
	{/snippet}
</Modal>
