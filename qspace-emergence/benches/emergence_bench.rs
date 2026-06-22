//! Benchmarks for emergence simulation

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use qspace_emergence::{EmergenceConfig, EmergenceSimulation, GraphTopology};

fn bench_emergence_step(c: &mut Criterion) {
    let config = EmergenceConfig {
        n_nodes: 100,
        topology: GraphTopology::Random { p: 0.1 },
        ..Default::default()
    };
    let mut sim = EmergenceSimulation::new(config);

    c.bench_function("emergence_step_100_nodes", |b| {
        b.iter(|| {
            sim.step();
            black_box(&sim);
        })
    });
}

fn bench_pattern_detection(c: &mut Criterion) {
    let config = EmergenceConfig {
        n_nodes: 50,
        topology: GraphTopology::SmallWorld { k: 4, beta: 0.3 },
        ..Default::default()
    };
    let mut sim = EmergenceSimulation::new(config);

    // Pre-evolve
    sim.run(100);

    c.bench_function("pattern_detection_50_nodes", |b| {
        b.iter(|| {
            sim.patterns.detect(&sim.graph);
            black_box(&sim.patterns);
        })
    });
}

fn bench_metrics_computation(c: &mut Criterion) {
    let config = EmergenceConfig {
        n_nodes: 50,
        topology: GraphTopology::Random { p: 0.15 },
        ..Default::default()
    };
    let mut sim = EmergenceSimulation::new(config);
    sim.run(200);

    c.bench_function("metrics_computation", |b| {
        b.iter(|| {
            let metrics = sim.compute_metrics();
            black_box(metrics);
        })
    });
}

criterion_group!(
    benches,
    bench_emergence_step,
    bench_pattern_detection,
    bench_metrics_computation
);
criterion_main!(benches);
