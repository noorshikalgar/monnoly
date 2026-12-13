# Working notes

Short notes for whoever works on Monnoly next. Newest first.

## 0.2: other income, daily spending (2026-12-13)

- `incomes`: other money coming in. `every_months` 0 = once (in `start_month`),
  else 1/2/3/6/12 like regulars (`Every::falls_in`). Added on top of the main
  income (settings.income / month_income / income_history) in month, outlook
  and overview: `months::income_total`.
- `spend_categories` (editable, hideable, starter set in migration 0004) and
  `spends` (date, category, amount, note). Spending counts as going out and
  as paid. Overview puts it in `by_group["spending"]`.
- Month view adds `extra_income`, `spent`. Web works out "safe per day" =
  (income + extra − rows that count − spent) ÷ days left, this month only.
- Routes: /incomes, /spend-categories, /spends?month=, /export/spends.csv.
- Icons: groups and categories share `groups::ICONS` and web `lib/icons.ts`.
