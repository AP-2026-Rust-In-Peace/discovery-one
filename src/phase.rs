pub struct Training;
pub struct Trained;

pub trait AgentPhase {}

impl AgentPhase for Training {}
impl AgentPhase for Trained {}
