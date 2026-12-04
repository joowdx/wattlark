mod bench_compare;
mod import;
mod parity;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(_schedule: &mut Schedule) {}
