use core::marker::PhantomData;

use crate::phase::AgentPhase;

pub mod agent;
pub mod legal;
pub mod reward;
pub mod trained;
pub mod training;

pub struct ShipAgent<A: AgentPhase> {
    pub(crate) _marker: PhantomData<A>,
}
