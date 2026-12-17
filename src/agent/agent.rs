use rurel::mdp::Agent;
use rurel::mdp::State;

#[derive(PartialEq, Eq, Hash, Clone)]
struct ShipState {
    x: i32,
    y: i32,
}

#[derive(PartialEq, Eq, Hash, Clone)]
struct MyAction {
    dx: i32,
    dy: i32,
}

impl State for ShipState {
    type A = MyAction;
    fn reward(&self) -> f64 {
        // Negative Euclidean distance
        -((((10 - self.x).pow(2) + (10 - self.y).pow(2)) as f64).sqrt())
    }
    fn actions(&self) -> Vec<MyAction> {
        vec![
            MyAction { dx: 0, dy: -1 }, // up
            MyAction { dx: 0, dy: 1 },  // down
            MyAction { dx: -1, dy: 0 }, // left
            MyAction { dx: 1, dy: 0 },  // right
        ]
    }
}

pub(crate) struct ShipAgent {
    state: ShipState,
}

impl Agent<ShipState> for ShipAgent {
    fn current_state(&self) -> &ShipState {
        &self.state
    }
    fn take_action(&mut self, action: &MyAction) -> () {
        match action {
            &MyAction { dx, dy } => {
                self.state = ShipState {
                    x: (((self.state.x + dx) % 21) + 21) % 21, // (x+dx) mod 21
                    y: (((self.state.y + dy) % 21) + 21) % 21, // (y+dy) mod 21
                }
            }
        }
    }
}
