use crate::args::RunArgs;

use std::collections::HashMap;
use std::fs::read_to_string;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Copy, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn from(c: char) -> Self {
        match c {
            '^' => Direction::Up,
            'v' => Direction::Down,
            '<' => Direction::Left,
            '>' => Direction::Right,
            _ => unreachable!(),
        }
    }

    fn turn_clockwise(&mut self) {
        *self = match self {
            Direction::Up => Direction::Right,
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
        }
    }

    fn turn_around(&mut self) {
        *self = match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Clone, Copy)]
struct Ghost {
    pos: (usize, usize),
    dir: Direction,
    nb_collisions: u64,
}

impl Ghost {
    fn step(&mut self, map: &[Vec<char>]) {
        let next_pos = match self.dir {
            Direction::Up => (self.pos.0 - 1, self.pos.1),
            Direction::Down => (self.pos.0 + 1, self.pos.1),
            Direction::Left => (self.pos.0, self.pos.1 - 1),
            Direction::Right => (self.pos.0, self.pos.1 + 1),
        };
        if map[next_pos.0][next_pos.1] == '#' {
            self.dir.turn_clockwise();
            self.nb_collisions += 1;
        } else {
            self.pos = next_pos;
        }
    }
}

pub fn run(args: &RunArgs) -> u64 {
    let data = read_to_string(&args.input_file).expect("Error opening input file");
    let mut map: Vec<Vec<char>> = data
        .trim_end()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut ghosts = get_ghosts(&mut map);

    match args.part {
        1 => count_collisions(&map, &mut ghosts, 10),
        2 => count_nb_turns(&map, &mut ghosts, 10000),
        3 => count_nb_turns_efficient(&map, &mut ghosts, 1000000000000),
        _ => unreachable!(),
    }
}

fn get_ghosts(map: &mut [Vec<char>]) -> Vec<Ghost> {
    let mut ghosts = Vec::new();
    for row in 0..map.len() {
        for col in 0..map[row].len() {
            let cell = &mut map[row][col];
            if *cell != '.' && *cell != '#' {
                ghosts.push(Ghost {
                    pos: (row, col),
                    dir: Direction::from(*cell),
                    nb_collisions: 0,
                });
                *cell = '.';
            }
        }
    }
    ghosts
}

fn run_one_step(map: &[Vec<char>], ghosts: &mut Vec<Ghost>, collision_limit: u64) -> bool {
    let nb_ghosts = ghosts.len();
    let mut ghost_pos: HashMap<(usize, usize), u32> = HashMap::new();
    for ghost in ghosts.iter_mut() {
        ghost.step(map);
        *ghost_pos.entry(ghost.pos).or_insert(0) += 1;
    }
    ghosts.retain(|ghost| ghost.nb_collisions < collision_limit);

    for ghost in ghosts.iter_mut() {
        if ghost_pos[&ghost.pos] == 1 {
            continue;
        }
        ghost.dir.turn_around();
        ghost.nb_collisions += 1;
    }
    ghosts.retain(|ghost| ghost.nb_collisions < collision_limit);
    ghosts.len() < nb_ghosts
}

fn count_collisions(map: &[Vec<char>], ghosts: &mut Vec<Ghost>, nb_steps: u32) -> u64 {
    for _ in 0..nb_steps {
        run_one_step(map, ghosts, u64::MAX);
    }
    ghosts.iter().map(|ghost| ghost.nb_collisions).sum()
}

fn count_nb_turns(map: &[Vec<char>], ghost_map: &mut Vec<Ghost>, collision_limit: u64) -> u64 {
    let mut nb_turns = 0;
    while !ghost_map.is_empty() {
        run_one_step(map, ghost_map, collision_limit);
        nb_turns += 1;
    }
    nb_turns
}

fn get_ghosts_hash(ghosts: &Vec<Ghost>) -> u64 {
    let mut hash = 0;
    for ghost in ghosts {
        let mut hasher = DefaultHasher::new();
        ghost.pos.hash(&mut hasher);
        ghost.dir.hash(&mut hasher);
        hash ^= hasher.finish();
    }
    hash
}

fn count_nb_turns_efficient(
    map: &[Vec<char>],
    ghosts: &mut Vec<Ghost>,
    collision_limit: u64,
) -> u64 {
    let mut total_nb_steps = 0;
    while !ghosts.is_empty() {
        // Run until we find a similar state
        let mut nb_steps = 0;
        let mut ghost_hashes: HashMap<u64, (Vec<Ghost>, u64)> = HashMap::new();
        let mut last_ghosts_hash = 0;
        let mut collision_happened = false;
        while !collision_happened {
            let ghosts_copy = ghosts.iter().copied().collect();
            last_ghosts_hash = get_ghosts_hash(&ghosts_copy);
            if ghost_hashes.contains_key(&last_ghosts_hash) {
                break;
            }
            ghost_hashes.insert(last_ghosts_hash, (ghosts_copy, nb_steps));
            nb_steps += 1;
            collision_happened = run_one_step(map, ghosts, collision_limit);
        }

        if collision_happened {
            total_nb_steps += nb_steps;
            continue;
        }

        // Get the min number of cycles before a ghost disappears
        let mut min_nb_cycles = u64::MAX;
        let (prev_ghosts, prev_nb_steps) = &ghost_hashes[&last_ghosts_hash];
        for (prev_ghost, curr_ghost) in prev_ghosts.iter().zip(ghosts.iter()) {
            let mut nb_cycles = (collision_limit - prev_ghost.nb_collisions)
                / (curr_ghost.nb_collisions - prev_ghost.nb_collisions);
            if (collision_limit - prev_ghost.nb_collisions)
                % (curr_ghost.nb_collisions - prev_ghost.nb_collisions)
                == 0
            {
                nb_cycles = nb_cycles.saturating_sub(1);
            }
            if nb_cycles < min_nb_cycles {
                min_nb_cycles = nb_cycles;
            }
        }

        if min_nb_cycles > 0 {
            // Skip all these cycles
            total_nb_steps += min_nb_cycles * (nb_steps - prev_nb_steps) + prev_nb_steps;
            for (prev_ghost, curr_ghost) in prev_ghosts.iter().zip(ghosts.iter_mut()) {
                curr_ghost.nb_collisions +=
                    (min_nb_cycles - 1) * (curr_ghost.nb_collisions - prev_ghost.nb_collisions);
            }
        }
        let mut ghost_disappeared = false;
        while !ghost_disappeared {
            total_nb_steps += 1;
            ghost_disappeared = run_one_step(map, ghosts, collision_limit);
        }
    }

    total_nb_steps
}
