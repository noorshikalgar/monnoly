// The privacy lock: amounts can be hidden (shown as ₹ •••••) for looking at
// Monnoly in public. Hiding is one tap; showing them again asks for the PIN
// when one is set. Hidden or not is remembered on this device only, so the
// phone can open hidden while the laptop at home does not.

const HIDDEN = 'monnoly-hidden';
const ON_OPEN = 'monnoly-hide-on-open';

function read(key: string): boolean {
	try {
		return localStorage.getItem(key) === '1';
	} catch {
		return false;
	}
}

function write(key: string, on: boolean) {
	try {
		localStorage.setItem(key, on ? '1' : '0');
	} catch {
		/* ignore */
	}
}

export const privacy = $state({
	/** Amounts are hidden right now. */
	hidden: typeof window !== 'undefined' && (read(ON_OPEN) || read(HIDDEN)),
	/** A PIN is set (from the server). */
	hasPin: false,
	/** Start hidden every time Monnoly opens on this device. */
	hideOnOpen: typeof window !== 'undefined' && read(ON_OPEN),
	/** The PIN dialog is open. */
	asking: false
});

export const MASK = '•••••';

export function hide() {
	privacy.hidden = true;
	write(HIDDEN, true);
}

/** Shows amounts again: straight away without a PIN, otherwise after it. */
export function askToShow() {
	if (privacy.hasPin) privacy.asking = true;
	else reveal();
}

export function reveal() {
	privacy.hidden = false;
	privacy.asking = false;
	write(HIDDEN, false);
}

export function setHideOnOpen(on: boolean) {
	privacy.hideOnOpen = on;
	write(ON_OPEN, on);
}
