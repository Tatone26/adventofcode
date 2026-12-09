use std::collections::VecDeque;

use itertools::Itertools;

// Specificity of input : the graph is dense (names of 1..N) but 0 is replaced by 2026.
// Using a simple Vec and indexing by opsition is possible, while making sure we take care of 2026 correctly.
// This is our fast hashmap.

#[derive(Clone, Copy)]
pub struct Node {
    neighbors: [usize; 4],
    degree: usize,
}

impl Node {
    const EMPTY: Self = Self {
        neighbors: [0; 4],
        degree: 0,
    };
}

type Graph = Vec<Node>;

pub struct ParsedData {
    pub graph: Graph,
}

const fn index_well(n: usize) -> usize {
    match n {
        2026 => 0,
        _ => n,
    }
}

pub fn parse(input: &str) -> ParsedData {
    let mut graph = Vec::new();

    for line in input.lines() {
        let Some((name, neigh)) = line.trim().split_once('-') else {
            continue;
        };
        let u = index_well(name.parse().unwrap_or(0));

        for v_str in neigh.split(',') {
            let v = index_well(v_str.trim().parse().unwrap_or(0));
            let needed = u.max(v) + 1;
            if graph.len() < needed {
                graph.resize(needed, Node::EMPTY);
            }
            // Adding both sides since we are on a undirected graph :
            {
                let first = graph.get_mut(u).unwrap();
                first.neighbors[first.degree] = v;
                first.degree += 1;
            }
            {
                let second = graph.get_mut(v).unwrap();
                second.neighbors[second.degree] = u;
                second.degree += 1;
            }
        }
    }

    ParsedData { graph }
}

fn populate_border_distance(graph: &Graph) -> Vec<usize> {
    let borders = graph
        .iter()
        .enumerate()
        .filter(|(_, n)| n.degree == 3)
        .map(|(k, _)| k);
    let mut queue: VecDeque<(usize, usize)> = VecDeque::with_capacity(graph.len());
    let mut distances = vec![0; graph.len()];
    borders.for_each(|k| {
        queue.push_back((k, 0));
        distances[k] = 0;
    });

    while let Some((next, steps)) = queue.pop_front() {
        let node = &graph[next];
        for nei in &node.neighbors[..node.degree] {
            if distances[*nei] == 0 {
                distances[*nei] = steps + 1;
                queue.push_back((*nei, steps + 1));
            }
        }
    }

    distances
}

pub fn part1(data: &ParsedData) -> (usize, ()) {
    // We use "distance to closest border" to find the middle point.
    // It is just the one that is farthest.
    // This is only of the many methods we could implement, but I don't see any that
    // manage to prune a significant part of the search
    let distances = populate_border_distance(&data.graph);
    let found = distances
        .iter()
        .enumerate()
        .max_by(|(_, i), (_, j)| i.cmp(j))
        .unwrap_or((0, &0))
        .0;

    (found, ())
}

/// Creates a distance graph from a given point
/// Can take an objective point to stop when found.
fn populate_distance_from(graph: &Graph, start: usize, stop: Option<usize>) -> Vec<usize> {
    let mut queue: VecDeque<(usize, usize)> = VecDeque::with_capacity(graph.len());
    let mut distances = vec![0; graph.len()];
    queue.push_back((start, 0));
    distances.insert(start, 0);

    while let Some((next, steps)) = queue.pop_front() {
        let node = &graph[next];
        for nei in &node.neighbors[..node.degree] {
            if distances[*nei] == 0 {
                distances[*nei] = steps + 1;
                queue.push_back((*nei, steps + 1));
            }
            if let Some(x) = stop
                && *nei == x
            {
                return distances;
            }
        }
    }

    distances
}

const fn distance(first: &(usize, usize), second: &(usize, usize)) -> usize {
    first.0.abs_diff(second.0) + first.1.abs_diff(second.1)
}

pub fn part2(data: &ParsedData, _ctx: &()) -> Option<String> {
    // Distances don't change depending on orientation or coordinates ;
    // That way, all distances from the three given points are fixed.
    // We are looking for a (x, y) pair such that the manhattan distance calculated by coordinates
    // is the exact same as the one calculated by walking the graph.
    // The issue is we have 3 points, and that is NOT ENOUGH in Manhattan distance to find a unique candidate.
    // Adding the top-left corner worked in my case.
    // Adding another corner would solve it in every case at no additional cost.
    let n = (data.graph.iter().filter(|n| n.degree == 3).count() / 4) + 2;

    // Problem constants:
    const FIXED_COORDS: [(usize, usize); 3] = [(47, 30), (29, 59), (56, 35)];
    const MAX_X: usize = 29; // minimum of x coordinates of the points above
    const MAX_Y: usize = 30; // same for y ; just serves as max bounds for the search of (x_min, y_min)
    const OBJECTIVE: usize = index_well(2026);

    let distances_to_fixed: [Vec<usize>; 3] = [
        populate_distance_from(&data.graph, 1, None),
        populate_distance_from(&data.graph, 2, None),
        populate_distance_from(&data.graph, 3, None),
    ];

    let corners = data
        .graph
        .iter()
        .enumerate()
        .filter(|(_, n)| n.degree == 2)
        .map(|(k, _)| k);

    let corners_distances: [Vec<usize>; 3] = distances_to_fixed
        .clone()
        .map(|d| corners.clone().map(|k| *d.get(k).unwrap()).collect());

    // we need to find the corners coordinats, which is a x_min, y_min.
    // We brute force all potential positions. Only one point should be correct.
    let (x_min, y_min) = (0..MAX_X)
        .cartesian_product(0..MAX_Y)
        .find(|&(x, y)| {
            let pot_corners_coordos = [
                (x, y),
                (x + n - 1, y),
                (x, y + n - 1),
                (x + n - 1, y + n - 1),
            ];

            let distances = FIXED_COORDS.iter().map(|coordos| {
                pot_corners_coordos
                    .iter()
                    .map(move |u| distance(u, coordos))
            });

            distances
                .zip(corners_distances.clone())
                .all(|(dists, cor_dists)| {
                    dists
                        .sorted()
                        .zip(cor_dists.iter().sorted())
                        .all(|(a, &b)| a == b)
                })
        })
        .unwrap_or((0, 0));

    // The top-left corner has coordinates (x_min, y_min).
    let top_left_corner = corners
        .clone()
        .enumerate()
        .find(|&(i, _)| {
            (0..3).all(|f| corners_distances[f][i] == distance(&(x_min, y_min), &FIXED_COORDS[f]))
        })
        .unwrap_or((0, 0))
        .1;

    // Now that we have 4 points, finding the position of the objective
    // is as easy as just... trying all pairs again (instant in our input)

    let ds = distances_to_fixed
        .iter()
        .map(|dist| dist.get(OBJECTIVE).unwrap());

    let distances_to_corner = populate_distance_from(&data.graph, top_left_corner, Some(OBJECTIVE));
    let di = [distances_to_corner.get(OBJECTIVE).unwrap()];

    (x_min..(n + x_min))
        .cartesian_product(y_min..(n + y_min))
        .find(|&(a, b)| {
            ds.clone()
                .chain(di)
                .zip(FIXED_COORDS.iter().chain([&(x_min, y_min)]))
                .all(|(&di, fi)| distance(&(a, b), fi) == di)
        })
        .map(|(a, b)| format!("{},{}", a, b))
}
