use std::collections::{HashMap, VecDeque};

type Point = (i32, i32);

fn xy((mut x, mut y): Point, (a, b): Point) -> Vec<Point> {
    let mut path = vec![(x, y)];
    while x != a {
        x += (a - x).signum();
        path.push((x, y));
    }
    while y != b {
        y += (b - y).signum();
        path.push((x, y));
    }
    path
}

fn distances(w: i32, h: i32, src: Point) -> HashMap<Point, usize> {
    let mut result = HashMap::from([(src, 0)]);
    let mut todo = VecDeque::from([src]);
    while let Some((x, y)) = todo.pop_front() {
        let next = result[&(x, y)] + 1;
        for (u, v) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
            if (0..w).contains(&u) && (0..h).contains(&v) {
                result.entry((u, v)).or_insert_with(|| {
                    todo.push_back((u, v));
                    next
                });
            }
        }
    }
    result
}

fn main() {
    let mut cases = 0;
    for w in 1..=5 {
        for h in 1..=5 {
            for x in 0..w {
                for y in 0..h {
                    let src = (x, y);
                    for (dst, steps) in distances(w, h, src) {
                        let path = xy(src, dst);
                        assert_eq!((path[0], path[path.len()-1], path.len()-1), (src, dst, steps));
                        let mut seen_y = false;
                        for coords in path.windows(2) {
                            let [(a, b), (c, d)] = [coords[0], coords[1]];
                            assert!((0..w).contains(&c) && (0..h).contains(&d));
                            assert_eq!((a-c).abs() + (b-d).abs(), 1);
                            assert!(!(seen_y && a != c));
                            seen_y |= b != d;
                        }
                        cases += 1;
                    }
                }
            }
        }
    }
    println!("mesh fixtures={cases} example_hops={}", xy((4, 1), (1, 3)).len()-1);
}
