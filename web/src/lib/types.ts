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
	/** Other income that comes this month, on top of `income`. */
	extra_income: Income[];
	/** Day-to-day spending this month. */
	spent: Paise;
}

/** Other money coming in: rent received, freelance, interest, a bonus. */
export interface Income {
	id: string;
	name: string;
	note: string | null;
	amount: Paise;
	/** 0 = once, in start_month; else every 1, 2, 3, 6 or 12 months. */
	every_months: number;
	start_month: string;
	end_month: string | null;
}

export type IncomeInput = Omit<Income, 'id'>;

/** A category for day-to-day spending. */
export interface SpendCategory {
	id: string;
	name: string;
	icon: string;
	color: string;
	position: number;
	/** Hidden from the quick-add list, kept for history. */
	hidden: boolean;
}

export interface Spend {
	id: string;
	/** YYYY-MM-DD */
	date: string;
	category_id: string;
	amount: Paise;
	note: string | null;
}

export type SpendInput = Omit<Spend, 'id'>;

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

// ---- Overview (looking back) ---------------------------------------------

export type MonthKind = 'past' | 'current' | 'ahead';

export interface MonthStat {
	month: string;
	kind: MonthKind;
	/** The month has rows; without them all amounts are 0 and mean "not tracked". */
	has_data: boolean;
	income: Paise;
	/** Paid + to pay + not paid (adjusted rows are not counted). */
	out: Paise;
	paid: Paise;
	adjusted: Paise;
	not_paid: Paise;
	by_group: Record<string, Paise>;
	verdict: Verdict | null;
}

export interface RowStat {
	name: string;
	group_id: string;
	total: Paise;
	prev_total: Paise;
	months: number;
	adjusted_count: number;
	adjusted_total: Paise;
	not_paid_count: number;
}

export interface YearStat {
	year: number;
	months: number;
	income: Paise;
	out: Paise;
	paid: Paise;
	adjusted: Paise;
	not_paid: Paise;
	by_group: Record<string, Paise>;
}

export interface Reflection {
	went_well: string | null;
	surprised: string | null;
	next_time: string | null;
	updated_at?: number | null;
}

export interface Overview {
	year: number;
	today: string;
	cushion_pct: number;
	upto: number;
	first_month: string | null;
	months: MonthStat[];
	prev_months: MonthStat[];
	rows: RowStat[];
	years: YearStat[];
	reflection: Reflection;
	prev_reflection: Reflection;
}
