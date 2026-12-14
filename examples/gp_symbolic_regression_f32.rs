/*!
# Genetic Programming: Symbolic Regression (f32)

GP symbolic regression using `GpGa<MathNode32>` to rediscover the function
`f(x) = x² + x`. The fitness function is mean squared error over 20 training
points in `[-2, 2]`. Lower MSE is better (minimization).

Expression trees use `MathNode32` built-ins: `Add`, `Sub`, `Mul`, `ProtectedDiv`,
`Const(f32)` (ERC), and `Var(0)` (the input variable `x`). Variable values are
injected at evaluation time via `Node::<MathNode32>::eval_with_vars`.

Fitness values are sanitized with `sanitize_f32_fitness` to handle potential
non-finite results from f32 arithmetic.

Run with:
```sh
cargo run --example gp_symbolic_regression_f32
```
*/

use genetic_algorithms::gp::{sanitize_f32_fitness, GpConfiguration, GpGa, MathNode32, Node};
use genetic_algorithms::rng;

/// Target function: f(x) = x² + x
fn target(x: f32) -> f32 {
    x * x + x
}

fn main() {
    let _ = env_logger::try_init();
    rng::set_seed(Some(42));

    // 20 evenly-spaced training points in [-2, 2] as f32
    let training: Vec<f32> = (0..20)
        .map(|i| -2.0_f32 + i as f32 * (4.0_f32 / 19.0))
        .collect();
    let targets: Vec<f32> = training.iter().map(|&x| target(x)).collect();

    let fitness_fn = move |tree: &Node<MathNode32>| -> f64 {
        let mse: f32 = training
            .iter()
            .zip(targets.iter())
            .map(|(&x, &y)| {
                let pred = tree.eval_with_vars(&[x]);
                (pred - y).powi(2)
            })
            .sum::<f32>()
            / training.len() as f32;
        // Sanitize: convert to f64 and replace NaN/inf with worst finite value for minimization
        sanitize_f32_fitness(mse as f64, false)
    };

    let config = GpConfiguration::new()
        .with_population_size(200)
        .with_max_generations(80)
        .with_init_max_depth(4)
        .with_max_depth(8)
        .with_max_node_count(150)
        .with_fitness_target(Some(1e-4));

    let mut engine: GpGa<MathNode32> = GpGa::with_ramped_half_and_half(config, fitness_fn);

    println!("== GP Symbolic Regression (f32): f(x) = x² + x ==");
    println!("population=200, max_generations=80, target_mse=1e-4");
    println!("------------------------------------------------");

    let result = engine.run().expect("GP engine run should succeed");

    println!("Generations: {}", result.generations);
    println!("Best MSE:    {:.8}", result.best_fitness);
    println!("Best expr:   {}", result.best);
    assert!(
        result.best_fitness.is_finite(),
        "best_fitness must be finite"
    );
    assert!(result.best_fitness >= 0.0, "MSE must be non-negative");
}
