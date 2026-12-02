use std::collections::HashMap;

fn main() {
    let inp = include_str!("../inp.txt").trim();

    // lookup table of doom and despair!!!!!
    let megamap = HashMap::from([
        (
            'r',
            HashMap::from([('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5), ('r', 6)]),
        ),
        (
            'o',
            HashMap::from([('y', 1), ('g', 2), ('b', 3), ('v', 4), ('r', 5), ('o', 6)]),
        ),
        (
            'y',
            HashMap::from([('g', 1), ('b', 2), ('v', 3), ('r', 4), ('o', 5), ('y', 6)]),
        ),
        (
            'g',
            HashMap::from([('b', 1), ('v', 2), ('r', 3), ('o', 4), ('y', 5), ('g', 6)]),
        ),
        (
            'b',
            HashMap::from([('v', 1), ('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6)]),
        ),
        (
            'v',
            HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]),
        ),
    ]);

    let mut chars_vec: Vec<char> = inp.chars().collect();
    chars_vec.sort_by_key(|c| megamap.get(&'r').unwrap().get(c).unwrap());
    let new_prog: String = chars_vec.iter().rev().collect();

    let mut dist = 0;
    let mut current = 'r';
    for c in new_prog.chars() {
        dist += megamap.get(&current).unwrap().get(&c).unwrap();
        current = c;
    }

    println!("{}", dist);
}
