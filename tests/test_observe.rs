mod observe {
    mod test_checkpoint;
    mod test_checkpoint_f32;
    mod test_serde;
    mod observer {
        mod test_composite_observer;
        mod test_local_search;
        mod test_metrics_observer;
        mod test_observer;
        mod test_observer_reexports;
        mod test_sub_trait_observers;
        mod test_tracing_observer;
    }
    mod visualization {
        mod test_visualization;
    }
}
