mod game;
mod round;
mod team;
mod tournament;

use crate::game::Game;
use crate::round::Round;
use crate::team::Team;
use crate::tournament::Tournament;

use std::collections::{BinaryHeap, HashMap};
use std::time::Instant;

use itertools::Itertools;
use rayon::prelude::*;
use std::env;

fn _quick_init(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) -> Round {
    let team_1 = Team::new(a, b);
    let team_2 = Team::new(c, d);
    let team_3 = Team::new(e, f);
    let team_4 = Team::new(g, h);

    Round::new(
        vec![Game::new(team_1, team_2), Game::new(team_3, team_4)],
        8,
    )
}

fn generate_valid_rounds(n: u8) -> Vec<Round> {
    (1..=n)
        .tuple_combinations()
        .map(|(a, b)| Team::new(a, b))
        .tuple_combinations()
        .filter(|(a, b)| !b.contains(a.players.0) && !b.contains(a.players.1))
        .map(|(a, b)| Game::new(a, b))
        .combinations((n / 4) as usize)
        .map(|games| Round::new(games, n))
        .filter(Round::is_valid)
        .collect()
}

fn candidate_rounds<'a, 'b>(state: &'b mut State<'a>)
where
    'a: 'b,
{
    // Use the max_order to remove symmetrical tournament designs so that every round decreases its "order"
    let min_order = state.rounds.last().map_or(0, |round| round.order);

    // We only need check half the opponent pairs, since we put them symmetrically
    state.candidates.retain(|round| {
        round.order > min_order &&
        !round.teams().any(|t | *state.partners.get(&t.players).unwrap() > 0) &&
        !round
            .opponents
            .iter()
            .filter(|set| set.0 < set.1)
            .any(|set| *state.opponents.get(&set).unwrap() >= 2)
    });
    if state.rounds.last().unwrap().bye.is_some() {
        state.candidates.retain(|round| !state.byes.contains(&round.bye.unwrap()));
    }

}

#[derive(Clone, Eq, PartialEq)]
struct State<'a> {
    rounds: Vec<&'a Round>,
    partners: HashMap<(u8, u8), u8>,
    opponents: HashMap<(u8, u8), u8>,
    byes: Vec<u8>,
    candidates: Vec<&'a Round>,
}

impl Ord for State<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.rounds
            .len()
            .cmp(&other.rounds.len())
            .then(self.candidates.len().cmp(&other.candidates.len()))
            .then(
                self.rounds
                    .last()
                    .unwrap()
                    .order
                    .cmp(&other.rounds.last().unwrap().order), // .reverse() // This makes it slightly slower, but the outcome is nicer
            )
    }
}

impl PartialOrd for State<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<'a> State<'a> {
    fn new(n: usize, valid_rounds: Vec<&'a Round>) -> Self {
        let opponents: HashMap<(u8,u8), u8> = (1..=n as u8).flat_map(|i| {
            (1..=n as u8)
            .filter(move |&j| i != j)
            .map(move |j| ((i,j), 0))
        }).collect();
        
        State {
            rounds: Vec::with_capacity(n),
            partners: opponents.clone(),
            opponents,
            byes: Vec::with_capacity(n),
            candidates: valid_rounds,
        }
    }
}

fn update<'a>(state: &State<'a>, round: &'a Round) -> State<'a> {
    let mut new_state = state.clone();
    new_state.rounds.push(round);
    for team in round.partners.iter() {
        *new_state.partners.get_mut(team).unwrap() += 1;
    }
    for pair in round.opponents.iter() {
        *new_state.opponents.get_mut(pair).unwrap() += 1;
    }
    if let Some(bye) = round.bye {
        new_state.byes.push(bye);
    }
    candidate_rounds(&mut new_state);
    new_state
}

fn find_first(n: u8) -> Option<Tournament> {
    let expected_len = match n {
        4 => 3,
        5 => 5,
        8 => 7,
        9 => 9,
        12 => 11,
        _ => todo!(),
    };

    let all_valid_rounds = generate_valid_rounds(n);
    let empty_state = State::new(n as usize, all_valid_rounds.iter().collect_vec());

    // Fix first round
    let round_1 = &all_valid_rounds[0];
    let state_1 = update(&empty_state, round_1);
    let mut stack: BinaryHeap<State> = BinaryHeap::from([state_1]);

    // Parallelization does not really seem to help
    while let Some(state) = stack.pop() {
        for candidate in state.candidates.iter() {
            if state.rounds.len() + 1 == expected_len {
                let mut new_tt = state.rounds.clone();
                new_tt.push(candidate);
                let tournament = Tournament {
                    rounds: new_tt.into_iter().cloned().collect(),
                };
                println!("{}", stack.len());
                return Some(tournament);
            } else {
                let new_state = update(&state, candidate);
                if !new_state.candidates.is_empty() {
                    stack.push(new_state);
                }
            }
        }
    }
    None
}

fn find_all(n: u8) -> Vec<Tournament> {
    let expected_len = match n {
        4 => 3,
        5 => 5,
        8 => 7,
        9 => 9,
        _ => todo!(),
    };

    let all_valid_rounds = generate_valid_rounds(n);
    let empty_state = State::new(n as usize, all_valid_rounds.iter().collect());

    // Parallelization here is really helpful
    all_valid_rounds
        .par_iter()
        .flat_map(|r1| {
            let mut solutions: Vec<Tournament> = Vec::new();
            let mut stack: Vec<State> = Vec::new();
            stack.push(update(&empty_state, r1));

            while let Some(state) = stack.pop() {
                for candidate in state.candidates.iter() {
                    if state.rounds.len() + 1 == expected_len {
                        let mut new_tt = state.rounds.clone();
                        new_tt.push(candidate);
                        let tournament = Tournament {
                            rounds: new_tt.into_iter().cloned().collect(),
                        };
                        // println!("{tournament:?} --- ");
                        solutions.push(tournament);
                    } else {
                        let new_state = update(&state, candidate);
                        if !new_state.candidates.is_empty() {
                            stack.push(new_state);
                        }
                    }
                }
            }
            solutions
        })
        .collect()
}

fn arg_to_n(arg: &str) -> u8 {
    arg.parse::<u8>()
        .expect("Unable to parse argument as number")
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let start = Instant::now();
    let (n, stop_at_first) = match args.len() {
        0 | 1 => (4, true),
        2 => (arg_to_n(&args[1]), true),
        3 => (
            arg_to_n(&args[1]),
            args[2]
                .parse::<bool>()
                .expect("Unable to parse argument as boolean"),
        ),
        _ => panic!("Invalid number or parameters, please provide a single number of players."),
    };

    if stop_at_first {
        if let Some(solution) = find_first(n) {
            assert!(solution.is_valid());
            println!("{solution:?}");
        } else {
            println!("No solution found!");
        }
    } else {
        let solutions = find_all(n);
        for tt in solutions.iter() {
            assert!(tt.is_valid());
            // println!("{tt:?} --- ");
        }
        println!("Found {} solutions", solutions.len());
    }

    let elapsed = start.elapsed();
    println!("Computation finished in {elapsed:?}");
}
