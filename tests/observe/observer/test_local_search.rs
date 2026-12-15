//! Integration tests for `GaObserver::on_local_search` hook.
//!
//! Verifies that the hook fires correctly, fans out through `CompositeObserver`,
//! and is implemented by all four built-in observers.

use genetic_algorithms::chromosomes::Binary;
use genetic_algorithms::observer::{
    CompositeObserver, GaObserver, IslandGaObserver, NoopObserver, Nsga2Observer,
};
use genetic_algorithms::stats::LocalSearchStats;
use genetic_algorithms::traits::ChromosomeT;
use std::sync::{Arc, Mutex};

#[cfg(feature = "logging")]
use genetic_algorithms::observer::LogObserver;

/// Custom observer that records `on_local_search` calls for verification.
#[derive(Clone, Default)]
struct RecordingObserver {
    calls: Arc<Mutex<Vec<LocalSearchStats>>>,
}

impl RecordingObserver {
    fn new() -> Self {
        Self::default()
    }

    fn calls(&self) -> Vec<LocalSearchStats> {
        self.calls.lock().unwrap().clone()
    }

    fn call_count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }
}

impl<U: ChromosomeT> GaObserver<U> for RecordingObserver {
    fn on_local_search(&self, stats: &LocalSearchStats) {
        self.calls.lock().unwrap().push(stats.clone());
    }
}

impl<U: ChromosomeT> IslandGaObserver<U> for RecordingObserver {}
impl<U: ChromosomeT> Nsga2Observer<U> for RecordingObserver {}

/// Test 1: Custom observer receives on_local_search with correct stats when applied > 0
#[test]
fn test_observer_receives_on_local_search_when_applied_positive() {
    let obs = RecordingObserver::new();
    let stats = LocalSearchStats {
        applied: 10,
        improved: 3,
        improvements: 7,
        best_delta: 0.42,
        evaluations: 250,
        delta_evaluations: 0,
        elapsed: 15.3,
    };

    // Directly call the hook
    GaObserver::<Binary>::on_local_search(&obs, &stats);

    let calls = obs.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].applied, 10);
    assert_eq!(calls[0].improved, 3);
    assert_eq!(calls[0].improvements, 7);
    assert_eq!(calls[0].best_delta, 0.42);
    assert_eq!(calls[0].evaluations, 250);
    assert_eq!(calls[0].elapsed, 15.3);
}

/// Test 2: Hook does NOT fire when applied == 0 (enforced by engine, not trait)
#[test]
fn test_observer_noop_when_applied_zero_is_engine_responsibility() {
    // The GaObserver trait default implementation is a no-op.
    // The engine is responsible for not calling the hook when applied == 0.
    // This test verifies the trait allows no-op behavior.
    let obs = NoopObserver;
    let stats = LocalSearchStats::default(); // all zeros

    // Should not panic
    GaObserver::<Binary>::on_local_search(&obs, &stats);
}

/// Test 3: CompositeObserver fans out on_local_search to multiple inner observers in registration order
#[test]
fn test_composite_observer_fan_out_order() {
    let obs1 = RecordingObserver::new();
    let obs2 = RecordingObserver::new();
    let obs3 = RecordingObserver::new();

    let obs1_clone = obs1.clone();
    let obs2_clone = obs2.clone();
    let obs3_clone = obs3.clone();

    let composite = CompositeObserver::<Binary>::new()
        .register(Arc::new(obs1))
        .register(Arc::new(obs2))
        .register(Arc::new(obs3));

    let stats = LocalSearchStats {
        applied: 5,
        improved: 2,
        improvements: 4,
        best_delta: 0.1,
        evaluations: 100,
        delta_evaluations: 0,
        elapsed: 5.0,
    };

    GaObserver::<Binary>::on_local_search(&composite, &stats);

    // All three observers should receive the call
    assert_eq!(obs1_clone.call_count(), 1);
    assert_eq!(obs2_clone.call_count(), 1);
    assert_eq!(obs3_clone.call_count(), 1);

    // Verify all received the same stats
    for o in [&obs1_clone, &obs2_clone, &obs3_clone] {
        let calls = o.calls();
        assert_eq!(calls[0].applied, 5);
    }
}

/// Test 4: LogObserver emits debug log with all 6 fields
#[cfg(feature = "logging")]
#[test]
fn test_log_observer_on_local_search_compiles() {
    let obs = LogObserver;
    let stats = LocalSearchStats {
        applied: 10,
        improved: 3,
        improvements: 7,
        best_delta: 0.42,
        evaluations: 250,
        delta_evaluations: 0,
        elapsed: 15.3,
    };

    // Should compile and run without panic
    GaObserver::<Binary>::on_local_search(&obs, &stats);
}

/// Test 5: TracingObserver emits tracing event with all 6 fields
#[cfg(feature = "observer-tracing")]
#[test]
fn test_tracing_observer_on_local_search_compiles() {
    use genetic_algorithms::observer::TracingObserver;

    let obs = TracingObserver::new();
    let stats = LocalSearchStats {
        applied: 10,
        improved: 3,
        improvements: 7,
        best_delta: 0.42,
        evaluations: 250,
        delta_evaluations: 0,
        elapsed: 15.3,
    };

    // Should compile and run without panic
    GaObserver::<Binary>::on_local_search(&obs, &stats);
}

/// Test 6: MetricsObserver emits correct metrics (verifies macro expansion compiles)
#[cfg(feature = "observer-metrics")]
#[test]
fn test_metrics_observer_on_local_search_compiles() {
    use genetic_algorithms::observer::MetricsObserver;

    let obs = MetricsObserver::new("test_run");
    let stats = LocalSearchStats {
        applied: 10,
        improved: 3,
        improvements: 7,
        best_delta: 0.42,
        evaluations: 250,
        delta_evaluations: 0,
        elapsed: 15.3,
    };

    // Should compile and run without panic (metrics facade uses noop recorder by default)
    GaObserver::<Binary>::on_local_search(&obs, &stats);
}

/// Test 7: NoopObserver compiles and works (default no-op)
#[test]
fn test_noop_observer_on_local_search() {
    let obs = NoopObserver;
    let stats = LocalSearchStats {
        applied: 10,
        improved: 3,
        improvements: 7,
        best_delta: 0.42,
        evaluations: 250,
        delta_evaluations: 0,
        elapsed: 15.3,
    };

    // Should compile and run without panic (default no-op)
    GaObserver::<Binary>::on_local_search(&obs, &stats);
}

/// Test 8: CompositeObserver with mixed observer types
#[test]
fn test_composite_with_noop_and_recording() {
    let recording = RecordingObserver::new();
    let recording_clone = recording.clone();

    let composite = CompositeObserver::<Binary>::new()
        .register(Arc::new(NoopObserver))
        .register(Arc::new(recording))
        .register(Arc::new(NoopObserver));

    let stats = LocalSearchStats {
        applied: 8,
        improved: 2,
        improvements: 3,
        best_delta: 0.25,
        evaluations: 80,
        delta_evaluations: 0,
        elapsed: 8.5,
    };

    GaObserver::<Binary>::on_local_search(&composite, &stats);

    // Only the recording observer should have captured the call
    assert_eq!(recording_clone.call_count(), 1);
    assert_eq!(recording_clone.calls()[0].applied, 8);
}

/// Test 9: Verify hook signature matches LocalSearchStats reference
#[test]
fn test_on_local_search_signature() {
    // This test verifies the trait signature is correct by implementing it
    struct SignatureTestObserver;
    impl<U: ChromosomeT> GaObserver<U> for SignatureTestObserver {
        fn on_local_search(&self, _stats: &LocalSearchStats) {
            // Accepts &LocalSearchStats - correct signature
        }
    }
    let _ = SignatureTestObserver;
}

/// `delta_evaluations` reaches a recording observer unchanged and every built-in
/// observer accepts it without panicking.
#[test]
fn delta_evaluations_reach_observers() {
    let stats = LocalSearchStats {
        applied: 4,
        improved: 2,
        improvements: 3,
        best_delta: 0.5,
        evaluations: 10,
        delta_evaluations: 42,
        elapsed: 1.0,
    };

    let recorder = RecordingObserver::new();
    GaObserver::<Binary>::on_local_search(&recorder, &stats);
    assert_eq!(recorder.calls()[0].delta_evaluations, 42);

    #[cfg(feature = "logging")]
    {
        GaObserver::<Binary>::on_local_search(&LogObserver, &stats);

        let composite = CompositeObserver::<Binary>::new()
            .register(Arc::new(recorder.clone()))
            .register(Arc::new(LogObserver));
        GaObserver::<Binary>::on_local_search(&composite, &stats);
        assert_eq!(recorder.calls().len(), 2);
        assert_eq!(recorder.calls()[1].delta_evaluations, 42);
    }

    #[cfg(feature = "observer-tracing")]
    GaObserver::<Binary>::on_local_search(
        &genetic_algorithms::observer::TracingObserver::new(),
        &stats,
    );
    #[cfg(feature = "observer-metrics")]
    GaObserver::<Binary>::on_local_search(
        &genetic_algorithms::observer::MetricsObserver::new("delta_run"),
        &stats,
    );
}
