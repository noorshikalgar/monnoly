// Global UI state: the mobile menu, the sheets for a row and a regular, and
// promise-based confirm/prompt dialogs.

import type { Item, Regular } from './types';

export const ui = $state<{
	sidebarOpen: boolean;
	/** The add / edit row sheet: `null` when closed. */
	item: { month: string; edit?: Item } | null;
	/** The add / edit regular sheet. */
	regular: { edit?: Regular; preset?: Partial<Regular> } | null;
	/** The welcome tour, opened again from Settings. */
	tour: boolean;
}>({
	sidebarOpen: false,
	item: null,
	regular: null,
	tour: false
});

// ---- confirm / prompt ----------------------------------------------------

export interface DialogRequest {
	kind: 'confirm' | 'prompt';
	title: string;
	message?: string;
	label?: string;
	value?: string;
	confirmLabel: string;
	danger?: boolean;
	inputType?: string;
	allowEmpty?: boolean;
	resolve: (value: string | boolean | null) => void;
}

export const dialog = $state<{ current: DialogRequest | null }>({ current: null });

export function confirmDialog(opts: { title: string; message?: string; confirmLabel: string; danger?: boolean }): Promise<boolean> {
	return new Promise((resolve) => {
		dialog.current = { kind: 'confirm', ...opts, resolve: (v) => resolve(v === true) };
	});
}

export function promptDialog(opts: {
	title: string;
	label?: string;
	value?: string;
	confirmLabel: string;
	inputType?: string;
	allowEmpty?: boolean;
}): Promise<string | null> {
	return new Promise((resolve) => {
		dialog.current = { kind: 'prompt', ...opts, resolve: (v) => resolve(typeof v === 'string' ? v : null) };
	});
}
