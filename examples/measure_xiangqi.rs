//! Compare the cost of starting a local Xiangqi round in release builds.
use game_hub::games::CATALOG;
use std::{hint::black_box, time::Instant};

fn main() {
    const ROUNDS: u64 = 4000;
    let entry = CATALOG.iter().find(|game| game.id == "xiangqi").unwrap();
    let mut samples = [0.0; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for seed in 0..ROUNDS {
            black_box(entry.start(2, black_box(seed)));
        }
        *sample = start.elapsed().as_secs_f64() * 1_000_000.0 / ROUNDS as f64;
    }
    samples.sort_by(f64::total_cmp);
    println!(
        "Xiangqi 2P: {:.2} µs/round (median of 7 × {ROUNDS})",
        samples[3]
    );
}
