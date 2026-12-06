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
    let mut graph = vec![Node::EMPTY; input.lines().count() + 1];

    // First read all lines
    for line in input.lines().map(str::trim).filter(|s| !s.is_empty()) {
        let Some((name, neigh)) = line.split_once('-') else {
            continue;
        };
        let u = index_well(name.parse::<usize>().unwrap_or(0));

        let mut new_node = Node::EMPTY;
        for v in neigh.split(',').map(|x| x.parse::<usize>().unwrap_or(0)) {
            new_node.neighbors[new_node.degree] = index_well(v);
            new_node.degree += 1;
        }

        if graph.len() <= u {
            graph.resize(u + 1, Node::EMPTY);
        }
        graph[u] = new_node;
    }

    // Then re-read everything to add the other way around (non-directional graph)
    for n in 0..graph.len() {
        for idx in 0..graph[n].degree {
            let neighbor = graph[n].neighbors[idx];
            if graph.len() <= neighbor {
                graph.resize(neighbor + 1, Node::EMPTY);
            }
            let target = &mut graph[neighbor];
            if !target.neighbors[..target.degree].contains(&n) {
                target.neighbors[target.degree] = n;
                target.degree += 1;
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
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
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
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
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
    const ONE_COORDOS: (usize, usize) = (47, 30);
    const TWO_COORDOS: (usize, usize) = (29, 59);
    const THREE_COORDOS: (usize, usize) = (56, 35);
    const MAX_X: usize = 29; // minimum of x coordinates of the points above
    const MAX_Y: usize = 30; // same for y ; just serves as max bounds for the search of (x_min, y_min)
    const OBJECTIVE: usize = index_well(2026);

    let distances_to_one = populate_distance_from(&data.graph, 1, None);
    let distances_to_two = populate_distance_from(&data.graph, 2, None);
    let distances_to_three = populate_distance_from(&data.graph, 3, None);

    let corners: Vec<usize> = data
        .graph
        .iter()
        .enumerate()
        .filter(|(_, n)| n.degree == 2)
        .map(|(k, _)| k)
        .collect();

    let corners_distances_d1: Vec<usize> = corners
        .iter()
        .map(|&k| *distances_to_one.get(k).unwrap())
        .collect_vec();
    let corners_distances_d2: Vec<usize> = corners
        .iter()
        .map(|&k| *distances_to_two.get(k).unwrap())
        .collect_vec();
    let corners_distances_d3: Vec<usize> = corners
        .iter()
        .map(|&k| *distances_to_three.get(k).unwrap())
        .collect_vec();

    let mut x_min = 0;
    let mut y_min = 0;
    // we need to find the corners coordinats, which is a x_min, y_min. We can be sure
    for x in 0..MAX_X {
        for y in 0..MAX_Y {
            let corners_coordinates = [
                (x, y),
                (x + n - 1, y),
                (x, y + n - 1),
                (x + n - 1, y + n - 1),
            ]; // bottom right
            let distances_1: Vec<usize> = corners_coordinates
                .iter()
                .map(|u| distance(u, &ONE_COORDOS))
                .collect();
            let distances_2: Vec<usize> = corners_coordinates
                .iter()
                .map(|u| distance(u, &TWO_COORDOS))
                .collect();
            let distances_3: Vec<usize> = corners_coordinates
                .iter()
                .map(|u| distance(u, &THREE_COORDOS))
                .collect();
            if distances_1
                .iter()
                .sorted()
                .zip(corners_distances_d1.iter().sorted())
                .all(|(a, b)| a == b)
                && distances_2
                    .iter()
                    .sorted()
                    .zip(corners_distances_d2.iter().sorted())
                    .all(|(a, b)| a == b)
                && distances_3
                    .iter()
                    .sorted()
                    .zip(corners_distances_d3.iter().sorted())
                    .all(|(a, b)| a == b)
            {
                x_min = x;
                y_min = y;
                break;
            }
        }
    }

    let top_left_corner = *corners
        .iter()
        .enumerate()
        .find(|&(i, _)| {
            corners_distances_d1[i] == distance(&(x_min, y_min), &ONE_COORDOS)
                && corners_distances_d2[i] == distance(&(x_min, y_min), &TWO_COORDOS)
                && corners_distances_d3[i] == distance(&(x_min, y_min), &THREE_COORDOS)
        })
        .unwrap()
        .1;

    // Now that we have 4 points, finding the position of the objective
    // is as easy as just... trying all pairs (instant in our input)
    let d1 = *distances_to_one.get(OBJECTIVE).unwrap();
    let d2 = *distances_to_two.get(OBJECTIVE).unwrap();
    let d3 = *distances_to_three.get(OBJECTIVE).unwrap();

    let distances_to_corner = populate_distance_from(&data.graph, top_left_corner, Some(OBJECTIVE));
    let di = *distances_to_corner.get(OBJECTIVE).unwrap();

    (x_min..(n + x_min))
        .flat_map(|x| (y_min..(n + y_min)).map(move |y| (x, y)))
        .find(|&(a, b)| {
            distance(&(a, b), &ONE_COORDOS) == d1
                && distance(&(a, b), &TWO_COORDOS) == d2
                && distance(&(a, b), &THREE_COORDOS) == d3
                && distance(&(a, b), &(x_min, y_min)) == di
        })
        .and_then(|(a, b)| Some(format!("{},{}", a, b)))
}
