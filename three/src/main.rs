fn main() {
    let inp = include_str!("../inp.txt");

    let grid: Vec<Vec<bool>> = inp
        .lines()
        .map(|line: &str| line.chars().map(|c| c == '#').collect())
        .collect();

    let n = grid.len(); // the grid is always square

    let mut out = 0;

    for i in 0..n {
        for j in 0..n {
            if grid[i][j] {
                for k in 1..n {
                    for l in 0..n {
                        if let Some(true) = find_square(&grid, k, l, i, j) {
                            out += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{}", out);
}

fn find_square(grid: &[Vec<bool>], k: usize, l: usize, i: usize, j: usize) -> Option<bool> {
    let top_left = grid.get(i)?.get(j)?;
    let top_right = grid.get(i + l)?.get(j + k)?;
    let bottom_left = grid.get(i + k)?.get(j.checked_sub(l)?)?;
    let bottom_right = grid.get(i + k + l)?.get((j + k).checked_sub(l)?)?;

    Some(*top_left && *top_right && *bottom_left && *bottom_right)
}
