use crate::args::RunArgs;

use std::fs::read_to_string;

enum Shape {
    Rectangle {
        width: usize,
        height: usize,
    },
    Lshape {
        long_width: usize,
        long_height: usize,
        short_width: usize,
        short_height: usize,
    },
    GapRectangle {
        left_width: usize,
        gap_width: usize,
        right_width: usize,
        top_height: usize,
        gap_height: usize,
        bottom_height: usize,
    },
}

impl Shape {
    fn get_nb_spells(&self) -> usize {
        match self {
            &Self::Rectangle { width, height } => width.min(height),
            &Self::Lshape {
                long_width,
                long_height,
                short_width,
                short_height,
            } => {
                if short_width < long_height - short_height {
                    short_width + short_height.min(long_width - short_width)
                } else if short_height < long_width - short_width {
                    long_height
                } else {
                    long_height.min(long_width)
                }
            }
            &Self::GapRectangle {
                left_width,
                gap_width,
                right_width,
                top_height,
                gap_height,
                bottom_height,
            } => get_gap_rect_nb_spells_rec(
                &vec![0, 1, 2, 3, 5, 6, 7, 8],
                [left_width, gap_width, right_width],
                [top_height, gap_height, bottom_height],
                0,
            ),
        }
    }
}

fn get_gap_rect_nb_spells_rec(
    init_sections: &Vec<usize>,
    widths: [usize; 3],
    heights: [usize; 3],
    depth: usize,
) -> usize {
    if init_sections.is_empty() {
        return 0;
    }

    // Horizontal spells in section
    let mut sections = init_sections.clone();
    let section = sections.pop().unwrap();
    sections.retain(|sec| sec / 3 == 1 || sec / 3 != section / 3);
    let nb_horizontal_spells =
        heights[section / 3] + get_gap_rect_nb_spells_rec(&sections, widths, heights, depth + 1);

    // Vertical spells in section
    let mut sections = init_sections.clone();
    let section = sections.pop().unwrap();
    sections.retain(|sec| sec % 3 == 1 || sec % 3 != section % 3);
    let nb_vertical_spells =
        widths[section % 3] + get_gap_rect_nb_spells_rec(&sections, widths, heights, depth + 1);

    nb_horizontal_spells.min(nb_vertical_spells)
}

pub fn run(args: &RunArgs) -> u32 {
    let data = read_to_string(&args.input_file).expect("Error opening input file");
    let map: Vec<Vec<char>> = data
        .trim_end()
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    get_nb_spells(map)
}

fn delete_shape_row(map: &mut Vec<Vec<char>>, row: usize, col: usize) -> usize {
    let mut nb_cols = 0;
    while col + nb_cols < map[0].len() && map[row][col + nb_cols] == '#' {
        map[row][col + nb_cols] = '.';
        nb_cols += 1;
    }
    nb_cols
}

fn delete_shape(map: &mut Vec<Vec<char>>, init_row: usize, init_col: usize) -> Shape {
    let (mut w2, mut w3) = (0, 0);
    let (mut h1, mut h2) = (0, 0);

    let mut w1 = delete_shape_row(map, init_row, init_col);

    let mut row = init_row + 1;
    let mut col = init_col;
    while row < map.len() {
        let line_width = delete_shape_row(map, row, col);

        if w2 == 0 {
            // Case 𜸧
            if line_width == 0 {
                while col < init_col + w1 && map[row][col] == '.' {
                    col += 1;
                }
                if col == init_col + w1 {
                    break; // It's a rectangle
                }
                h1 = row - init_row;
                w2 = w1;
                w1 = delete_shape_row(map, row, col);

                // Case 𜸽
            } else if line_width > w1 {
                h2 = row;
                w2 = line_width;

                // Case 𜹄
            } else if col > 0 && map[row][col - 1] == '#' {
                h2 = row;
                while col > 0 && map[row][col - 1] == '#' {
                    col -= 1;
                }
                w2 = w1 + delete_shape_row(map, row, col);

                // Case 𜸛 and start of gap rectangle
            } else if w2 == 0 && line_width < w1 {
                h1 = row - init_row;
                w2 = w1;
                w1 = line_width;
            }

        // Case gap rectangle
        } else if line_width > w1 && h2 == 0 {
            let mut right_col = col + w2 - 1;
            while map[row - 1][right_col] == '#' {
                right_col -= 1;
                w3 += 1;
            }
            w2 -= w1 + w3;
            h2 = row - init_row - h1;
            for r in init_row + h1..row {
                delete_shape_row(map, r, right_col + 1);
            }
        } else if line_width == 0 {
            break;
        }
        row += 1;
    }

    // Case rectangle
    if w2 == 0 {
        Shape::Rectangle {
            width: w1,
            height: row - init_row,
        }

    // Case L-Shape
    } else if w3 == 0 {
        let short_height = if h2 != 0 { row - h2 } else { h1 };
        Shape::Lshape {
            long_width: w2,
            long_height: row - init_row,
            short_width: w1,
            short_height,
        }

    // Case GapRectangle
    } else {
        Shape::GapRectangle {
            left_width: w1,
            gap_width: w2,
            right_width: w3,
            top_height: h1,
            gap_height: h2,
            bottom_height: row - init_row - h2 - h1,
        }
    }
}

fn get_nb_spells(mut map: Vec<Vec<char>>) -> u32 {
    let mut nb_spells = 0;
    for row in 0..map.len() {
        for col in 0..map[0].len() {
            if map[row][col] != '#' {
                continue;
            }
            let shape = delete_shape(&mut map, row, col);
            nb_spells += shape.get_nb_spells() as u32;
        }
    }
    nb_spells as u32
}
