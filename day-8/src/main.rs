use std::collections::HashMap;
use std::fs::read_to_string;

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
    z: i32,
}

fn euclid_dist_sq(p1: &Point, p2: &Point) -> i64 {
    let dx = (p1.x - p2.x) as i64;
    let dy = (p1.y - p2.y) as i64;
    let dz = (p1.z - p2.z) as i64;
    dx * dx + dy * dy + dz * dz
}

fn main() {
    let input = read_to_string("input.txt").unwrap();
    let mut points: Vec<Point> = Vec::new();
    
    for line in input.lines() {
        let mut coords = line.split(",");
        let x: i32 = coords.next().unwrap().parse().unwrap();
        let y: i32 = coords.next().unwrap().parse().unwrap();
        let z: i32 = coords.next().unwrap().parse().unwrap();
        points.push(Point { x, y, z });
    }

    let mut distances: Vec<(i64, usize, usize)> = Vec::new();
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let dist = euclid_dist_sq(&points[i], &points[j]);
            distances.push((dist, i, j));
        }
    }

    distances.sort();

    let mut circuits: Vec<Vec<usize>> = Vec::new();
    let mut mp: HashMap<usize, bool> = HashMap::new();

    for i in 0..distances.len() {
        let point1 = distances[i].1;
        let point2 = distances[i].2;

        let in_mp1 = *mp.get(&point1).unwrap_or(&false);
        let in_mp2 = *mp.get(&point2).unwrap_or(&false);

        if !in_mp1 && !in_mp2 {
            circuits.push(vec![point1, point2]);
            mp.insert(point1, true);
            mp.insert(point2, true);
        } else if in_mp1 && !in_mp2 {
            for j in 0..circuits.len() {
                if circuits[j].contains(&point1) {
                    circuits[j].push(point2);
                    mp.insert(point2, true);
                    break;
                }
            }
        } else if in_mp2 && !in_mp1 {
            for j in 0..circuits.len() {
                if circuits[j].contains(&point2) {
                    circuits[j].push(point1);
                    mp.insert(point1, true);
                    break;
                }
            }
        } else {
            let mut i1 = usize::MAX;
            let mut i2 = usize::MAX;
            for j in 0..circuits.len() {
                if circuits[j].contains(&point1) {
                    i1 = j;
                }
                if circuits[j].contains(&point2) {
                    i2 = j;
                }
                if i1 != usize::MAX && i2 != usize::MAX {
                    break;
                }
            }
            if i1 != i2 {
                let (first, second) = if i1 < i2 { (i1, i2) } else { (i2, i1) };
                let circuit2 = circuits.remove(second);
                circuits[first].extend(circuit2);
            }
        }
        if circuits.len() == 1 && mp.len() == points.len() {
            let answer = (points[point1].x as i128) * (points[point2].x as i128);
            println!("{}", answer);
            return;
        }
    }
}