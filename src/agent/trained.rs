use core::marker::PhantomData;

use crate::agent::ShipAgent;
use crate::agent::agent::ShipAgent as Agent;
use crate::phase::Trained;

impl ShipAgent<Trained> {
    pub fn new() -> Self {
        Self {
            _marker: PhantomData,
        }
    }

    pub fn act_step(&mut self) {
        // training-specific behavior
    }
}
