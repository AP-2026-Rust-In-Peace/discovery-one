use core::marker::PhantomData;
use geometry::Map;
use messages::harness_prelude::ShipChannelManager;
use shiptrait::ship_trait::ShipTrait;

pub struct Trained;
pub(crate) struct Training;

pub trait AgentPhase {}
impl AgentPhase for Training {}
impl AgentPhase for Trained {}

pub type TrainedShip<T> = Ship<T, Trained>;
pub(crate) type TrainingShip<T> = Ship<T, Training>;

pub struct Ship<T: Map + Clone + PartialEq + Send, A: AgentPhase> {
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
        let _agent = ShipAgent::<Training>::new();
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
        let _agent = ShipAgent::<Trained>::new();
    }
}

struct ShipAgent<A: AgentPhase> {
    _marker: PhantomData<A>,
}

impl ShipAgent<Training> {
    fn new() -> Self {
        Self {
            _marker: PhantomData,
        }
    }
}

impl ShipAgent<Trained> {
    fn new() -> Self {
        Self {
            _marker: PhantomData,
        }
    }
}
