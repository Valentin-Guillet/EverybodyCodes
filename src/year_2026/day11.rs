use crate::args::RunArgs;

use std::{collections::HashSet, fs::read_to_string};

pub fn run(args: &RunArgs) -> u32 {
    let data = read_to_string(&args.input_file).expect("Error opening input file");

    let (nb_portals, shortcuts) = parse_input(data.trim_end());
    match args.part {
        1 => get_normal_strain(nb_portals, 1) as u32 - get_strain(nb_portals, &shortcuts, 1),
        2 => get_normal_strain(nb_portals, 3) as u32 - get_min_strain(nb_portals, &shortcuts, 3),
        3 => {
            get_normal_strain(nb_portals, 3) as u32
                - get_min_strain_with_crystals(nb_portals, &shortcuts, 3)
        }
        _ => unreachable!(),
    }
}

fn parse_input(input: &str) -> (usize, Vec<(usize, usize)>) {
    let lines: Vec<&str> = input.lines().collect();
    let nb_portals = lines[0][9..].parse().unwrap();
    let shortcuts = lines[2..]
        .iter()
        .map(|line| {
            let (val1, val2) = line.split_once(' ').unwrap();
            (
                val1.parse::<usize>().unwrap() - 1,
                val2.parse::<usize>().unwrap() - 1,
            )
        })
        .collect();

    (nb_portals, shortcuts)
}

fn get_normal_strain(nb_portals: usize, nb_links: usize) -> usize {
    let nb_complete_groups = (nb_portals - 1) / 2 / nb_links;
    let nb_remaining = (nb_portals + 1) / 2 - nb_complete_groups * nb_links - 1;
    if nb_portals % 2 == 0 {
        nb_portals
            * (nb_links * nb_complete_groups + 2 * nb_remaining + 1)
            * (nb_complete_groups + 1)
    } else {
        nb_portals * (nb_links * nb_complete_groups + 2 * nb_remaining) * (nb_complete_groups + 1)
    }
}

fn get_init_dist_matrix(nb_portals: usize, nb_links: usize) -> Vec<Vec<u32>> {
    let dist_to_first: Vec<u32> = std::iter::once(0)
        .chain(
            (1..nb_portals)
                .map(|portal| ((portal - 1).min(nb_portals - portal - 1) / nb_links + 1) as u32),
        )
        .collect();

    let mut dist_matrix: Vec<Vec<u32>> = vec![dist_to_first];
    for i in 1..nb_portals {
        dist_matrix.push(
            std::iter::once(dist_matrix[i - 1][nb_portals - 1])
                .chain(dist_matrix[i - 1][..nb_portals - 1].iter().copied())
                .collect(),
        );
    }
    dist_matrix
}

fn get_neighbors(nb_portals: usize, dist_matrix: &[Vec<u32>]) -> Vec<Vec<usize>> {
    let mut neighbors = vec![Vec::new(); nb_portals];
    for i in 0..nb_portals {
        for j in i + 1..nb_portals {
            if dist_matrix[i][j] == 1 {
                neighbors[i].push(j);
                neighbors[j].push(i);
            }
        }
    }
    neighbors
}

fn add_shortcuts(
    dist_matrix: &[Vec<u32>],
    neighbors: &mut [Vec<usize>],
    shortcuts: &[(usize, usize)],
) -> Vec<Vec<u32>> {
    let mut dist_matrix: Vec<Vec<u32>> = dist_matrix.iter().cloned().collect();
    for &(start, end) in shortcuts {
        neighbors[start].push(end);
        neighbors[end].push(start);
    }
    let mut to_see: HashSet<(usize, usize)> = shortcuts.iter().copied().collect();
    let mut dist = 1;
    while !to_see.is_empty() {
        for (start, end) in std::mem::take(&mut to_see) {
            if dist_matrix[start][end] < dist {
                continue;
            }
            dist_matrix[start][end] = dist;
            dist_matrix[end][start] = dist;

            for &neigh in &neighbors[start] {
                if dist_matrix[end][neigh] > dist + 1 {
                    to_see.insert((end.min(neigh), end.max(neigh)));
                }
            }
            for &neigh in &neighbors[end] {
                if dist_matrix[start][neigh] > dist + 1 {
                    to_see.insert((start.min(neigh), start.max(neigh)));
                }
            }
        }
        dist += 1;
    }
    dist_matrix
}

fn get_strain(nb_portals: usize, shortcuts: &[(usize, usize)], nb_links: usize) -> u32 {
    let dist_matrix = get_init_dist_matrix(nb_portals, nb_links);
    let mut neighbors = get_neighbors(nb_portals, &dist_matrix);
    let dist_matrix = add_shortcuts(&dist_matrix, &mut neighbors, &shortcuts);
    dist_matrix.iter().flatten().sum::<u32>()
}

fn get_min_strain(nb_portals: usize, shortcuts: &[(usize, usize)], nb_links: usize) -> u32 {
    let init_dist_matrix = get_init_dist_matrix(nb_portals, nb_links);
    let mut init_neighbors = get_neighbors(nb_portals, &init_dist_matrix);
    let init_dist_matrix = add_shortcuts(&init_dist_matrix, &mut init_neighbors, shortcuts);

    let mut min_strain = u32::MAX;
    for i in 0..nb_portals {
        for j in i + 1..nb_portals {
            if init_dist_matrix[i][j] == 1 {
                continue;
            }
            let mut neighbors = init_neighbors.clone();
            let dist_matrix = add_shortcuts(&init_dist_matrix, &mut neighbors, &[(i, j)]);
            min_strain = min_strain.min(dist_matrix.iter().flatten().sum());
        }
    }
    min_strain
}

fn get_valid_permutations_rec(
    n: usize,
    seen: &mut Vec<bool>,
    depth: usize,
) -> Vec<Vec<(usize, usize)>> {
    if depth == n / 2 - 1 {
        let perm: Vec<usize> = (0..n).filter(|&i| !seen[i]).collect();
        return vec![vec![(perm[0], perm[1])]];
    }
    let start = seen.iter().position(|is_seen| !is_seen).unwrap();
    seen[start] = true;
    let mut permutations = Vec::new();
    for end in start + 1..n {
        if seen[end] {
            continue;
        }
        seen[end] = true;
        for mut perm in get_valid_permutations_rec(n, seen, depth + 1) {
            perm.push((start, end));
            permutations.push(perm);
        }
        seen[end] = false;
    }
    seen[start] = false;
    permutations
}

fn get_valid_permutations(n: usize) -> Vec<Vec<(usize, usize)>> {
    let mut seen = vec![false; n];
    get_valid_permutations_rec(n, &mut seen, 0)
}

fn get_pairings(
    dist_matrix: &[Vec<u32>],
    start_index: usize,
    permutations: &[Vec<(usize, usize)>],
) -> Vec<Vec<(usize, usize)>> {
    let nb_portals = dist_matrix.len();
    let mut pairings = Vec::new();
    'outer: for permutation in permutations {
        let mut pairing = Vec::new();
        for (perm_start, perm_end) in permutation {
            let portal_start = start_index + perm_start * nb_portals / 8;
            let portal_end = start_index + perm_end * nb_portals / 8;
            if dist_matrix[portal_start][portal_end] == 1 {
                continue 'outer;
            }
            pairing.push((portal_start, portal_end));
        }
        pairings.push(pairing);
    }
    pairings
}

fn get_min_strain_with_crystals(
    nb_portals: usize,
    shortcuts: &[(usize, usize)],
    nb_links: usize,
) -> u32 {
    let init_dist_matrix = get_init_dist_matrix(nb_portals, nb_links);
    let mut init_neighbors = get_neighbors(nb_portals, &init_dist_matrix);
    let init_dist_matrix = add_shortcuts(&init_dist_matrix, &mut init_neighbors, shortcuts);

    let permutations = get_valid_permutations(8);

    let mut min_strain = u32::MAX;
    for i in 0..nb_portals / 8 {
        for links in get_pairings(&init_dist_matrix, i, &permutations) {
            let mut neighbors = init_neighbors.clone();
            let dist_matrix = add_shortcuts(&init_dist_matrix, &mut neighbors, &links);
            min_strain = min_strain.min(dist_matrix.iter().flatten().sum());
        }
    }
    min_strain
}
