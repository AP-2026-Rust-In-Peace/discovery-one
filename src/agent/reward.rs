use geometry::Map;
use shared::ShipId;

use crate::agent::agent::ShipState;
use messages::harness_prelude::Action;

#[must_use]
#[allow(clippy::cast_precision_loss, clippy::match_same_arms)]
pub fn compute_reward<T: Map>(ctx: &ShipState<T>) -> f64 {
    const LOW_REWARD: f64 = 0f64;
    const MEDIUM_REWARD: f64 = 0f64;
    const HIGH_REWARD: f64 = 0f64;

    let mut reward = 0f64;
    match ctx.action.into_protocol(ctx.my_position) {
        Action::Move { to } => {
            if let Some(terrain) = ctx.map.terrain(to)
                && terrain == geometry::Terrain::Rock
            {
                if ctx.current_hull <= 2 {
                    reward -= HIGH_REWARD;
                } else {
                    reward -= MEDIUM_REWARD;
                }
            }
        }
        //TODO: check if we have the full clue of that island
        Action::Moor { island } => {
            if ctx.seen_islands.contains(&island) {
                reward -= HIGH_REWARD; //TODO: should check if the island has repair service.
            } else {
                reward += MEDIUM_REWARD;
            }
        }
        Action::AskClue => {
            //TODO: incentivise more if less clues have been collected.
        }
        Action::Bombard { target: _ } => {
            /*if self.supposed_hp(target) <= SHIP_DAMAGE {
                reward += HIGH_REWARD
            }*/
        }
        Action::ProposeAlliance { to: _ } | Action::AcceptAlliance { proposer: _ } => {
            reward += LOW_REWARD
                * ((ShipId::ALL.len() - ctx.known_sunk.len() * 2) as f64
                    / (ShipId::ALL.len() / 2) as f64);
        }
        Action::BreakAlliance => {
            reward += LOW_REWARD
                * -((ShipId::ALL.len() - ctx.known_sunk.len() * 2) as f64
                    / (ShipId::ALL.len() / 2) as f64);
        }
        Action::Declare => {
            let mut all_holds = true;
            ctx.clues.iter().for_each(|clue| {
                if !clue.holds(ctx.my_position) {
                    all_holds = false;
                }
            });

            if all_holds {
                //TODO: reward more for less cells to choose from
            } else {
                reward -= HIGH_REWARD;
            }
        }
        Action::Hold => {
            if ctx.moored_at.is_none() {
                reward -= HIGH_REWARD
            } else {
                //TODO: check if you have full clue
            }
        }
        _ => unreachable!(),
    }
    reward
}
