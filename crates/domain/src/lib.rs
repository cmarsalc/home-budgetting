//! The pure domain model of the budgeting application.
//!
//! This crate has no I/O and no async code: money, transactions, the category
//! tree and the classification state live here.

#![forbid(unsafe_code)]

pub mod category;
pub mod money;

pub use money::Money;
