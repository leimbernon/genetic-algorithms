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

use genetic_algorithms::gp::{
    sanitize_f32_fitness, GpConfiguration, GpGa, GpNode, MathNode32, Node,
    chromosome::GpChromosome,
};
use genetic_algorithms::rng;
use rand::Rng;

/// Target function: f(x) = x² + x
fn target(x: f32) -> f32 {
    x * x + x
}

/// Generates a fully-populated tree of exactly `max_depth` levels with
/// variable terminals (10% chance).
fn full_tree_with_variables(
    max_depth: usize,
    rng: &mut impl Rng,
) -> Node<MathNode32> {
    if max_depth <= 1 {
        // 90% Const, 10% Var(0)
        return if rng.random::<f64>() < 0.1 {
            Node::Terminal(MathNode32::Var(0))
        } else {
            Node::Terminal(MathNode32::sample_random_terminal(rng))
        };
    }
    let functions = MathNode32::all_functions();
    if functions.is_empty() {
        return if rng.random::<f64>() < 0.1 {
            Node::Terminal(MathNode32::Var(0))
        } else {
            Node::Terminal(MathNode32::sample_random_terminal(rng))
        };
    }
    let idx = rng.random_range(0..functions.len());
    let f = functions[idx].clone();
    let arity = f.arity();
    let children: Vec<Box<Node<MathNode32>>> = (0..arity)
        .map(|_| Box::new(full_tree_with_variables(max_depth - 1, rng)))
        .collect();
    Node::Function { value: f, children }
}

/// Generates a tree where branches can stop at any depth with
/// variable terminals (10% chance).
fn grow_tree_with_variables(
    max_depth: usize,
    rng: &mut impl Rng,
) -> Node<MathNode32> {
    let functions = MathNode32::all_functions();
    if max_depth <= 1 || functions.is_empty() || rng.random::<f64>() < 0.5 {
        // 90% Const, 10% Var(0)
        return if rng.random::<f64>() < 0.1 {
            Node::Terminal(MathNode32::Var(0))
        } else {
            Node::Terminal(MathNode32::sample_random_terminal(rng))
        };
    }
    let idx = rng.random_range(0..functions.len());
    let f = functions[idx].clone();
    let arity = f.arity();
    let children: Vec<Box<Node<MathNode32>>> = (0..arity)
        .map(|_| Box::new(grow_tree_with_variables(max_depth - 1, rng)))
        .collect();
    Node::Function { value: f, children }
}

/// Custom initializer that includes variable terminals (Var(0)) in addition to
/// the standard ramped half-and-half with ephemeral random constants.
fn init_with_variables(
    pop_size: usize,
    init_max_depth: usize,
) -> Vec<GpChromosome<MathNode32>> {
    let mut rng = rng::make_rng();
    let depth_range = 2..=init_max_depth.max(2);
    let num_depths = depth_range.clone().count().max(1);
    let per_depth = (pop_size / num_depths).max(1);

    let mut pop: Vec<GpChromosome<MathNode32>> = Vec::with_capacity(pop_size);

    'outer: for d in depth_range {
        for i in 0..per_depth {
            if pop.len() >= pop_size {
                break 'outer;
            }
            let root = if i % 2 == 0 {
                // full method with variables
                full_tree_with_variables(d, &mut rng)
            } else {
                // grow method with variables
                grow_tree_with_variables(d, &mut rng)
            };
            pop.push(GpChromosome::with_root(Box::new(root)));
        }
    }

    // Fill remainder if pop_size is not evenly divisible by num_depths.
    while pop.len() < pop_size {
        let root = grow_tree_with_variables(init_max_depth.max(2), &mut rng);
        pop.push(GpChromosome::with_root(Box::new(root)));
    }

    pop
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

    // Use custom initializer with variable terminals
    let mut engine: GpGa<MathNode32> = GpGa::new(config, fitness_fn, init_with_variables);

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
