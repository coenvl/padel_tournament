
#[derive(Clone)]
pub struct Team {
    pub players: (u8, u8),
}

impl PartialEq for Team {
    fn eq(&self, other: &Self) -> bool {
        (self.players.0 == other.players.0 || self.players.0 == other.players.1)
            && (self.players.1 == other.players.1 || self.players.1 == other.players.0)
    }
}

impl Eq for Team {}

impl Team {
    pub fn new(a: u8, b: u8) -> Self {
        if a == b {
            panic!("Cannot have 1 player in two teams");
        }
        Team { players: (a, b) }
    }

    pub fn contains(&self, player: u8) -> bool {
        self.players.0 == player || self.players.1 == player
    }
}

