mod agent;
mod phase;

use core::marker::PhantomData;

use geometry::Map;
use messages::harness_prelude::ShipChannelManager;
use shiptrait::ship_trait::ShipTrait;

use crate::agent::ShipAgent;
use crate::phase::{Trained, Training};

pub type TrainedShip<T> = Ship<T, Trained>;
pub type TrainingShip<T> = Ship<T, Training>;

pub struct Ship<T: Map + Clone + PartialEq + Send, A: crate::phase::AgentPhase> {
    channel: ShipChannelManager<T>,
    _marker: PhantomData<A>,
}

impl<T: Map + Clone + PartialEq + Send> ShipTrait<T> for Ship<T, Training> {
    fn new(channel: ShipChannelManager<T>) -> Self {
        Self {
            channel,
            _marker: PhantomData,
        }
    }

    fn run(&mut self) {
        let mut agent = ShipAgent::<Training>::new();
        agent.train_step();
    }
}

impl<T: Map + Clone + PartialEq + Send> ShipTrait<T> for Ship<T, Trained> {
    fn new(channel: ShipChannelManager<T>) -> Self {
        Self {
            channel,
            _marker: PhantomData,
        }
    }

    fn run(&mut self) {
        let mut agent = ShipAgent::<Trained>::new();
        agent.act_step();
    }
}
