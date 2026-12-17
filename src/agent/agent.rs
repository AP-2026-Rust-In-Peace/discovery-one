use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};

use clues::Clue;
use geometry::{Cell, Map};
use rurel::mdp::{Agent, State};
use shared::{IslandId, Params, Round, Seed, ShipId};
use wind::wind_at;

use crate::agent::legal::ShipAction;

pub struct ShipState<'a, T: Map> {
    pub my_id: ShipId,
    pub my_position: Cell,
    pub current_hull: u32,
    pub round: Round,
    pub map: &'a T,
    pub params: &'a Params,
    pub weather_seed: Seed,
    pub can_declare_here: bool,
    pub known_sunk: &'a BTreeSet<ShipId>,
    pub seen_islands: BTreeSet<IslandId>,
    pub clues: BTreeSet<Clue>,
    pub action: ShipAction,
    pub moored_at: Option<IslandId>,
}

impl<T: Map> Clone for ShipState<'_, T> {
    fn clone(&self) -> Self {
        Self {
            my_id: self.my_id,
            my_position: self.my_position,
            current_hull: self.current_hull,
            round: self.round,
            map: self.map,
            params: self.params,
            weather_seed: self.weather_seed,
            can_declare_here: self.can_declare_here,
            known_sunk: self.known_sunk,
            seen_islands: self.seen_islands.clone(),
            clues: self.clues.clone(),
            action: self.action,
            moored_at: None,
        }
    }
}

impl<T: Map> PartialEq for ShipState<'_, T> {
    fn eq(&self, other: &Self) -> bool {
        wind_at(self.weather_seed, self.round) == wind_at(other.weather_seed, other.round)
            && self.current_hull == other.current_hull
            && self.can_declare_here == other.can_declare_here
            && self.known_sunk == other.known_sunk
            && self.seen_islands.len() == other.seen_islands.len()
            && self.clues.len() == other.clues.len()
            && self.action == other.action
    }
}

impl<T: Map> Eq for ShipState<'_, T> {}

impl<T: Map> Hash for ShipState<'_, T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        wind_at(self.weather_seed, self.round).hash(state);
        self.current_hull.hash(state);
        self.can_declare_here.hash(state);
        self.known_sunk.hash(state);
        self.seen_islands.len().hash(state);
        self.clues.len().hash(state);
        self.action.hash(state);
    }
}

impl<T: Map> State for ShipState<'_, T> {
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

pub(crate) struct ShipAgent<'a, T: Map> {
    state: ShipState<'a, T>,
}

impl<'a, T: Map> Agent<ShipState<'a, T>> for ShipAgent<'a, T> {
    fn current_state(&self) -> &ShipState<'a, T> {
        &self.state
    }

    fn take_action(&mut self, _action: &ShipAction) {
        todo!()
    }
}
