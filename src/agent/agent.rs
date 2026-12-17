use std::collections::BTreeSet;

use geometry::Map;
use rurel::mdp::Agent;
use rurel::mdp::State;
use shared::Round;
use shared::ShipId;

use crate::agent::legal::ShipAction;

#[derive(PartialEq, Eq, Hash, Clone)]
pub struct ShipState<'a, T: Map> {
    my_id: ShipId,
    round: Round,
    map: &'a T,
    //params: &'a Params,
    known_sunk: &'a BTreeSet<ShipId>,
    action: ShipAction,
}

impl State for ShipState {
    type A = ShipAction;
    fn reward(&self) -> f64 {
        //compute_reward(self, view)
        todo!()
    }

    fn actions(&self) -> Vec<Self::A> {
        //legal_actions(self, view)
        todo!()
    }
}

pub(crate) struct ShipAgent {
    state: ShipState,
}

impl Agent<ShipState> for ShipAgent {
    fn current_state(&self) -> &ShipState {
        &self.state
    }

    fn take_action(&mut self, action: &ShipAction) -> () {
        todo!()
    }
}
