use std::fmt::Debug;
use std::iter::once;

use itertools::Itertools;

use crate::game::Game;
use crate::team::Team;

#[derive(Clone)]
pub struct Round {
    pub games: Vec<Game>,
    pub order: u64,
    pub bye: Option<u8>,
    pub opponents: Vec<(u8,u8)>,
    pub partners: Vec<(u8,u8)>
}

impl PartialEq for Round {
    fn eq(&self, other: &Self) -> bool {
        self.games.iter().all(|g| other.games.contains(g))
            && other.games.iter().all(|g| self.games.contains(g))
    }
}

impl Eq for Round {}

impl Debug for Round {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.games.iter().try_for_each(|g| {
            f.write_fmt(format_args!("({},{}) - ({},{})\t",
                g.teams.0.players.0,
                g.teams.0.players.1,
                g.teams.1.players.0,
                g.teams.1.players.1
            ))
        })?;
        if let Some(bye) = self.bye {
            return f.write_fmt(format_args!("({})", bye));
        } else {
            f.write_str("")
        }
    }
}

impl Round {
    pub fn new(games: Vec<Game>, n: u8) -> Self {
        Round {
            order: Round::order(&games, n),
            bye: Round::bye(&games, n),
            partners: Round::partner_pairs(&games),
            opponents: Round::opponent_pairs(&games),
            games,
        }
    }

    pub fn teams(&self) -> impl Iterator<Item = &Team> + '_ {
        self.games
            .iter()
            .flat_map(|g| once(&g.teams.0).chain(once(&g.teams.1)))
    }

    pub fn players(&self) -> impl Iterator<Item = u8> + '_ {
        self.teams()
            .flat_map(|t| once(t.players.0).chain(once(t.players.1)))
    }

    pub fn is_valid(&self) -> bool {
        self.players().count() == self.players().unique().count()
    }

    fn order(games: &[Game], n: u8) -> u64 {
        games
            .iter()
            .flat_map(|g| g.players())
            .rev()
            .enumerate()
            .map(|(i, g)| (n as u64).pow(i as u32) * (g-1) as u64)
            .sum()
    }

    fn bye(games: &[Game], n: u8) -> Option<u8> {
        let players: Vec<u8> = games.iter().flat_map(|g| g.players()).collect();
        (1..=n).find(|p| !players.contains(p))
    }

    fn partner_pairs(games: &[Game]) -> Vec<(u8, u8)> {
        games.iter().flat_map(|g| {
            once((g.teams.0.players.0, g.teams.0.players.1))
                .chain(once((g.teams.0.players.1, g.teams.0.players.0)))
                .chain(once((g.teams.1.players.0, g.teams.1.players.1)))
                .chain(once((g.teams.1.players.1, g.teams.1.players.0)))
        }).collect()
    }

    fn opponent_pairs(games: &[Game]) -> Vec<(u8, u8)> {
        games.iter().flat_map(|g| {
            once((g.teams.0.players.0, g.teams.1.players.0))
                .chain(once((g.teams.0.players.0, g.teams.1.players.1)))
                .chain(once((g.teams.0.players.1, g.teams.1.players.0)))
                .chain(once((g.teams.0.players.1, g.teams.1.players.1)))
                .chain(once((g.teams.1.players.0, g.teams.0.players.0)))
                .chain(once((g.teams.1.players.0, g.teams.0.players.1)))
                .chain(once((g.teams.1.players.1, g.teams.0.players.0)))
                .chain(once((g.teams.1.players.1, g.teams.0.players.1)))
        }).collect()
    }
}
