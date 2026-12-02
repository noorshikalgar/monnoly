export type Locale = 'en' | 'hi' | 'mr';
export type ThemeChoice = 'system' | 'light' | 'dark' | 'saffron';

export interface Me {
	id: string;
	username: string;
	display_name: string;
	locale: Locale;
	theme: ThemeChoice;
	currency: string;
	/** The welcome tour has been seen or skipped. */
	tour_seen: boolean;
}

/** Money is always whole paise (100 = ₹1). */
export type Paise = number;

/**
 * Where a row stands this month.
 * - todo: not done yet (the default for every new row)
 * - paid: the money went out
 * - adjusted: skipped on purpose this month (usually savings); not counted
 * - not_paid: missed, still owed, still counted
 */
export type Status = 'todo' | 'paid' | 'adjusted' | 'not_paid';
export const STATUSES: Status[] = ['todo', 'paid', 'adjusted', 'not_paid'];

export type Verdict = 'bearable' | 'tight' | 'not_bearable';

export interface Group {
	id: string;
	name: string;
	/** A key of the icon set in lib/icons.ts. */
	icon: string;
	color: string;
	position: number;
}

export interface Regular {
	id: string;
	group_id: string;
	name: string;
	note: string | null;
	amount: Paise;
	/** The amount changes every time (electricity, card bills). */
	varies: boolean;
	due_day: number;
	every_months: number;
	start_month: string;
	end_month: string | null;
}

export type RegularInput = Omit<Regular, 'id' | 'end_month' | 'start_month'> & {
	start_month?: string | null;
	end_month?: string | null;
};

export interface Item {
	id: string;
	month: string;
	group_id: string;
	regular_id: string | null;
	name: string;
	note: string | null;
	amount: Paise;
	due_day: number;
	status: Status;
	/** The amount is a guess (copied from an earlier month). */
	estimated: boolean;
	/** Moved here from this month because it was not paid. */
	carried_from: string | null;
	every_months: number;
	varies: boolean;
}

export interface MonthView {
	month: string;
	today: string;
	income: Paise;
	/** Set for this month only (otherwise the usual income). */
	income_own: boolean;
	cushion_pct: number;
	items: Item[];
}

export interface MonthTotals {
	month: string;
	income: Paise;
	out: Paise;
	paid: Paise;
	left: Paise;
	verdict: Verdict;
	estimated: number;
}

export interface Settings {
	income: Paise;
	cushion_pct: number;
}

export interface BackupFile {
	name: string;
	size: number;
	created_at: string;
}

export interface BackupInfo {
	every_hours: number;
	keep: number;
	items: BackupFile[];
}
