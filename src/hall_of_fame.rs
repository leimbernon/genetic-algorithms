//! Hall of Fame — bounded archive of best solutions across a GA run.
//!
//! Provides a bounded archive of top-N unique solutions across a GA run,
//! with optional minimum-distance diversity filtering (fitness-space or
//! genotypic).
//!
//! The archive is implemented as an ordered `Vec<Entry<U>>` sorted by
//! fitness, best first. `Ga` ranks the entries in the direction of its
//! `ProblemSolving`; an archive used on its own prefers the higher fitness. Insertion uses binary search for
//! O(log n) position finding with O(n) shift -- acceptable for the
//! typical archive sizes (10-100 entries).
//!
//! # Key items
//!
//! | Item | Description |
//! |------|-------------|
//! | [`HallOfFame<U>`] | The archive container, generic over chromosome type |
//! | [`HallOfFameConfig`] | Builder for Hall of Fame capacity and diversity settings |
//! | [`DistanceMetric`] | Enum: Fitness-space or genotypic distance for diversity filtering |
//!
//! # When to use
//! Enable the Hall of Fame when you need to track solution quality over time
//! or prevent loss of elite solutions during the GA run. Attach it to the
//! engine builder via `with_hall_of_fame()`.

use crate::configuration::{Goal, ProblemSolving};
use crate::niching::genotype::differing_genes;
use crate::traits::{GeneT, LinearChromosome};

/// Distance metric for diversity filtering in the Hall of Fame.
///
/// Determines how "closeness" between two archived solutions is measured.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::hall_of_fame::DistanceMetric;
///
/// let m = DistanceMetric::Genotypic { min_distance: 0.2 };
/// assert_eq!(m, DistanceMetric::Genotypic { min_distance: 0.2 });
/// let default = DistanceMetric::default();
/// assert_eq!(default, DistanceMetric::Fitness { min_distance: 0.0 });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum DistanceMetric {
    /// Euclidean distance in fitness space.
    ///
    /// For single-objective (default), this is `|f1 - f2|`.
    /// Chromosomes whose fitness is closer than `min_distance` to an
    /// existing entry are rejected.
    Fitness {
        /// Minimum allowed distance between two entries in fitness space.
        min_distance: f64,
    },
    /// Genotypic distance: fraction of differing gene positions (by id, and by value for
    /// `Range` and `Binary` genes).
    ///
    /// Chromosomes whose DNA is closer than `min_distance` to an existing
    /// entry are rejected. Range: [0, 1].
    Genotypic {
        /// Minimum allowed genotypic distance (fraction of differing positions).
        min_distance: f64,
    },
}

impl Default for DistanceMetric {
    fn default() -> Self {
        // D-02: Default metric is Fitness-space
        // A value of 0.0 means no diversity filtering (pure top-N by fitness)
        DistanceMetric::Fitness { min_distance: 0.0 }
    }
}

/// Configuration for the Hall of Fame.
///
/// Controls the archive capacity and diversity filtering behavior.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::hall_of_fame::{HallOfFameConfig, DistanceMetric};
///
/// let config = HallOfFameConfig { capacity: 10, distance_metric: DistanceMetric::default() };
/// assert_eq!(config.capacity, 10);
/// ```
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HallOfFameConfig {
    /// Maximum number of archived solutions.
    pub capacity: usize,
    /// Distance metric for diversity filtering.
    ///
    /// Default: `Fitness { min_distance: 0.0 }` (no diversity filtering).
    pub distance_metric: DistanceMetric,
}

impl Default for HallOfFameConfig {
    fn default() -> Self {
        HallOfFameConfig {
            capacity: 100,
            distance_metric: DistanceMetric::default(),
        }
    }
}

/// A single archived entry in the Hall of Fame.
///
/// Stores the chromosome along with metadata about when and with what
/// fitness it was added.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::hall_of_fame::Entry;
/// use genetic_algorithms::chromosomes::Binary;
///
/// let entry = Entry { chromosome: Binary::new(), generation_added: 5, fitness_at_addition: 0.9 };
/// assert_eq!(entry.generation_added, 5);
/// assert_eq!(entry.fitness_at_addition, 0.9);
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Entry<U: LinearChromosome> {
    /// The archived chromosome (clone of the original).
    pub chromosome: U,
    /// Generation number when this solution was added.
    pub generation_added: u64,
    /// Fitness value at the time of addition.
    pub fitness_at_addition: f64,
}

/// Bounded archive of top-N unique solutions across the entire GA run.
///
/// Entries are stored best first. In a `Ga` the best fitness follows its `ProblemSolving`; in an
/// archive created with [`HallOfFame::new`] it is the highest.
/// When the archive is full and a new solution qualifies, the worst
/// entry is evicted (D-04).
///
/// # Type parameters
///
/// * `U` -- The chromosome type, must implement [`LinearChromosome`].
///
/// # Examples
///
/// ```rust,no_run
/// use genetic_algorithms::hall_of_fame::{HallOfFame, HallOfFameConfig};
/// use genetic_algorithms::chromosomes::Binary;
///
/// let config = HallOfFameConfig { capacity: 5, ..Default::default() };
/// let _hof = HallOfFame::<Binary>::new(config);
/// ```
#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HallOfFame<U: LinearChromosome> {
    /// Entries sorted by fitness, best first.
    entries: Vec<Entry<U>>,
    /// Maximum number of entries.
    capacity: usize,
    /// Distance metric for diversity filtering.
    distance_metric: DistanceMetric,
    /// Which fitness is better.
    #[cfg_attr(feature = "serde", serde(default = "higher_is_better"))]
    pub(crate) goal: Goal,
}

fn higher_is_better() -> Goal {
    ProblemSolving::Maximization.into()
}

impl<U: LinearChromosome> HallOfFame<U> {
    /// Creates a new Hall of Fame with the given configuration.
    pub fn new(config: HallOfFameConfig) -> Self {
        HallOfFame {
            entries: Vec::new(),
            capacity: config.capacity,
            distance_metric: config.distance_metric,
            goal: higher_is_better(),
        }
    }

    /// Attempts to insert a chromosome into the Hall of Fame.
    ///
    /// A chromosome is admitted if:
    /// 1. It does not have NaN fitness (T-41-01)
    /// 2. The archive is not full, or its fitness is at least as good as the worst entry
    /// 3. Its DNA is not already in the archive (genotypic uniqueness, D-07)
    /// 4. It is not closer than `min_distance` to any entry, by the configured
    ///    [`DistanceMetric`]. The entry already there stays, even if the new one is better
    ///
    /// Returns `true` if the chromosome was admitted.
    pub fn try_insert(&mut self, chromosome: &U, generation: u64) -> bool {
        let fitness = chromosome.fitness();
        let dna = chromosome.dna();

        // Skip NaN fitness (T-41-01)
        if fitness.is_nan() {
            crate::log_debug!("Skipping chromosome with NaN fitness");
            return false;
        }

        // Capacity zero: never admit any chromosome
        if self.capacity == 0 {
            return false;
        }

        // Check 1: Fitness threshold (D-06)
        // An admission is only possible if the archive is not full, or the
        // new chromosome's fitness is at least as good as the worst entry.
        let meets_threshold = if self.entries.len() < self.capacity {
            true
        } else {
            // Archive is full -- must beat or match the worst (last) entry's fitness.
            self.matches_the_worst(fitness)
        };
        if !meets_threshold {
            return false;
        }

        // Check 2: Genotypic uniqueness (D-07)
        // Linear scan over entries comparing the ids and values of the genes.
        if self
            .entries
            .iter()
            .any(|e| differing_genes(dna, e.chromosome.dna()) == 0)
        {
            return false; // DNA already in archive
        }

        // Check 3: Distance filter (D-01, D-03)
        let too_close = |entry: &Entry<U>| match self.distance_metric {
            DistanceMetric::Fitness { min_distance } => {
                (fitness - entry.fitness_at_addition).abs() < min_distance
            }
            DistanceMetric::Genotypic { min_distance } => {
                let existing_dna = entry.chromosome.dna();
                let genes = dna.len().max(existing_dna.len()).max(1);
                (differing_genes(dna, existing_dna) as f64 / genes as f64) < min_distance
            }
        };
        if self.entries.iter().any(too_close) {
            return false;
        }

        // Insert at correct sorted position (best first).
        let pos = self
            .entries
            .binary_search_by(|e| self.goal.rank(e.fitness_at_addition, fitness))
            .unwrap_or_else(|e| e);

        self.entries.insert(
            pos,
            Entry {
                chromosome: chromosome.clone(),
                generation_added: generation,
                fitness_at_addition: fitness,
            },
        );

        // Enforce capacity (D-04: evict worst).
        // The last element is the worst.
        if self.entries.len() > self.capacity {
            self.entries.pop();
        }

        true
    }

    /// Returns all archived entries, sorted best-first.
    ///
    /// Each entry includes the chromosome, the generation when it was added,
    /// and the fitness value at the time of addition.
    pub fn solutions(&self) -> &[Entry<U>] {
        &self.entries
    }

    /// Returns the top `k` entries (or all, if fewer than `k`).
    ///
    /// The returned slice is sorted by fitness, best first.
    pub fn top(&self, k: usize) -> &[Entry<U>] {
        let end = k.min(self.entries.len());
        &self.entries[..end]
    }

    /// Returns `true` if the given chromosome would qualify for admission
    /// based on the current fitness threshold.
    ///
    /// This checks only the fitness threshold criterion -- it does NOT
    /// check genotypic uniqueness or distance filtering. Use this to
    /// pre-filter chromosomes before computing expensive genotypic checks.
    pub fn would_qualify(&self, chromosome: &U) -> bool {
        if self.entries.len() < self.capacity {
            true
        } else {
            self.matches_the_worst(chromosome.fitness())
        }
    }

    /// Whether `fitness` is at least as good as the worst entry. NaN is not.
    fn matches_the_worst(&self, fitness: f64) -> bool {
        self.entries.last().is_some_and(|worst| {
            self.goal.score(fitness) >= self.goal.score(worst.fitness_at_addition)
        })
    }

    /// Returns the number of entries in the archive.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns the maximum capacity of the archive.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Returns `true` if the archive is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns an iterator over the archived entries with metadata.
    ///
    /// Each item is an `&Entry<U>` containing the chromosome, the generation
    /// when it was added, and the fitness at addition time.
    pub fn iter(&self) -> impl Iterator<Item = &Entry<U>> {
        self.entries.iter()
    }

    /// Returns a reference to the internal entries vector.
    ///
    /// Entries are sorted by fitness, best first.
    pub fn entries(&self) -> &[Entry<U>] {
        &self.entries
    }
}

/// Computes the genotypic distance between two DNA sequences.
///
/// Returns the fraction of positions that differ (range [0, 1]).
/// Missing positions (when lengths differ) count as differing, with
/// the missing gene's ID treated as `-1`.
///
/// It compares ids only. [`HallOfFame`] also compares the values of `Range` and `Binary` genes,
/// which usually share their ids.
///
/// # Examples
///
/// ```rust
/// use genetic_algorithms::hall_of_fame::genotypic_distance;
/// use genetic_algorithms::genotypes::Binary as BinaryGene;
///
/// let a = vec![BinaryGene { id: 0, value: true }, BinaryGene { id: 1, value: false }];
/// let b = vec![BinaryGene { id: 0, value: true }, BinaryGene { id: 2, value: true }];
/// let d = genotypic_distance(&a, &b);
/// assert_eq!(d, 0.5);
/// ```
pub fn genotypic_distance<G: GeneT>(dna_a: &[G], dna_b: &[G]) -> f64 {
    let max_len = dna_a.len().max(dna_b.len());
    if max_len == 0 {
        return 0.0;
    }
    let mut diff = 0usize;
    for i in 0..max_len {
        let id_a = dna_a.get(i).map(|g| g.id()).unwrap_or(-1);
        let id_b = dna_b.get(i).map(|g| g.id()).unwrap_or(-1);
        if id_a != id_b {
            diff += 1;
        }
    }
    diff as f64 / max_len as f64
}
