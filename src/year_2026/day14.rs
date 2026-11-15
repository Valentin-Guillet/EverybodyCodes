use crate::args::RunArgs;

use std::collections::HashMap;
use std::fs::read_to_string;

type NodeId = usize;

struct Node {
    parent: NodeId,
    rank: u32,
    neighbors: Vec<NodeId>,
}

impl Node {
    fn new(parent: NodeId) -> Self {
        Self {
            parent,
            rank: 0,
            neighbors: Vec::new(),
        }
    }

    fn find(nodes: &mut [Node], node_id: NodeId) -> NodeId {
        let parent = nodes[node_id].parent;
        if parent == node_id {
            return parent;
        }

        let parent_parent = Node::find(nodes, parent);
        nodes[node_id].parent = parent_parent;
        parent_parent
    }

    fn union(nodes: &mut [Node], node_id1: NodeId, node_id2: NodeId) {
        let root1 = Node::find(nodes, node_id1);
        let root2 = Node::find(nodes, node_id2);
        if root1 == root2 {
            return;
        }
        let [node1, node2] = nodes.get_disjoint_mut([root1, root2]).unwrap();
        if node1.rank < node2.rank {
            node1.parent = root2;
        } else if node1.rank > node2.rank {
            node2.parent = root1;
        } else {
            node2.parent = root1;
            node1.rank += 1;
        }
    }
}

struct Edge {
    start: NodeId,
    end: NodeId,
    weight: u32,
}

impl Edge {
    fn new(node1: NodeId, node2: NodeId, weight: u32) -> Self {
        Self {
            start: node1.min(node2),
            end: node1.max(node2),
            weight,
        }
    }
}

pub fn run(args: &RunArgs) -> u32 {
    let data = read_to_string(&args.input_file).expect("Error opening input file");
    let window: Vec<Vec<char>> = data
        .trim_end()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    match args.part {
        1 => count_bindings(&window),
        2 => {
            let (mut nodes, edges) = parse_graph(&window);
            get_minimal_spanning_tree_weight(&mut nodes, &edges)
        }
        3 => {
            let (mut nodes, edges) = parse_graph(&window);
            get_minimal_bindings_with_charges(&mut nodes, edges)
        }
        _ => unreachable!(),
    }
}

fn count_bindings(window: &[Vec<char>]) -> u32 {
    let mut nb_bindings = 0;
    for row in 0..window.len() {
        for col in 0..window[0].len() {
            if row == 0 || window[row - 1][col] != window[row][col] {
                nb_bindings += 1;
            }
            if col == 0 || window[row][col - 1] != window[row][col] {
                nb_bindings += 1;
            }

            if row == window.len() - 1 {
                nb_bindings += 1;
            }
            if col == window[0].len() - 1 {
                nb_bindings += 1;
            }
        }
    }
    nb_bindings
}

fn get_neighbors(window: &[Vec<char>], (row, col): (usize, usize)) -> Vec<(usize, usize)> {
    let mut neighbors = Vec::new();
    if row > 0 {
        neighbors.push((row - 1, col));
    }
    if row < window.len() - 1 {
        neighbors.push((row + 1, col));
    }
    if col > 0 {
        neighbors.push((row, col - 1));
    }
    if col < window[0].len() - 1 {
        neighbors.push((row, col + 1));
    }
    neighbors
}

fn get_piece_neighbors(
    window: &[Vec<char>],
    seen: &mut Vec<Vec<bool>>,
    init_row: usize,
    init_col: usize,
) -> HashMap<char, u32> {
    let piece = window[init_row][init_col];

    let mut neighbor_count = HashMap::new();
    let mut to_see: Vec<(usize, usize)> = vec![(init_row, init_col)];

    while let Some(pos) = to_see.pop() {
        if seen[pos.0][pos.1] {
            continue;
        }
        seen[pos.0][pos.1] = true;

        let neighbors = get_neighbors(window, pos);
        let nb_frame_connections = 4 - neighbors.len() as u32;
        for neigh_pos in neighbors {
            let neighbor_piece = window[neigh_pos.0][neigh_pos.1];
            if seen[neigh_pos.0][neigh_pos.1] {
                continue;
            }
            if neighbor_piece != piece {
                *neighbor_count.entry(neighbor_piece).or_insert(0) += 1;
            } else {
                to_see.push(neigh_pos);
            }
        }

        // Add connections to frame
        if nb_frame_connections > 0 {
            *neighbor_count.entry(' ').or_insert(0) += nb_frame_connections;
        }
    }

    neighbor_count
}

fn parse_graph(window: &[Vec<char>]) -> (Vec<Node>, Vec<Edge>) {
    let mut nb_nodes = 1;
    let mut node_map: HashMap<char, NodeId> = HashMap::from([(' ', 0)]);
    let mut edges = Vec::new();
    let mut seen: Vec<Vec<bool>> = vec![vec![false; window[0].len()]; window.len()];

    for row in 0..window.len() {
        for col in 0..window[0].len() {
            if seen[row][col] {
                continue;
            }
            let node_char = window[row][col];
            let node_id = *node_map.entry(node_char).or_insert_with(|| {
                nb_nodes += 1;
                nb_nodes - 1
            });

            for (neighbor, weight) in get_piece_neighbors(window, &mut seen, row, col) {
                let neighbor_id = *node_map.entry(neighbor).or_insert_with(|| {
                    nb_nodes += 1;
                    nb_nodes - 1
                });
                edges.push(Edge::new(node_id, neighbor_id, weight));
            }
        }
    }

    let nodes = (0..nb_nodes).map(Node::new).collect();
    edges.sort_unstable_by_key(|edge| edge.weight);
    (nodes, edges)
}

fn get_minimal_spanning_tree_weight(nodes: &mut [Node], edges: &[Edge]) -> u32 {
    // Kruskal algorithm
    let mut tree_weight = 0;

    for edge in edges {
        if Node::find(nodes, edge.start) == Node::find(nodes, edge.end) {
            continue;
        }
        Node::union(nodes, edge.start, edge.end);
        tree_weight += edge.weight;
    }

    tree_weight
}

fn stick_piece(nodes: &mut [Node], piece: NodeId) {
    let neighbors = nodes[piece].neighbors.clone();
    for neighbor in neighbors {
        Node::union(nodes, piece, neighbor);
    }
}

fn get_minimal_bindings_with_charges(nodes: &mut [Node], edges: Vec<Edge>) -> u32 {
    let mut min_bindings = u32::MAX;
    let nb_nodes = nodes.len();

    for &Edge { start, end, .. } in &edges{
        nodes[start].neighbors.push(end);
        nodes[end].neighbors.push(start);
    }

    for piece1 in 1..nb_nodes {
        for piece2 in piece1 + 1..nb_nodes {
            for i in 0..nb_nodes {
                nodes[i].parent = i;
                nodes[i].rank = 0;
            }

            stick_piece(nodes, piece1);
            stick_piece(nodes, piece2);

            min_bindings = min_bindings.min(get_minimal_spanning_tree_weight(nodes, &edges));
        }
    }
    min_bindings
}
