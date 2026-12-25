# Migrating to v3.0.0

v3.0.0 is a breaking release that cleans up the public API before the v3.x feature window opens.
Every change has been **deprecated since v2.2.0** and is now removed or restructured.

This guide covers every breaking change with before/after code for each.
See [`CHANGELOG.md`](./CHANGELOG.md) for the full change list.

Coming from 3.1? Go to [Upgrading from v3.1 to v3.2.0](#upgrading-from-v31-to-v320).

---

## Trait split: ChromosomeT + LinearChromosome

**What changed:** `ChromosomeT` now defines only the minimal core contract (fitness
and age). The flat-slice DNA surface (`dna()`, `dna_mut()`, `set_dna()`, `set_fitness_fn()`,
`new_gene()`, `set_gene()`) moved to a new `LinearChromosome: ChromosomeT` supertrait.
All built-in engines, operators, and chromosomes already implement it.

**Who is affected:** Anyone who implemented a custom chromosome type.

### Before

```rust,ignore
use genetic_algorithms::traits::{ChromosomeT, GeneT};

#[derive(Clone, Default)]
struct MyChromosome {
    dna: Vec<MyGene>,
    fitness: f64,
    age: usize,
}

impl ChromosomeT for MyChromosome {
    type Gene = MyGene;

    fn dna(&self) -> &[MyGene] { &self.dna }
    fn dna_mut(&mut self) -> &mut [MyGene] { &mut self.dna }
    fn set_dna(&mut self, dna: std::borrow::Cow<[MyGene]>) {
        self.dna = dna.into_owned();
    }
    fn set_fitness_fn<F>(&mut self, f: F) -> &mut Self
    where F: Fn(&[MyGene]) -> f64 + Send + Sync + 'static
    { /* ... */ self }
    fn new_gene(&self) -> MyGene { MyGene::default() }
    fn calculate_fitness(&mut self) { /* ... */ }
    fn fitness(&self) -> f64 { self.fitness }
    fn set_fitness(&mut self, v: f64) { self.fitness = v; }
    fn age(&self) -> usize { self.age }
    fn set_age(&mut self, v: usize) { self.age = v; }
}
```

### After

```rust,ignore
// Core contract: fitness + age only.
impl ChromosomeT for MyChromosome {
    type Gene = MyGene;

    fn calculate_fitness(&mut self) { /* your logic */ }
    fn fitness(&self) -> f64 { self.fitness }
    fn set_fitness(&mut self, v: f64) -> &mut Self { self.fitness = v; self }
    fn age(&self) -> usize { self.age }
    fn set_age(&mut self, v: usize) -> &mut Self { self.age = v; self }
}

// Flat-slice surface: required for all built-in operators.
impl LinearChromosome for MyChromosome {
    fn dna(&self) -> &[MyGene] { &self.dna }
    fn dna_mut(&mut self) -> &mut [MyGene] { &mut self.dna }
    fn set_dna<'a>(&mut self, dna: Cow<'a, [MyGene]>) -> &mut Self {
        self.dna = dna.into_owned();
        self
    }
    fn set_fitness_fn<F>(&mut self, f: F) -> &mut Self
    where F: Fn(&[MyGene]) -> f64 + Send + Sync + 'static
    { /* store closure */ self }
    // new_gene(), set_gene() and reset() have default implementations.
}
```

[docs/traits.md](docs/traits.md#a-chromosome-of-your-own) has a complete example.

### Compiler error

```
error[E0277]: the trait bound `MyChromosome: LinearChromosome` is not satisfied
  --> src/main.rs:12:5
   |
12 |     .with_chromosome_length(ChromosomeLength::Fixed(20))
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `LinearChromosome` is not implemented for `MyChromosome`
   |
   = help: implement `LinearChromosome` for `MyChromosome`
```

> **Note:** In v3, all built-in operators (selection, crossover, mutation, survivor) bound on `LinearChromosome` instead of `ChromosomeT`. If your custom chromosome only implements `ChromosomeT`, every operator call site fails with the E0277 error above. Add an `impl LinearChromosome for YourChromosome { ... }` block (see the After example above) to restore compatibility. Tree-shaped chromosomes that intentionally do NOT support flat-slice access should implement `TreeChromosome: ChromosomeT` and use the `GpGa<U>` engine instead of `Ga<U>`.

**Custom non-linear chromosomes:** If your chromosome is not flat-slice (e.g., a tree structure),
implement `ChromosomeT` only. Operators that work on fitness/age (`Survivor::Fitness`,
`selection::Tournament`) still accept it. Operators that call `dna()` require `LinearChromosome`
and are not usable with non-linear types by design.

---

## LinearChromosome: `default()` renamed to `reset()`

**What changed:** The `default(mut self) -> Self` reset helper on `LinearChromosome` is
renamed to `reset(&mut self) -> &mut Self`. This removes ambiguity with the `Default` trait and
adopts a builder-style mutable reference return.

### Before

```rust,ignore
let chromosome = my_chromosome.default(); // resets fitness, age, dna
```

### After

```rust,ignore
let chromosome = my_chromosome.reset(); // same effect, returns &mut Self
```

### Compiler error

```
error[E0599]: no method named `default` found for type `MyChromosome` in the current scope
  --> src/main.rs:8:34
   |
8  |     let chromosome = my_chromosome.default();
   |                                    ^^^^^^^ method not found in `MyChromosome`
   |
   = help: the `LinearChromosome::default()` method was renamed to `reset()` in v3.0.0; `Default::default()` (the standard trait) is unaffected
```

The `Default` trait is unaffected and still returns a zero-initialized chromosome.

---

## Reporter removed — use GaObserver

**What changed:** The `Reporter<U>` trait and its implementations (`SimpleReporter`,
`DurationReporter`, `NoopReporter`) are removed. The `with_reporter()` builder on `Ga<U>` is
also removed. Use `GaObserver<U>` instead — available since v2.2.0, it provides 11 lifecycle
hooks vs Reporter's 4, uses `Arc<dyn>` for thread-safe sharing, and uses `&self` instead of
`&mut self`.

### Before

```rust,ignore
use genetic_algorithms::reporter::SimpleReporter;

let mut ga = Ga::new()
    .with_population_size(100)
    .with_chromosome_length(ChromosomeLength::Fixed(20))
    // ...
    .with_reporter(Box::new(SimpleReporter::new(10)))
    .build()
    .unwrap();
```

### After

```rust,ignore
use genetic_algorithms::observer::LogObserver;
use std::sync::Arc;

let mut ga = Ga::new()
    .with_population_size(100)
    .with_chromosome_length(ChromosomeLength::Fixed(20))
    // ...
    .with_observer(Arc::new(LogObserver))
    .build()
    .unwrap();
```

### Compiler error

```
error[E0432]: unresolved import `genetic_algorithms::reporter`
  --> src/main.rs:1:5
   |
1  | use genetic_algorithms::reporter::SimpleReporter;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `reporter` in the root
   |
error[E0599]: no method named `with_reporter` found for struct `Ga`
  --> src/main.rs:8:10
   |
8  |     .with_reporter(Box::new(SimpleReporter::new(10)))
   |      ^^^^^^^^^^^^^ method not found in `Ga<_>`
```

**Built-in observers** (all in `genetic_algorithms::observer`):
- `LogObserver` — emits `log!()` calls matching the pre-v2.2.0 output (direct drop-in for `SimpleReporter`)
- `CompositeObserver` — composes multiple observers into one
- `MetricsObserver` — emits `metrics!()` counters/gauges (requires `observer-metrics` feature)
- `TracingObserver` — emits `tracing::event!()` spans (requires `observer-tracing` feature)
- `NoopObserver` — zero-overhead no-op (equivalent to no observer at all)

**Custom observer migration:**

```rust,ignore
use genetic_algorithms::observer::GaObserver;
use genetic_algorithms::ga::TerminationCause;
use genetic_algorithms::stats::GenerationStats;
use genetic_algorithms::traits::ChromosomeT;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

// Interior mutability via atomics (GaObserver uses &self, not &mut self)
struct CountingObserver {
    generation_count: AtomicUsize,
}

impl<U: ChromosomeT> GaObserver<U> for CountingObserver {
    fn on_generation_end(&self, _stats: &GenerationStats) {
        self.generation_count.fetch_add(1, Ordering::Relaxed);
    }
    fn on_run_end(&self, cause: TerminationCause, _all_stats: &[GenerationStats]) {
        println!("Finished ({:?}) after {} generations", cause,
                 self.generation_count.load(Ordering::Relaxed));
    }
}

let observer = Arc::new(CountingObserver {
    generation_count: AtomicUsize::new(0),
});
let mut ga = Ga::new()
    // ...
    .with_observer(observer)
    .build()
    .unwrap();
```

Full API reference: [docs.rs/genetic_algorithms — observer module](https://docs.rs/genetic_algorithms/latest/genetic_algorithms/observer/index.html)

---

## ChromosomeLength replaces genes_per_chromosome

**What changed:** The `genes_per_chromosome: usize` field on `LimitConfiguration` is
replaced by `chromosome_length: ChromosomeLength`. The builder method changes accordingly.

### Before

```rust,ignore
let ga = Ga::new()
    .with_genes_per_chromosome(8)
    // ...
    .build()
    .unwrap();
```

### After

```rust,ignore
use genetic_algorithms::ChromosomeLength;

let ga = Ga::new()
    .with_chromosome_length(ChromosomeLength::Fixed(8))
    // ...
    .build()
    .unwrap();
```

### Compiler error

```
error[E0599]: no method named `with_genes_per_chromosome` found for struct `Ga`
  --> src/main.rs:5:10
   |
5  |     .with_genes_per_chromosome(8)
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `Ga<_>`
   |
   = help: use `with_chromosome_length(ChromosomeLength::Fixed(8))` instead
```

`ChromosomeLength::Variable { min, max }` is for chromosomes whose length changes; see
[docs/chromosomes.md](docs/chromosomes.md).

---

## Flat stopping builders replace StoppingCriteria struct

**What changed:** The `StoppingCriteria` struct is removed. Its three fields become
direct flat builders on `Ga<U>`.

### Before

```rust,ignore
use genetic_algorithms::configuration::StoppingCriteria;

let ga = Ga::new()
    .with_stopping_criteria(StoppingCriteria {
        stagnation_generations: Some(50),
        convergence_threshold: Some(0.001),
        max_duration_secs: Some(60.0),
    })
    // ...
    .build()
    .unwrap();
```

### After

```rust,ignore
let ga = Ga::new()
    .with_stagnation_limit(50)
    .with_convergence_threshold(0.001)
    .with_max_duration_secs(60.0)
    // ...
    .build()
    .unwrap();
```

### Compiler error

```
error[E0432]: unresolved import `genetic_algorithms::configuration::StoppingCriteria`
  --> src/main.rs:1:5
   |
1  | use genetic_algorithms::configuration::StoppingCriteria;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `StoppingCriteria` in `genetic_algorithms::configuration`
```

Each builder is independent — set only the ones you need. Omitting a stopping criterion
means it is not enforced (same as passing `None` in the old struct).

---

## LimitConfiguration field removals

**What changed:** `LimitConfiguration.needs_unique_ids` and
`LimitConfiguration.alleles_can_be_repeated` are removed without replacement.
These flags existed to trigger uniqueness enforcement inside the built-in initializers, but the
enforcement was incomplete and did not propagate through crossover or mutation.

### Before

```rust,ignore
let ga = Ga::new()
    .with_needs_unique_ids(true)         // removed
    .with_alleles_can_be_repeated(false) // removed
    // ...
    .build()
    .unwrap();
```

### After

Remove the two builder calls. The initializers no longer enforce uniqueness.

**If you need permutation chromosomes** (TSP, scheduling, ordering problems),
use `UniqueChromosome<T>`, which rejects the operators that would break the permutation.

### Compiler error

```
error[E0559]: struct `LimitConfiguration` has no field named `needs_unique_ids`
  --> src/main.rs:5:10
   |
5  |     .with_needs_unique_ids(true)
   |      ^^^^^^^^^^^^^^^^^^^^^ method not found in `Ga<_>`
   |
   = help: the fields `needs_unique_ids` and `alleles_can_be_repeated` were removed in v3.0.0; remove these builder calls
```

**Fix:** Remove `.with_needs_unique_ids(...)` and `.with_alleles_can_be_repeated(...)` from your builder chain.

---

## GaConfiguration field access → accessor methods

**What changed:** `GaConfiguration` fields are now `pub(crate)`. External read access
uses sub-struct accessor methods.

### Before

```rust,ignore
let n = ga.configuration.limit_configuration.genes_per_chromosome;
let method = ga.configuration.selection_configuration.method;
```

### After

```rust,ignore
use genetic_algorithms::ChromosomeLength;

// Access the ChromosomeLength (replaces genes_per_chromosome)
let length = ga.configuration().limit().chromosome_length;
// or pattern-match:
if let ChromosomeLength::Fixed(n) = ga.configuration().limit().chromosome_length {
    println!("Fixed length: {n}");
}

let method = ga.configuration().selection().method;
```

### Compiler error

```
error[E0616]: field `limit_configuration` of struct `GaConfiguration` is private
  --> src/main.rs:5:37
   |
5  |     let n = ga.configuration.limit_configuration.genes_per_chromosome;
   |                              ^^^^^^^^^^^^^^^^^^^ private field
   |
   = help: use `ga.configuration().limit()` to access limit configuration
```

Available sub-struct accessors on `Ga::configuration() -> &GaConfiguration`:
- `.limit()` → `&LimitConfiguration`
- `.selection()` → `&SelectionConfiguration`
- `.crossover()` → `&CrossoverConfiguration`
- `.mutation()` → `&MutationConfiguration`
- `.survivor()` → `Survivor` (returns enum value, not reference)

---

## Logger setup (v2 auto-init → v3 explicit)

**What changed:** The library no longer installs `env_logger` automatically
during `Ga::run()`. In v2, the GA called `env_logger::Builder::from_default_env().try_init()` at
the start of every run — silently competing with the application's own logger installation and
dragging `env_logger` (and ~12 transitive crates) into every library consumer's dependency graph.
In v3, `env_logger` is a dev-dependency only; the library emits `log!()` events and the application
chooses the subscriber.

**Who is affected:** Any code that relied on the implicit `env_logger` initialization inside the GA
to receive log output. Also any code that called `.with_logs(LogLevel::Warn)` (or any other
`LogLevel` variant) on the builder.

### Before

```rust,ignore
use genetic_algorithms::configuration::LogLevel;
use genetic_algorithms::traits::ConfigurationT;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::chromosomes::Binary;

// No logger installed in main() — the GA installs env_logger automatically.
let mut ga = Ga::<Binary>::new()
    .with_logs(LogLevel::Warn)   // configures env_logger filter level
    // ...
    .build()
    .unwrap();

ga.run().unwrap(); // env_logger was installed here; RUST_LOG=warn output appeared
```

### After

```rust,ignore
use genetic_algorithms::traits::ConfigurationT;
use genetic_algorithms::ga::Ga;
use genetic_algorithms::chromosomes::Binary;

fn main() {
    env_logger::init(); // application installs its own subscriber — first statement in main()
    // or any other log subscriber: tracing-subscriber, simplelog, fern, etc.

    let mut ga = Ga::<Binary>::new()
        // .with_logs() is gone — control log verbosity via RUST_LOG or your subscriber's config
        // ...
        .build()
        .unwrap();

    ga.run().unwrap(); // the GA emits log!() events; env_logger above handles them
}
```

### Compiler error

```
error[E0432]: unresolved import `genetic_algorithms::configuration::LogLevel`
  --> src/main.rs:1:5
   |
1  | use genetic_algorithms::configuration::LogLevel;
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no `LogLevel` in `genetic_algorithms::configuration`
   |
error[E0599]: no method named `with_logs` found for struct `Ga`
  --> src/main.rs:9:10
   |
9  |     .with_logs(LogLevel::Warn)
   |      ^^^^^^^^^ method not found in `Ga<_>`
   |
   = help: `LogLevel` and `with_logs()` were removed in v3.0.0; install your log subscriber in `main()` instead
```

Control verbosity the idiomatic way: set `RUST_LOG=genetic_algorithms=warn cargo run`, or configure
your subscriber programmatically. The GA emits events on the `ga_events`, `population_events`,
and related log targets.


### Removed: `LogLevel` enum and `with_logs()` builder method

Both `configuration::LogLevel` and `ConfigurationT::with_logs()` are removed in v3.0.0. They
only existed to configure the now-removed auto-installer. Remove all calls to `.with_logs()`
and any `use ... LogLevel` imports from your code. Filter log verbosity via `RUST_LOG` or your
own subscriber configuration instead.

---

## DeGene → RealGene rename

**What changed:** The `DeGene` trait was hard-renamed to `RealGene` and relocated to
`src/traits/real_gene.rs`. The import path changes from `genetic_algorithms::traits::DeGene` to
`genetic_algorithms::traits::RealGene`. The trait interface is identical except for the name; two
new methods `bounds() -> Option<(f64, f64)>` gained a default `None` implementation and do not
require changes in existing impls.

**Who is affected:** Anyone who implemented `DeGene` on a custom gene type for use with `DeEngine`,
`CmaEngine`, `ScatterEngine`, or any other real-valued engine.

### Before

```rust,ignore
use genetic_algorithms::traits::DeGene;

impl DeGene for MyGene {
    fn real_value(&self) -> f64 { self.value }
    fn with_real_value(&self, v: f64) -> Self { MyGene { value: v } }
}
```

### After

```rust,ignore
use genetic_algorithms::traits::RealGene;

impl RealGene for MyGene {
    fn real_value(&self) -> f64 { self.value }
    fn with_real_value(&self, v: f64) -> Self { MyGene { value: v } }
    // bounds() is optional — default returns None
}
```

### Compiler error

```
error[E0412]: cannot find trait `DeGene` in module `genetic_algorithms::traits`
  --> src/main.rs:3:34
   |
3  | use genetic_algorithms::traits::DeGene;
   |                                 ^^^^^^ not found in `genetic_algorithms::traits`
   |
   = help: there is a trait with a similar name: `RealGene`
```

**Fix:** Global search-and-replace `DeGene` → `RealGene` in all `use` statements and `impl` blocks.

---

## SelectionOperator::select — new num_parents parameter

**What changed:** `SelectionOperator::select` gained a fourth parameter `num_parents: usize`
to support N-ary (multi-parent) crossover operators. The return type changed from `Vec<(usize, usize)>`
(pairs) to `Result<Vec<Vec<usize>>, GaError>` (groups of any size). Built-in selection strategies were updated
automatically. Custom implementors of `SelectionOperator` must update their method signature.

**Who is affected:** Anyone who wrote a custom `SelectionOperator` implementation.

### Before

```rust,ignore
impl SelectionOperator for MySelection {
    fn select<U: ChromosomeT + Sync + Send + 'static + Clone>(
        &self,
        chromosomes: &[U],
        number_of_couples: usize,
        number_of_threads: usize,
    ) -> Vec<(usize, usize)> {
        vec![(0, 1), (2, 3)]
    }
}
```

### After

```rust,ignore
impl SelectionOperator for MySelection {
    fn select<U>(
        &self,
        chromosomes: &[U],
        number_of_couples: usize,
        number_of_threads: usize,
        num_parents: usize,   // new — number of parents per group
    ) -> Result<Vec<Vec<usize>>, GaError> // pairs become groups
    where
        U: ChromosomeT + Sync + Send + 'static + Clone,
    {
        // For standard 2-parent crossover: return Ok(vec![vec![0, 1], vec![2, 3]])
        Ok(vec![vec![0, 1], vec![2, 3]])
    }
}
```

### Compiler error

```
error[E0050]: method `select` has 4 parameters but the declaration in trait `select` has 5
  --> src/my_selection.rs:5:5
   |
5  |     fn select<U>(&self, chromosomes: &[U], number_of_couples: usize, number_of_threads: usize) -> Vec<(usize, usize)>
   |         ^^^^^^ expected 5 parameters, found 4
```

**Fix:** Add `num_parents: usize` as the fourth parameter; change the return type to `Result<Vec<Vec<usize>>, GaError>`; wrap each pair `(a, b)` as `vec![a, b]`. For multi-parent operators, collect `num_parents` indices per group instead of two.

---

## Mutation enum variant parameter changes

**What changed:** Several `Mutation` variants were restructured
between v2 and v3. The most impactful change is the renaming of the permutation-insert variant.
In v2, `Mutation::Insertion` referred to the permutation-preserving operation (remove a gene, reinsert
elsewhere). In v3, this variant is renamed to `Mutation::PermutationInsert`, and a new `Mutation::Insertion`
is added for variable-length chromosome growth. Using the old `Mutation::Insertion` for permutation
moves will silently misbehave — `Mutation::Insertion` in v3 has a **different meaning**.

Numeric-parameter variants (`step`, `sigma`, `eta`, `b`, `scale`, `alpha`) moved from being passed via
`mutation_step`/`mutation_sigma` builder fields to being in a parameter struct inside each variant.

**Who is affected:** Anyone using `Mutation::Insertion` for permutation chromosomes, or anyone who
configured `Gaussian`, `Creep`, `Polynomial`, or `NonUniform` mutations with `.with_mutation_sigma()`
or `.with_mutation_step()`.

### Before

```rust,ignore
use genetic_algorithms::operations::Mutation;

// Permutation insertion in v2:
.with_mutation_method(Mutation::Insertion)

// Gaussian with sigma via separate builder:
.with_mutation_method(Mutation::Gaussian)
.with_mutation_sigma(0.5)

// Creep with step via separate builder:
.with_mutation_method(Mutation::Creep)
.with_mutation_step(0.01)
```

### After

```rust,ignore
use genetic_algorithms::operations::Mutation;

// Permutation insertion in v3 (renamed):
.with_mutation_method(Mutation::PermutationInsert)
// Mutation::Insertion now means: insert a new gene (variable-length chromosomes only)

// Gaussian with inline sigma:
.with_mutation_method(Mutation::Gaussian(GaussianParams { sigma: Some(0.5) }))

// Creep with inline step:
.with_mutation_method(Mutation::Creep(CreepParams { step: Some(0.01) }))
```

### Compiler error

```
error[E0599]: no variant or associated item named `Insertion` found for enum `Mutation` in the current scope
  --> src/main.rs:12:37
   |
12 |     .with_mutation_method(Mutation::Insertion)
   |                                     ^^^^^^^^^ variant not found in `Mutation` (for permutation use; `Insertion` now means variable-length growth)
   |
   = help: there is a variant with a similar name: `PermutationInsert`

error[E0308]: mismatched types
  --> src/main.rs:14:37
   |
14 |     .with_mutation_method(Mutation::Creep)
   |                                     ^^^^^ help: use `Mutation::Creep(CreepParams { step: None })`
```

**Fix table:**

| v2 code | v3 replacement |
|---------|---------------|
| `Mutation::Insertion` (permutation move) | `Mutation::PermutationInsert` |
| `Mutation::Gaussian` + `.with_mutation_sigma(x)` | `Mutation::Gaussian(GaussianParams { sigma: Some(x) })` |
| `Mutation::Creep` + `.with_mutation_step(x)` | `Mutation::Creep(CreepParams { step: Some(x) })` |
| `Mutation::Polynomial` + eta via config | `Mutation::Polynomial(PolynomialParams { eta: Some(x) })` |
| `Mutation::NonUniform` + b via config | `Mutation::NonUniform(NonUniformParams { b: Some(x) })` |
| `.with_mutation_step(x)` (standalone) | Remove — inline in variant |
| `.with_mutation_sigma(x)` (standalone) | Remove — inline in variant |

---

## parallel feature — rayon is now optional

**What changed:** A new `parallel` feature flag (default-on) gates the `rayon` dependency.
Users who previously had `rayon` as a mandatory transitive dependency can now opt out and shed `rayon`
and `crossbeam` for embedded / wasm-only / ultra-lean builds. The default `cargo add genetic_algorithms`
experience is unchanged — `parallel` and `logging` are both default-on.

**Who is affected:** Users targeting `wasm32-unknown-unknown` or embedded environments who want to drop
the rayon transitive deps. Standard native users: no action required.

### Opting out

Disable both `default-features` and re-enable only the features you want:

```toml
[dependencies]
genetic_algorithms = { version = "3", default-features = false, features = ["logging"] }
```

When the `parallel` feature is disabled, every `par_iter()` / `par_chunks*()` call-site in the library
is replaced at compile time by a sequential `iter()` / `chunks*()` fallback. The canonical gate pattern
(also enforced for `wasm32`) is:

```rust,ignore
#[cfg(all(not(target_arch = "wasm32"), feature = "parallel"))]
let results: Vec<_> = items.par_iter().map(|x| process(x)).collect();
#[cfg(any(target_arch = "wasm32", not(feature = "parallel")))]
let results: Vec<_> = items.iter().map(|x| process(x)).collect();
```


---

## logging feature — log crate is now optional

**What changed:** A new `logging` feature flag (default-on) gates the `log` crate dependency.
Users who do not want any logging machinery — and want to shed the `log` crate from their transitive dep
graph entirely — can disable it. This is distinct from the `## Logger setup (v2 auto-init → v3 explicit)`
section above, which covers the related removal of the implicit `env_logger::init()` call inside `Ga::run()`.

**Who is affected:** Users targeting `wasm32-unknown-unknown` or embedded environments who want to drop
the `log` crate. Standard users: no action required.

### Opting out

Disable both `default-features` and re-enable only the features you want:

```toml
[dependencies]
genetic_algorithms = { version = "3", default-features = false, features = ["parallel"] }
```

When the `logging` feature is disabled, every internal `crate::log_info!`, `crate::log_debug!`,
`crate::log_trace!`, `crate::log_warn!`, `crate::log_error!` macro expands to `()` instead of `::log::*`
— the library emits no log events and the `log` crate is dropped from the transitive dep graph.
`LogObserver` is also unavailable in this configuration (it depends on the `log` crate); construct your
own `GaObserver<U>` implementor if you need event hooks without the `log` crate.


---

## on_local_search observer hook (3.1.0)

**What changed:** The `GaObserver` trait has a new `on_local_search(&LocalSearchStats)` method with a default no-op implementation. Existing custom observers compile without changes.

**Optional:** To receive local search events, implement the hook in your custom observer:

```rust,ignore
impl<U: ChromosomeT> GaObserver<U> for MyObserver {
    // ... existing hooks ...
    
    fn on_local_search(&self, stats: &LocalSearchStats) {
        println!("Local search: applied={}, improved={}, best_delta={}",
            stats.applied, stats.improved, stats.best_delta);
    }
}
```

The hook fires **only when at least one candidate was processed** (`applied > 0`), and fires **before** `on_generation_end`.

---

# Upgrading from v3.1 to v3.2.0

## Minimum supported Rust version is 1.95

The MSRV moves from 1.81.0 to 1.95 (GitHub #299). On an older toolchain, either update Rust or stay
on the 3.1.x series:

```toml
[dependencies]
genetic_algorithms = "~3.1"
```

## `serde` no longer pulls in `serde_stacker`

The public API is unchanged. If your code uses `serde_stacker` to serialize very deep GP trees, add
it to your own dependencies:

```toml
[dependencies]
genetic_algorithms = { version = "3.2.0", features = ["serde"] }
serde_stacker = "0.1"
```

## Constrained runs give different results

**Who is affected:** runs that set constraint functions with `with_constraint_fns`. Runs without constraint functions give the same results as in 3.1.0. No code change is needed: the same builder calls compile and run.

What changes (GitHub #297):

- **Feasibility rules.** With `ConstraintHandling::FeasibilityRules`, the rules now rank the whole population in every generation, not only the initial one. Infeasible individuals rank below feasible ones throughout the run, and this also holds when maximising. A feasible individual always replaces an infeasible best, and only a feasible individual can reach the fitness target.
- **Adaptive penalty.** `PenaltyStrategy::Adaptive` now moves its coefficient during the run. An infeasible best raises it by 10 % after a window of `window_size` generations, and a feasible best lowers it by 10 % after such a window. This is the reverse of what the 3.1 documentation said. Before, the coefficient never moved. Because everyone is priced again when it moves, the reported best fitness may change at a window boundary although the solution is the same.
- **Baldwinian local search with the Adaptive penalty.** The fitness learned by an individual is now the raw objective of the refined solution plus the penalty of the individual's own DNA, not the penalised fitness of the refined DNA. An infeasible individual next to a feasible solution stays penalised. Lamarckian mode, the other penalty strategies and runs with the feasibility rules store the same value as before.
- **Lexicase.** In `run_lexicase()`, parents used to lose their penalty after selection and are now priced in every generation.
- **Resume and a second `run()`.** With constraint functions set, whatever the penalty strategy, the loaded individuals and the best so far are evaluated once and scored once with the settings of the current run. This costs one fitness evaluation per individual plus one, and it is what makes it safe to add constraints to a checkpoint of an unconstrained run. The Adaptive coefficient restarts at `initial_coefficient` on a resume.

What to check after upgrading:

- Saved reference results of constrained runs with a fixed seed: they will differ.
- Code that reads the fitness of infeasible individuals. With the feasibility rules, that fitness is computed from the worst feasible fitness and the violation, not from the objective.
- A fitness target used together with the feasibility rules. An infeasible individual can no longer end the run.
- An `initial_coefficient` that you tuned for the old constant behaviour of the Adaptive penalty. It is now only the starting value.

See [docs/constraints.md](docs/constraints.md) for the rules, the window behaviour and the limits.

## `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` now apply `max_duration_secs`

**Who is affected:**

- `IslandGa` runs whose first island configuration sets `max_duration_secs`, for example with `GaConfiguration::with_max_duration_secs`. Limits set on island configurations after the first one are still ignored.
- `Nsga2Ga` and `IslandNsga2Ga` runs whose `ga_config` (the `GaConfiguration` passed to `new`) sets `max_duration_secs`, for example a configuration shared with a `Ga` run.

Until now these three engines ignored that setting. Now the run stops at the first generation boundary after the limit and reports `TerminationCause::TimeLimitReached`. The clock starts once the initial population has been evaluated, as in `Ga`. The check is skipped on wasm32. No code change is needed, but `run()` gives no sign that a run was cut short: it still returns `Ok`, and on the NSGA-II engines the front can simply be less converged.

**How to see it:** call `run_with_callback` instead of `run()`, with or without a callback. On `Nsga2Ga` and `IslandNsga2Ga` it returns a `RunOutcome` whose `termination_cause()` is `TimeLimitReached` and whose `generations_evolved()` is below `max_generations`; `into_front()` gives the front `run()` would have returned. On `IslandGa`, read `termination_cause()` and `generations_evolved()` after either method. An observer gets the same two values through `on_island_run_terminated` (`IslandGa`) or `on_nsga2_run_terminated` (`Nsga2Ga`); `IslandNsga2Ga` has no observer.

**To keep the old behaviour,** remove the setting from the configuration you pass to the engine (for a configuration shared with a `Ga` run, give the engine its own copy without it) or raise it above the run time you expect.

**New and opt-in, no change needed:**

- `run_with_callback(callback, generations_to_callback)` on `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga`. It stops a run early when the callback returns `ControlFlow::Break(())`.
- `with_max_duration_secs` on `Nsga2Ga` and `IslandNsga2Ga`. The default is no limit.
- `IslandGa::generations_evolved()` and `IslandGa::termination_cause()`, and `multi_objective::RunOutcome`, which `run_with_callback` returns on the two NSGA-II engines.
- The observer hooks `on_island_run_terminated` and `on_nsga2_run_terminated`. They have default bodies, so existing observer implementations compile unchanged.

**Unchanged:** every `run()` signature, and the seeded results of runs that set no time limit and use no callback.

What to check after upgrading:

- `IslandGa` runs that set `max_duration_secs` on an island configuration. They can now end earlier than before.
- `Nsga2Ga` and `IslandNsga2Ga` runs whose `GaConfiguration` sets `max_duration_secs`, for example a configuration shared with a `Ga` run. They can now end earlier than before and return a less converged front.

See the Run control sections of [docs/engines.md](docs/engines.md) for the details.

## Seeded `Ga` runs give new numbers, now at any thread count

**Who is affected:** runs of `Ga` (`run()` and `run_lexicase()`) that set `with_rng_seed`, and seeded runs of `IslandGa` and `GpGa` that use a survivor operator that sorts. Unseeded runs behave as before.

What changes (GitHub #300):

- **A seeded `Ga` run no longer depends on the thread count.** The random numbers of a run come from streams keyed by the seed, the generation, the stage of the generation and the index of the individual or couple. It does not matter which worker handles an item or how many workers there are, and it holds with and without the `parallel` feature. In 3.1 a seeded run was reproducible only on a one-thread pool.
- **The numbers change once.** The streams are new, so a seeded run gives a different result from 3.1. A result saved with 3.1 cannot be reproduced with 3.2. From 3.2 on, the same seed gives the same result at any thread count.
- **Stable survivor sorts.** `Fitness`, `Age`, `MuPlusLambda` and `MuCommaLambda` sort stably, so ties no longer depend on the build. This can also change seeded `GpGa` output, even though that engine does not get the new guarantee. `IslandGa` is covered in the next section.
- **Adaptive operator selection (AOS)** chooses operators and records rewards in couple order. A seeded AOS run follows a different path from 3.1.
- **`EdgeRecombination`** breaks ties by the smallest gene id, so its children differ from 3.1 for the same parents.
- **The platform.** `SmallRng` is a different algorithm on 32-bit targets, so the same seed gives different numbers on wasm32 and on a 64-bit host. Compare seeded results on the same kind of host.

**What keeps working:** `rng::set_seed`, `rng::make_rng` and `rng::make_rng_stream` keep their signatures and give the same values to code that calls them directly. Callbacks and observers keep drawing from the global seed. `with_threads` still does not change the thread count.

**How to get a reproducible run:** call `with_rng_seed` and choose the thread count with the rayon pool, whichever way you like: the global pool, a dedicated `rayon::ThreadPool` with `install`, or the `RAYON_NUM_THREADS` environment variable. The result is the same for every choice.

**The remaining gap:** a fitness function, repair, batch evaluator, local search or custom operator that starts its own rayon work is not covered, even if it draws from `rng::make_rng()` only afterwards while other `make_rng()` work shares the pool. Draws inside that work come from threads the engine does not control, and other `make_rng()` work that shares the pool can draw from the stream of the item while the closure waits, so the result can still depend on scheduling. "Limits of the guarantee" in the RNG section of [docs/configuration.md](docs/configuration.md#rng-seed-reproducibility) gives the reason and the workaround for each case. The safe choice for both is to keep such work sequential, or to derive the random numbers from the individual (for example with `rng::make_rng_stream`).

What to check after upgrading:

- Saved reference results of seeded `Ga` runs, and tests that compare a seeded result with a stored value: capture the values again once.
- Seeded `IslandGa` and `GpGa` results, and runs that use adaptive operator selection or `EdgeRecombination`.
- Code that relied on a one-thread pool to make a seeded run reproducible. It still works, and you can remove the pool.
- Fitness functions or operators of your own that start rayon work, even if they draw random numbers only after it (that case needs other `make_rng()` work in the same pool).

## Seeded `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` runs give new numbers, now at any thread count

**Who is affected:** runs of these three engines that set `with_rng_seed`, and runs of `IslandGa` or `IslandNsga2Ga` that relied on `rng::set_seed` to seed the initial populations. No code change is needed to compile.

What changes (GitHub #300):

- **A seeded run no longer depends on the thread count.** It holds for any rayon thread count, any per-island `number_of_threads`, and with and without the `parallel` feature.
- **The streams are keyed by the work, not by the worker.** `IslandGa` uses the island index for each island's initial population and generations, and the generation plus source island for migration. `Nsga2Ga` uses the generation for the offspring and the individual index for evaluation. `IslandNsga2Ga` uses the island index for each island's initial population and generations, plus the individual index when the initial population is evaluated. Islands with the same configuration still evolve differently.
- **The seed of `IslandGa` comes from island 0.** It is the `rng_seed` of `config_for_island(0)`. The seeds of the other island configurations are ignored, and with no seed on island 0 the run is unseeded even when another island sets one.
- **The numbers change once.** A seeded run gives a different result from 3.1, and a result saved with 3.1 cannot be reproduced with 3.2. A problem that always ends at its optimum can still give the same final result.
- **The seed is applied before the initial populations.** `IslandGa` and `IslandNsga2Ga` built them first in 3.1, so the configured seed did not cover them, and a seed set with `rng::set_seed` before `run()` did. Now only the configured seed counts.
- **Direct callers of `IslandGa::initialize()`.** On a configuration without `with_rng_seed` on island 0, `IslandGa::initialize()` now draws from entropy, even after `rng::set_seed`, because the initial populations come from the run's streams.
- **The platform.** wasm32 and a 64-bit host give different numbers for the same seed.

**What keeps working:** `rng::set_seed`, `rng::make_rng` and `rng::make_rng_stream` keep their signatures and give the same values to code that calls them directly. Callbacks and observers keep drawing from the global seed. Unseeded runs behave as before, apart from the initial populations described above.

What to check after upgrading:

- Saved reference results of seeded runs of these engines: capture the values again once.
- Code that called `rng::set_seed` to make an `IslandGa` or `IslandNsga2Ga` run repeatable: call `with_rng_seed` instead (on island 0 for `IslandGa`).
- Heterogeneous `IslandGa` configurations that set `rng_seed` on an island other than island 0 only: move the seed to island 0.
- Fitness functions or operators of your own that start rayon work, even if they draw random numbers only after it (that case needs other `make_rng()` work in the same pool). This is still not covered.

## `FixedFitness` runs prefer the fitness closest to the target

In 3.1 parts of a `ProblemSolving::FixedFitness` run took the highest or the lowest fitness as the best. Now every comparison that ranks results uses the distance to `with_fitness_target`, so the best individual can be a different one and seeded results change. If your target is the maximum possible fitness, as in OneMax, the closest is also the highest.

What to check after upgrading:

- Code that calls `Population::fitness_calculation` or `Population::decide_best_chromosome` with `FixedFitness`: they receive no target and now prefer the lowest fitness, not the highest.
- Tests of your own local search operators with `FixedFitness`: pass the target with `LocalSearchContext::with_fitness_target`.

## Minimising runs select better parents

In 3.1 parent selection preferred the higher fitness whatever the `ProblemSolving`. Now it follows the problem, so every `Minimization` and `FixedFitness` run of `Ga`, `IslandGa`, `GpGa` and `CellularEngine` changes. This change does not touch `Maximization` runs, unless they use an age-based survivor, share negative fitness, or combine `with_adaptive_ga` with niching or an extension.

Such runs converge faster. The old behaviour also kept more diversity by accident, so a run with small mutation steps can now stop in a local optimum. In our tests with the 5-dimensional Rastrigin function and 60 seeds, the default Gaussian `sigma` of 0.1 found the optimum with 10 seeds (41 before), and a `sigma` of 0.5 with all 60.

What to check after upgrading:

- Runs that converge too early: use larger mutation steps, a higher mutation probability or a larger population.
- Workarounds that turned a cost into a fitness to maximise, such as `-cost` or `1 / cost`: they keep working and are no longer needed.
- Runs with `Survivor::Age`, `Survivor::MuCommaLambda` or `Survivor::DeterministicCrowding`: they now evolve as documented, also with `Maximization`. With `MuCommaLambda` the best individual can get lost between generations; use `with_elitism` to keep it.
- Code that reads `age()`: it is the number of generations since birth, no longer the generation of birth.
- `IslandGa` runs without `with_number_of_couples`: they used to do nothing and now evolve.

## Niching, crowding and deduplication compare gene values

In 3.1 niching, `Survivor::DeterministicCrowding`, `Extension::MassDeduplication` and `HallOfFame` compared solutions by gene id only, so different `Range` or `Binary` solutions counted as the same one. Now they compare the values.

What to check after upgrading:

- `sigma_share` of niching runs with numeric genes: it is the Euclidean distance between two solutions, in the units of your alleles. A value tuned with 3.1 has no meaning now.
- A `HallOfFame` with numeric genes: it now fills up with solutions that differ in one gene only. `DistanceMetric::Genotypic { min_distance: 0.5 }`, for example, rejects a solution that shares more than half of its genes with an archived one, and `DistanceMetric::Fitness { min_distance }` one with nearly the same fitness.
- A `HallOfFame` in a minimising run: it now holds the lowest fitness, first, not the highest.

## `IbeaGa` results change

In 3.1 `IbeaGa` discarded all its offspring and returned the best part of the initial population. It now evolves, so its fronts are different and its runs do real work in every generation.

## `MoeaDGa` and `SmsEmoaGa` results change

- Runs with `ObjectiveDirection::Maximize` now move towards the optimum. If you changed the sign of an objective to avoid the error, you can keep it that way.
- Seeded `MoeaDGa` runs give a different front, also when minimising, because an offspring is compared with the weights of the neighbour it may replace.
- `SmsEmoaGa` runs that stopped with `InvalidIndicatorConfiguration` when an offspring was worse than the reference point now continue.

## `UniqueChromosome` accepts other operators

`Ga::build()` now accepts `Crossover::Cycle` and `Mutation::PermutationInsert` with `UniqueChromosome`, and rejects `Mutation::Insertion`, which adds a gene and breaks the permutation. If you used `Mutation::Insertion`, change it to `Mutation::PermutationInsert`.

## `IslandGa`, `Nsga2Ga` and `IslandNsga2Ga` check the operators of permutation chromosomes

**Who is affected:** runs of `IslandGa`, `Nsga2Ga` or `IslandNsga2Ga` with a `UniqueChromosome` (or a custom permutation type that opts in, see below) that set a crossover or a mutation which the type rejects, or that never set a crossover. No code change is needed to compile.

What changes (GitHub #308):

- **The three engines return an error for operators that do not suit the chromosome.** `build()`, `validate()` and `run()` return `GaError::ConfigurationError` with the text that `Ga::build()` gives, also when you skip `build()`. `IslandGa` checks every entry of `ga_configs`, also those beyond `num_islands`, and the message ends with `(config index N)`. In 3.1 these engines accepted any operator, and a run with `Crossover::Uniform` or `Mutation::Insertion` on a `UniqueChromosome` could finish with individuals that repeat or lose genes.
- **The default crossover is `Uniform`, which `UniqueChromosome` rejects, so a permutation run on these engines that never set a crossover now returns an error.** The default mutation, `Swap`, is valid for both permutation types, so a run that set neither operator only has to choose a crossover.
- **On the NSGA-II engines the change is smaller than it looks.** A run of the built-in `UniqueChromosome` on `Nsga2Ga` or `IslandNsga2Ga` already ended with an error after initialization, because that type gives no objective values. There, `build()` and `validate()` are what change: they fail earlier. A custom type is affected only once it overrides `check_operators`. The runs that used to finish with corrupt individuals are `IslandGa` runs with `UniqueChromosome`.
- **Seeded results of valid runs do not change.** The check adds no random draws.

The operators that the built-in permutation types accept:

| Type | Crossovers | Mutations |
|------|------------|-----------|
| `UniqueChromosome` | `Pmx`, `Order`, `Cycle`, `EdgeRecombination`, `Clone`, `Rejuvenate` | `Swap`, `Inversion`, `Scramble`, `PermutationInsert` |
| `MultiUniqueChromosome` | `MultiGroupPmx`, `MultiGroupOx`, `Clone`, `Rejuvenate` | `Swap`, `Inversion` |

Of the engines only `Ga` supports `MultiUniqueChromosome`, with a template that gives it its groups; see [`MultiUniqueChromosome` runs in `Ga`](#multiuniquechromosome-runs-in-ga). `Insertion` is not valid for it any more.

**What to choose for `UniqueChromosome`:** call `with_crossover_method(Crossover::Order)` or `with_crossover_method(Crossover::Pmx)`, and keep `Swap`, or pick `Inversion`, `Scramble` or `PermutationInsert`, for the mutation. `Mutation::Insertion` adds a gene and breaks the permutation, so use `Mutation::PermutationInsert`.

**Custom chromosomes compile unchanged.** The check goes through a new method with a default body, `LinearChromosome::check_operators`, which accepts everything. No engine asks for an `OperatorCompat` bound. The limit: a custom permutation type that implements only `OperatorCompat` is checked by `Ga::build()`, but not by these three engines, until it also overrides `check_operators`:

```rust,ignore
use genetic_algorithms::validators::generic_validator::operator_compat_check;

impl LinearChromosome for MyPermutation {
    // dna, dna_mut, set_dna and set_fitness_fn as before

    fn check_operators(configuration: &GaConfiguration) -> Result<(), GaError> {
        operator_compat_check::<Self>(configuration)
    }
}
```

The other multi-objective engines (NSGA-III, MOEA/D, SPEA2, SMS-EMOA and IBEA) do not check operators yet.

What to check after upgrading:

- Permutation runs on `IslandGa`, `Nsga2Ga` or `IslandNsga2Ga` that never called `with_crossover_method`: set `Crossover::Order` or `Crossover::Pmx`.
- Runs that used `Mutation::Insertion` or another mutation that is not in the table: choose one from the table.
- Custom permutation types that implement `OperatorCompat`: add the `check_operators` override above if you want these engines to check them too.

## Runs with an operator portfolio give other results

**Who is affected:** `Ga` runs with `with_crossover_portfolio` or `with_mutation_portfolio`, unless they choose the bandit (`AosStrategy::MultiArmedBandit`). A portfolio that sets no strategy uses Probability Matching, so it is affected too. Runs without a portfolio are not. No code change is needed to compile.

What changes (GitHub #306):

- **`learning_rate` and `c` now do what their names say.** In 3.1 and in the earlier builds of 3.2 both were ignored: the Probability Matching step was `alpha` and the Adaptive Pursuit step was `beta`. Now the Probability Matching step is `alpha * learning_rate` and the Adaptive Pursuit step is `min(beta * c, 1.0)`.
- **The default steps move.** `AosStrategy::pm_default()` (alpha 0.8, learning_rate 0.3) goes from a step of 0.8 to 0.24. `AosStrategy::ap_default()` (beta 0.5, c 1.5) goes from 0.5 to 0.75. The change shows once the exploration phase (half the reward window) is over, so seeded and unseeded runs choose other operators from then on.
- **A resumed checkpoint** uses the new step with the parameters it saved.

To get the old results back, set the factor to 1.0:

```rust,ignore
use genetic_algorithms::aos::AosStrategy;

// The old pm_default() run
.with_aos_strategy(AosStrategy::ProbabilityMatching { alpha: 0.8, learning_rate: 1.0 })
// The old ap_default() run
.with_aos_strategy(AosStrategy::AdaptivePursuit { beta: 0.5, c: 1.0 })
```

For a portfolio that never set a strategy, the first line gives the old run. The parameters are described in [docs/aos.md](docs/aos.md).

## Roulette selection works with a negative fitness

**Who is affected:** maximising runs with `Selection::RouletteWheel` or `Selection::StochasticUniversalSampling` and at least one negative fitness, and code that calls `roulette_wheel_selection` or `stochastic_universal_sampling` directly. Runs whose fitness is never negative are not affected, and neither are `Minimization` and `FixedFitness` runs.

What changes (GitHub #306):

- **When a fitness is negative, or the total of the fitness values is not positive, the two selections weigh an individual by its distance to the worst one.** Before, a `Maximization` run whose fitness values were all 0 or less got no parents and evaluated only its initial population, with no error. Now it makes offspring.
- **A population with some negative values and a positive total chooses other parents,** so its seeded results change. Populations without negative values keep their results.
- **Direct calls** return groups for any fitness without NaN, and an infinite total no longer panics.

A user who shifted the fitness to be positive can keep doing it. Nothing else has to change.

## `MultiUniqueChromosome` runs in `Ga`

**Who is affected:** code that uses `MultiUniqueChromosome` in `Ga`, and configurations that set `Mutation::Insertion` for it. Other engines are not affected: they do not support the type.

What changes (GitHub #306):

- **Give `Ga` a template with `with_chromosome_template`.** The engine clones it for every individual it creates, so every individual keeps the groups of the template:

  ```rust,ignore
  let template = MultiUniqueChromosome::<i32>::new(vec![first.clone(), second.clone()]);

  let mut ga = Ga::new()
      .with_chromosome_template(template)
      .with_initialization_fn(move |_n, _| {
          let mut dna = unique_random_initialization(&first);
          dna.extend(unique_random_initialization(&second));
          dna
      })
      // fitness, selection, MultiGroupOx, Mutation::Swap, ...
      .build()?;
  ```

  The initialization function returns the whole DNA of one individual: one permutation per group, one after the other. A DNA that does not have as many genes as the groups cover is a `ConfigurationError`. Without the template `MultiGroupPmx` and `MultiGroupOx` return a `ConfigurationError` that names `with_chromosome_template`; `Clone` and `Rejuvenate` give no error, and the individuals then have no groups.
- **`Mutation::Insertion` is now an error.** An insertion adds a gene and breaks the groups, so `Ga::build()` returns a `ConfigurationError` that names it. Use `Mutation::Swap` or `Mutation::Inversion`, which stay inside one group.
- **Recommended crossover: `MultiGroupOx`.** The children of `MultiGroupPmx` equal their parents, because its cut covers the whole group; only `MultiGroupOx` mixes them.
- **Seeded results of everything else do not change.** `Swap` and `Inversion` on a chromosome without groups draw as before, and a run without a template creates its individuals as before.

The full example is in [docs/chromosomes.md](docs/chromosomes.md#multiuniquechromosome-in-ga).

## `MultiCaseFitness` and `GroupAware` are deprecated

`traits::MultiCaseFitness` and `traits::GroupAware` are deprecated since 3.2.0. No engine or operator uses them, so nothing in a run depends on them. Both stay in the public API until the next major release.

- Replace `MultiCaseFitness` by `VectorFitness`, which is what the lexicase selections read.
- Replace `GroupAware` by `LinearChromosome::group_ranges()`, which the multi-group crossovers and mutations call.

The compiler warns where your code names either trait. A build that denies warnings has to move to the replacement, or allow the lint with `#[allow(deprecated)]`.
