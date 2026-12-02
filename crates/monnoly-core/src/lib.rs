//! Monnoly domain logic that does not need a database: money amounts,
//! calendar months, when a regular payment falls due, and safe labels.

pub mod money;
pub mod month;
pub mod regular;
pub mod text;

pub use money::{Paise, check_amount, check_amount_or_zero};
pub use month::Month;
pub use regular::{Every, Status, Verdict, verdict};
pub use text::{TextError, clean_label, clean_note};
