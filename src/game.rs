use crate::team::Team;

#[derive(Clone)]
pub struct Game {
    pub teams: (Team, Team),
}

impl PartialEq for Game {
    fn eq(&self, other: &Self) -> bool {
        (self.teams.0 == other.teams.0 || self.teams.0 == other.teams.1)
            && (self.teams.1 == other.teams.1 || self.teams.1 == other.teams.0)
    }
}

impl Eq for Game {}

impl Game {
    pub fn new(a: Team, b: Team) -> Self {
        if a == b {
            panic!("Cannot have same team on both sides");
        }
        if a.players.0 == b.players.0
            || a.players.0 == b.players.1
            || a.players.1 == b.players.0
            || a.players.1 == b.players.1
        {
            panic!("Cannot have same player on both teams");
        }
        Game {
            teams: (a, b)
        }
    }

    pub fn players(&self) -> Vec<u8> {
        vec![
            self.teams.0.players.0,
            self.teams.0.players.1,
            self.teams.1.players.0,
            self.teams.1.players.1,
        ]
    }

}

