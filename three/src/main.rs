fn main() {
    let inp = include_str!("../inp.txt");

    let grid: Vec<Vec<bool>> = inp
        .lines()
        .map(|line: &str| line.chars().map(|c| c == '#').collect())
        .collect();

    let num_rows = grid.len();
    let num_cols = grid[0].len();

    let mut out = 0;

    for i in 0..num_rows {
        for j in 0..num_cols {
            if grid[i][j] {
                let mut k = 1;
                while let Some(is_square) = find_square(&grid, k, i, j) {
                    if is_square {
                        out += 1;
                    }

                    k += 1;
                }
            }
        }
    }

    println!("{}", out);
}

fn find_square(grid: &[Vec<bool>], k: usize, i: usize, j: usize) -> Option<bool> {
    let top_left = grid.get(i)?.get(j)?;
    let top_right = grid.get(i)?.get(j + k)?;
    let bottom_left = grid.get(i + k)?.get(j)?;
    let bottom_right = grid.get(i + k)?.get(j + k)?;

    Some(*top_left && *top_right && *bottom_left && *bottom_right)
}
