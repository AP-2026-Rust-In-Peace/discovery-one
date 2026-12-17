use std::thread;

use admiralty::Admiralty;
use discovery_one::TrainingShip;
use geometry::DefaultMap;
use messages::api::generate_all_channel_managers;
use shared::{Params, TurnMode};
use shiptrait::ship_trait::ShipTrait;

fn start_game(params: Params) {
    let (admiralty_channel, ships_channels, _cartographer_channel) =
        generate_all_channel_managers::<DefaultMap>(10);

    for (_, ship_channel) in ships_channels {
        thread::spawn(|| TrainingShip::new(ship_channel).run());
    }

    thread::spawn(move || {
        Admiralty::new(admiralty_channel, params, TurnMode::Simultaneous).run();
    });
}

#[cfg(test)]
mod train {
    use shared::Params;

    use crate::start_game;

    #[test]
    fn train() {
        start_game(Params::default());
    }
}
