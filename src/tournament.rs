use std::collections::HashMap;
use itertools::Itertools;
use std::fmt::Debug;

use crate::round::Round;

pub struct Tournament {
    pub rounds: Vec<Round>,
}

impl Debug for Tournament {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.rounds.iter().try_for_each(|r| {
            f.write_fmt(format_args!("{:?}\n", r))
        })
    }
}

impl Tournament {

    pub fn partners(&self) -> HashMap<&(u8, u8), u8> {
        let mut ret: HashMap<&(u8, u8), u8> = HashMap::new();
        for round in &self.rounds {
            for team in round.partners.iter() {
                *ret.entry(team).or_insert(0) += 1;
            }
        }
        ret
    }

    pub fn opponents(&self) -> HashMap<&(u8, u8), u8> {
        let mut ret: HashMap<&(u8, u8), u8> = HashMap::new();
        for round in &self.rounds {
            for ops in round.opponents.iter() {
                *ret.entry(ops).or_insert(0) += 1;
            }
        }
        ret
    }

    pub fn is_valid(&self) -> bool {
        let players: Vec<u8> = self.rounds
            .iter()
            .flat_map(|r| r.players())
            .unique()
            .collect();
        let partners = self.partners();
        // Check if all partner pairs occur exactly once
        if players
            .iter()
            .flat_map(|p1| players.iter().map(move |p2| (p1, p2)))
            .filter(|(a, b)| a != b)
            .map(|(&a, &b)| partners.get(&(a, b)).unwrap_or(&0))
            .any(|&c| c != 1)
        {
            return false;
        }
        // Check if all opponent pairs occur exactly twice
        let opponents = self.opponents();
        if players
            .iter()
            .flat_map(|p1| players.iter().map(move |p2| (p1, p2)))
            .filter(|(a, b)| a != b)
            .map(|(&a, &b)| opponents.get(&(a, b)).unwrap_or(&0))
            .any(|&c| c != 2)
        {
            return false;
        }
        // Check if nobody plays himself
        self.rounds.iter().all(|round| round.is_valid())
    }

}