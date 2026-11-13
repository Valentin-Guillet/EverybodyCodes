use crate::args::RunArgs;

use std::fs::read_to_string;

const EPS: f64 = 0.0001;

struct Clock {
    hand: u64,
    clockwise: bool,
    position: u64,
    nb_move: u64,
}

impl Clock {
    fn get_position(&self, nb_steps: u64) -> f64 {
        if self.clockwise {
            ((self.position + nb_steps) as f64 / self.hand as f64).fract()
        } else {
            let pos = (self.position as f64 - nb_steps as f64) / self.hand as f64;
            if nb_steps > self.position {
                pos.fract() + 1.0
            } else {
                pos.fract()
            }
        }
    }
}

pub fn run(args: &RunArgs) -> u64 {
    let data = read_to_string(&args.input_file).expect("Error opening input file");
    let clock_list = parse_clocks(data.trim_end());

    match args.part {
        1 => get_calibration(&clock_list[0]),
        2 | 3 => clock_list
            .iter()
            .map(|clocks| get_calibration(clocks))
            .sum(),
        _ => unreachable!(),
    }
}

fn parse_line<T>(input_iter: &mut std::str::Lines, parse_fn: fn(&str) -> T) -> Vec<T> {
    let line = input_iter.next().unwrap();
    line[line.find(' ').unwrap() + 1..]
        .split(':')
        .map(parse_fn)
        .collect()
}

fn parse_clocks(input: &str) -> Vec<Vec<Clock>> {
    let mut input_iter = input.lines();
    let mut clock_list = Vec::new();

    loop {
        let hands: Vec<u64> = parse_line(&mut input_iter, |n| n.parse().unwrap());
        let directions: Vec<bool> = parse_line(&mut input_iter, |dir| dir == "CW");
        let positions: Vec<u64> = parse_line(&mut input_iter, |n| n.parse().unwrap());
        let nb_moves: Vec<u64> = parse_line(&mut input_iter, |n| n.parse().unwrap());
        clock_list.push(
            (0..hands.len())
                .map(|i| Clock {
                    hand: hands[i],
                    clockwise: directions[i],
                    position: positions[i],
                    nb_move: nb_moves[i],
                })
                .collect(),
        );

        if input_iter.next().is_none() {
            break;
        }
    }
    clock_list
}

fn get_calibration(clocks: &[Clock]) -> u64 {
    let mut nb_signals = 0;
    for a in 0..clocks.len() {
        for b in a + 1..clocks.len() {
            // First, both clocks move together
            let min_nb_steps = clocks[a].nb_move.min(clocks[b].nb_move);
            let move_a = if clocks[a].clockwise { 1.0 } else { -1.0 } * min_nb_steps as f64
                / clocks[a].hand as f64;
            let move_b = if clocks[b].clockwise { 1.0 } else { -1.0 } * min_nb_steps as f64
                / clocks[b].hand as f64;

            let relative_move = move_a - move_b;
            nb_signals += relative_move.abs().floor() as u64;

            let frac_movement = relative_move.fract();
            let init_a = clocks[a].get_position(0);
            let init_b = clocks[b].get_position(0);
            let relative_pos = init_b - init_a + if init_b < init_a { 1.0 } else { 0.0 };

            if relative_pos > EPS
                && ((frac_movement < 0.0 && frac_movement.abs() >= 1.0 - relative_pos - 0.0001)
                    || (frac_movement > 0.0 && frac_movement >= relative_pos - 0.0001))
            {
                nb_signals += 1;
            }

            // Then the longer one keeps ticking
            let max_nb_steps = clocks[a].nb_move.max(clocks[b].nb_move);
            let (moving_clock, still_clock) = if clocks[a].nb_move > clocks[b].nb_move {
                (&clocks[a], &clocks[b])
            } else {
                (&clocks[b], &clocks[a])
            };

            // Position of still clock after the first phase, i.e. after moving
            let end_still_pos = still_clock.get_position(min_nb_steps);

            // Position of moving clock at the end of all its turns
            let start_moving_pos = moving_clock.get_position(min_nb_steps);

            let relative_move = if moving_clock.clockwise { 1.0 } else { -1.0 }
                * (max_nb_steps - min_nb_steps) as f64
                / moving_clock.hand as f64;
            nb_signals += relative_move.abs().floor() as u64;

            let frac_movement = relative_move.fract();
            let relative_pos = end_still_pos - start_moving_pos
                + if end_still_pos < start_moving_pos {
                    1.0
                } else {
                    0.0
                };

            if relative_pos > EPS
                && ((frac_movement < 0.0 && frac_movement.abs() >= 1.0 - relative_pos - EPS)
                    || (frac_movement > 0.0 && frac_movement >= relative_pos - EPS))
            {
                nb_signals += 1;
            }
        }
    }
    nb_signals
}
