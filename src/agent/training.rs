use core::marker::PhantomData;

use crate::agent::ShipAgent;
use crate::phase::Training;

impl ShipAgent<Training> {
    pub fn new() -> Self {
        Self {
            _marker: PhantomData,
        }
    }

    pub fn train_step(&mut self) {
        // training-specific behavior
    }
}
