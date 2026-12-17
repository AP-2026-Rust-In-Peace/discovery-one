use std::collections::BTreeSet;

use geometry::{Cell, Direction, Map, Terrain, visible};
use messages::harness_prelude::Action;
use shared::{IslandId, ShipId};
use views::{ShipStatus, ShipView};
use wind::wind_at;

use crate::agent::agent::ShipState;

const DIRECTIONS: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum ShipAction {
    Move(Direction),
    Moor(IslandId),
    AskClue,
    Bombard(ShipId),
    ProposeAlliance(ShipId),
    AcceptAlliance(ShipId),
    BreakAlliance,
    Declare,
    Hold,
}

impl ShipAction {
    #[must_use]
    pub fn into_protocol(self, current_pos: Cell) -> Action {
        match self {
            Self::Move(dir) => Action::Move {
                to: current_pos.neighbour(dir),
            },
            Self::Moor(island) => Action::Moor { island },
            Self::AskClue => Action::AskClue,
            Self::Bombard(target) => Action::Bombard { target },
            Self::ProposeAlliance(to) => Action::ProposeAlliance { to },
            Self::AcceptAlliance(proposer) => Action::AcceptAlliance { proposer },
            Self::BreakAlliance => Action::BreakAlliance,
            Self::Declare => Action::Declare,
            Self::Hold => Action::Hold,
        }
    }
}

#[must_use]
pub fn legal_actions<T: Map>(state: &ShipState<'_, T>, view: &ShipView) -> Vec<ShipAction> {
    let ShipStatus::Afloat {
        position,
        hull,
        moored,
        ally,
        ..
    } = view.ship_status
    else {
        return Vec::new();
    };

    let mut actions = Vec::new();

    if state.can_declare_here {
        actions.push(ShipAction::Declare);
    }

    if moored {
        actions.push(ShipAction::AskClue);
    }

    let wind = wind_at(state.weather_seed, state.round);
    let rock_damage = state.params.rock_damage();

    for dir in DIRECTIONS {
        // against the wind
        if dir.relative_angle(wind) == 3 {
            continue;
        }

        // outside archipelago
        let to = position.neighbour(dir);
        let Some(terrain) = state.map.terrain(to) else {
            continue;
        };

        match terrain {
            Terrain::Clear => {}
            Terrain::Rock => {
                if hull <= rock_damage {
                    continue;
                }
            }
            Terrain::Island(_) | Terrain::Cliff => continue,
        }

        let occupied = view
            .ship_position
            .iter()
            .any(|(id, pos)| id != state.my_id && *pos == Some(to));
        if occupied {
            continue;
        }

        actions.push(ShipAction::Move(dir));
    }

    // can moor if there is an island
    if !moored {
        let mut adjacent_islands = BTreeSet::<IslandId>::new();
        for neighbour in position.neighbours() {
            if let Some(Terrain::Island(island_id)) = state.map.terrain(neighbour) {
                adjacent_islands.insert(island_id);
            }
        }
        for island in adjacent_islands {
            actions.push(ShipAction::Moor(island));
        }
    }

    // can bombard a visible ship if it's not sunk
    for (target, maybe_pos) in view.ship_position.iter() {
        if target == state.my_id || state.known_sunk.contains(&target) {
            continue;
        }
        let Some(target_pos) = *maybe_pos else {
            continue;
        };
        if position.distance(target_pos) <= state.params.bombard_range
            && visible(state.map, position, target_pos, state.params.vision_range)
        {
            actions.push(ShipAction::Bombard(target));
        }
    }

    // can break an alliance if allied with other ship
    if ally.is_some() {
        actions.push(ShipAction::BreakAlliance);
    }

    actions.push(ShipAction::Hold);
    actions
}
