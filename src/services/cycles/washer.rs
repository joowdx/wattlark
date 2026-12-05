//! The washer grammar.

use super::{OpenCycle, Output, Tick};
use crate::models::WasherParams;

#[derive(Clone, Debug)]
pub(crate) struct Washer {
    p: WasherParams,
}

impl Washer {
    pub fn new(p: WasherParams) -> Self {
        Self { p }
    }

    pub fn feed(&mut self, _t: Tick, _out: &mut Vec<Output>) {
        let _ = &self.p;
    }

    pub fn plug_changed(&mut self, _out: &mut Vec<Output>) {}

    pub fn open_cycle(&self) -> Option<i64> {
        None
    }

    pub fn idle(&self) -> bool {
        true
    }

    pub fn restore(&mut self, _open: &OpenCycle) {}
}
