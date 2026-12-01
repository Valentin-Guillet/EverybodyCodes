use crate::RunArgs;

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::fs::read_to_string;

struct Tunnel {
    entrance_col: usize,
    exit_col: usize,
    length: usize,
    nb_sulfur: usize,
}

impl Tunnel {
    fn new(entrance_col: usize, exit_col: usize, height: usize, nb_sulfur: usize) -> Self {
        let length = 2 * height + exit_col - entrance_col;
        Self {
            entrance_col,
            exit_col,
            length,
            nb_sulfur,
        }
    }
}

struct Section {
    start_col: usize,
    end_col: usize,
    tunnels: Vec<Tunnel>,
}

impl Section {
    fn mirror(start_col: usize, end_col: usize, col: usize) -> usize {
        let mid_col = (start_col + end_col) / 2;
        if start_col % 2 == end_col % 2 {
            2 * mid_col - col
        } else {
            2 * mid_col - col + 1
        }
    }

    fn count_tunnel_sulfur(
        maze: &[Vec<char>],
        col: usize,
        exit_col: usize,
        tunnel_height: usize,
        top: bool,
    ) -> usize {
        let add_or_sub = if top {
            usize::saturating_sub
        } else {
            usize::saturating_add
        };
        let central_row = maze.len() / 2;
        (1..tunnel_height)
            .map(|dr| (add_or_sub(central_row, dr), col))
            .chain((col..=exit_col).map(|c| (add_or_sub(central_row, tunnel_height), c)))
            .chain(
                (1..tunnel_height)
                    .rev()
                    .map(|dr| (add_or_sub(central_row, dr), exit_col)),
            )
            .filter(|&(x, y)| maze[x][y] == '@')
            .count()
    }

    fn new(maze: &[Vec<char>], start_col: usize) -> Self {
        let central_row = maze.len() / 2;
        let end_col = start_col
            + 1
            + maze[1][start_col + 1..]
                .iter()
                .position(|&c| c == '#')
                .unwrap();
        let mid_col = start_col + 1 + (end_col - start_col) / 2;

        let mut tunnel_height = maze.len() / 2 - 1;
        let mut tunnels = Vec::new();
        for col in start_col + 1..mid_col {
            if maze[central_row - 1][col] == '#' {
                continue;
            }

            let exit_col = Section::mirror(start_col, end_col, col);
            let top_nb_sulfur =
                Section::count_tunnel_sulfur(maze, col, exit_col, tunnel_height, true);
            if top_nb_sulfur > 0 {
                tunnels.push(Tunnel::new(col, exit_col, tunnel_height, top_nb_sulfur));
            }

            let bot_nb_sulfur =
                Section::count_tunnel_sulfur(maze, col, exit_col, tunnel_height, false);
            if bot_nb_sulfur > 0 {
                tunnels.push(Tunnel::new(col, exit_col, tunnel_height, bot_nb_sulfur));
            }

            tunnel_height -= 2;
        }

        Self {
            start_col,
            end_col,
            tunnels,
        }
    }

    fn get_cycles(&self) -> Vec<(&Tunnel, Option<&Tunnel>)> {
        let mut cycles = Vec::new();
        for i in 0..self.tunnels.len() {
            cycles.push((&self.tunnels[i], None));
            for j in i + 1..self.tunnels.len() {
                cycles.push((&self.tunnels[i], Some(&self.tunnels[j])));
            }
        }
        cycles
    }
}

#[derive(Clone)]
struct AdjNode {
    neighbor_id: usize,
    dist: usize,
    nb_sulfur: usize,
    tunnel_id: Option<usize>,
}

impl AdjNode {
    fn new(neighbor_id: usize, dist: usize, nb_sulfur: usize, tunnel_id: Option<usize>) -> Self {
        Self {
            neighbor_id,
            dist,
            nb_sulfur,
            tunnel_id,
        }
    }
}

#[derive(Eq, PartialEq)]
struct State {
    dist: usize,
    node: usize,
    sulfur: usize,
    seen_best_cycle: bool,
    last_tunnel: Option<usize>,

    best_cycle_length: usize,
    best_cycle_sulfur: usize,
}

impl State {
    fn new(
        dist: usize,
        node: usize,
        sulfur: usize,
        seen_best_cycle: bool,
        last_tunnel: Option<usize>,
        best_cycle_length: usize,
        best_cycle_sulfur: usize,
    ) -> Self {
        Self {
            dist,
            node,
            sulfur,
            seen_best_cycle,
            last_tunnel,
            best_cycle_length,
            best_cycle_sulfur,
        }
    }

    fn get_cost(&self) -> usize {
        self.dist - (self.sulfur / self.best_cycle_sulfur) * self.best_cycle_length
    }

    fn get_next_state(&self, neighbor: &AdjNode, best_cycle_nodes: &HashSet<usize>) -> State {
        State::new(
            self.dist + neighbor.dist,
            neighbor.neighbor_id,
            self.sulfur + neighbor.nb_sulfur,
            self.seen_best_cycle || best_cycle_nodes.contains(&neighbor.neighbor_id),
            neighbor.tunnel_id,
            self.best_cycle_length,
            self.best_cycle_sulfur,
        )
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .get_cost()
            .cmp(&self.get_cost())
            .then_with(|| self.node.cmp(&other.node))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn run(args: &RunArgs) -> u64 {
    let data = read_to_string(&args.input_file).expect("Error opening input file");
    let maze: Vec<Vec<char>> = data
        .trim_end()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    match args.part {
        1 => count_min_seconds(&maze),
        2 => get_sulfur(&maze, 2026, false),
        3 => get_sulfur(&maze, 202620262026, true),
        _ => unreachable!(),
    }
}

fn get_sections(maze: &[Vec<char>]) -> Vec<Section> {
    let central_row = maze.len() / 2;
    let mut start_col = 0;

    let mut sections = Vec::new();
    loop {
        let new_section = Section::new(maze, start_col);
        start_col = new_section.end_col;
        sections.push(new_section);
        while start_col < maze[0].len() - 1 && maze[central_row - 1][start_col + 1] == '#' {
            start_col += 1;
        }
        if start_col == maze[0].len() - 1 {
            break;
        }
    }
    sections
}

fn count_min_seconds(maze: &[Vec<char>]) -> u64 {
    let mut nb_seconds = 0;
    let sections = get_sections(maze);

    // Before first section + after last section + walls between sections
    nb_seconds += sections[0].start_col;
    for i in 0..sections.len() - 1 {
        nb_seconds += sections[i + 1].start_col - sections[i].end_col;
    }
    nb_seconds += maze[0].len() - 1 - sections.last().unwrap().end_col;

    // Shortest path for each section
    for section in sections {
        if section.tunnels.is_empty() {
            // No sulfur to recolt, go straight
            nb_seconds += section.end_col - section.start_col;
            continue;
        };

        let mut curr_col = section.start_col;
        let mid_col = (section.start_col + section.end_col) / 2;

        for tunnel in &section.tunnels {
            // Go to tunnel entrance
            let (entrance_col, exit_col) = if curr_col <= mid_col {
                (tunnel.entrance_col, tunnel.exit_col)
            } else {
                (tunnel.exit_col, tunnel.entrance_col)
            };
            nb_seconds += curr_col.abs_diff(entrance_col);

            // Take tunnel
            nb_seconds += tunnel.length;
            curr_col = exit_col;
        }

        // Get to section exit
        nb_seconds += section.end_col.abs_diff(curr_col);
    }

    nb_seconds as u64
}

fn get_sulfur(maze: &[Vec<char>], target_nb_sulfur: u64, aim_exact: bool) -> u64 {
    let sections = get_sections(maze);

    let mut best_cycle: (usize, &Tunnel, Option<&Tunnel>) = (0, &sections[0].tunnels[0], None);
    let mut total_best_sulfur_ratio = 0.0;
    for (index, section) in sections.iter().enumerate() {
        for (tunnel1, tunnel2) in section.get_cycles() {
            let total_path_length = match tunnel2 {
                None => tunnel1.length + tunnel1.exit_col - tunnel1.entrance_col,
                Some(tunnel) => {
                    tunnel1.length + tunnel.length + tunnel1.exit_col - tunnel.exit_col
                        + tunnel.entrance_col
                        - tunnel1.entrance_col
                }
            };
            let total_nb_sulfur = tunnel1.nb_sulfur + tunnel2.map(|t| t.nb_sulfur).unwrap_or(0);
            let sulfur_ratio = total_nb_sulfur as f32 / total_path_length as f32;
            if sulfur_ratio > total_best_sulfur_ratio {
                total_best_sulfur_ratio = sulfur_ratio;
                best_cycle = (index, tunnel1, tunnel2);
            }
        }
    }

    let best_cycle_sulfur = best_cycle.1.nb_sulfur + best_cycle.2.map(|t| t.nb_sulfur).unwrap_or(0);
    let best_cycle_length = best_cycle.1.length + best_cycle.1.exit_col - best_cycle.1.entrance_col
        + best_cycle
            .2
            .map(|tunnel2| tunnel2.length - (tunnel2.exit_col - tunnel2.entrance_col))
            .unwrap_or(0);

    let mid_row = maze.len() / 2;
    let node_cols: Vec<usize> = (0..maze[0].len())
        .filter(|&col| col == 0 || col == maze[0].len() - 1 || maze[mid_row - 1][col] != '#')
        .collect();
    let nb_nodes = node_cols.len();

    let mut best_cycle_cols = HashSet::new();
    best_cycle_cols.insert(best_cycle.1.entrance_col);
    best_cycle_cols.insert(best_cycle.1.exit_col);
    if let Some(tunnel2) = best_cycle.2 {
        best_cycle_cols.insert(tunnel2.entrance_col);
        best_cycle_cols.insert(tunnel2.exit_col);
    }

    let mut best_cycle_nodes = HashSet::new();
    let mut neighbors: Vec<Vec<AdjNode>> = vec![Vec::new(); nb_nodes];
    for i in 0..nb_nodes - 1 {
        let neighbor_dist = node_cols[i + 1] - node_cols[i];
        neighbors[i].push(AdjNode::new(i + 1, neighbor_dist, 0, None));
        neighbors[i + 1].push(AdjNode::new(i, neighbor_dist, 0, None));

        if best_cycle_cols.contains(&node_cols[i]) {
            best_cycle_nodes.insert(i);
        }
    }
    if best_cycle_cols.contains(&node_cols[nb_nodes - 1]) {
        best_cycle_nodes.insert(nb_nodes - 1);
    }

    let mut nb_tunnels = 0;
    for (tunnel_id, tunnel) in sections
        .iter()
        .flat_map(|section| &section.tunnels)
        .enumerate()
    {
        nb_tunnels += 1;
        let entrance_node = node_cols
            .iter()
            .position(|&col| col == tunnel.entrance_col)
            .unwrap();
        let exit_node = node_cols
            .iter()
            .position(|&col| col == tunnel.exit_col)
            .unwrap();
        neighbors[entrance_node].push(AdjNode::new(
            exit_node,
            tunnel.length,
            tunnel.nb_sulfur,
            Some(tunnel_id),
        ));
        neighbors[exit_node].push(AdjNode::new(
            entrance_node,
            tunnel.length,
            tunnel.nb_sulfur,
            Some(tunnel_id),
        ));
    }

    let mut heap = BinaryHeap::new();
    heap.push(State::new(
        0,
        0,
        0,
        false,
        None,
        best_cycle_length,
        best_cycle_sulfur,
    ));

    let mut dists =
        vec![vec![vec![vec![usize::MAX; nb_tunnels + 1]; 2]; best_cycle_sulfur]; nb_nodes];
    dists[0][0][0][0] = 0;

    let target_rem = target_nb_sulfur as usize % best_cycle_sulfur;
    while let Some(state) = heap.pop() {
        let rem = state.sulfur % best_cycle_sulfur;
        if state.node == nb_nodes - 1 && state.seen_best_cycle {
            if !aim_exact || rem == target_rem {
                return (state.dist
                    + (target_nb_sulfur as usize - state.sulfur) / best_cycle_sulfur
                        * best_cycle_length) as u64;
            }
        }

        let state_tunnel = state.last_tunnel.map(|id| id + 1).unwrap_or(0);
        if state.get_cost() > dists[state.node][rem][state.seen_best_cycle as usize][state_tunnel] {
            continue;
        }

        for neighbor in &neighbors[state.node] {
            // Can't take the same tunnel twice in a row (U-turn forbidden)
            if state
                .last_tunnel
                .is_some_and(|tunnel_id| neighbor.tunnel_id.is_some_and(|t| tunnel_id == t))
            {
                continue;
            }

            let new_state = state.get_next_state(neighbor, &best_cycle_nodes);
            let new_cost = new_state.get_cost();
            let new_state_tunnel = new_state.last_tunnel.map(|v| v + 1).unwrap_or(0);
            let new_rem = new_state.sulfur % best_cycle_sulfur;
            if new_cost
                < dists[new_state.node][new_rem][new_state.seen_best_cycle as usize]
                    [new_state_tunnel]
            {
                dists[new_state.node][new_rem][new_state.seen_best_cycle as usize]
                    [new_state_tunnel] = new_cost;
                heap.push(new_state);
            } else {
            }
        }
    }
    unreachable!()
}
