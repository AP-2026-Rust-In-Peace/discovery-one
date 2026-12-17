use geometry::Map;
use messages::harness_prelude::ShipChannelManager;
use shiptrait::ship_trait::ShipTrait;

pub struct Ship<T: Map + Clone + PartialEq + Send> {
    channel: ShipChannelManager<T>,
}

impl<T: Map + Clone + PartialEq + Send> ShipTrait<T> for Ship<T> {
    fn new(channel: ShipChannelManager<T>) -> Self {
        Self { channel }
    }

    fn run(&mut self) {
        todo!()
    }
}

fn main() {
    println!("Hello, world!");
}
