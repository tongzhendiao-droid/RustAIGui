//! Reproduce with `cargo run --release --example binding_bench`.
//! Controlled single-toggle workload: both paths validate before and after changing.
//! The baseline reproduces the former whole-Bindings clone strategy for this document.
//! This isolates unrelated-value copying, not general GUI or document-traversal performance.
use luma_native::{Bindings, Document, Kind, UiEvent, Value};
use std::hint::black_box;
use std::time::{Duration, Instant};

fn clone_baseline(
    state: &mut Bindings,
    document: &Document,
    event: &UiEvent,
) -> Result<(), String> {
    document.validate_bindings(state)?;
    let UiEvent::Change { node_id, value } = event else {
        return Err("expected change".into());
    };
    if node_id != &document.root.id {
        return Err("unknown node".into());
    }
    let Kind::Toggle {
        binding,
        disabled: false,
        ..
    } = &document.root.kind
    else {
        return Err("expected enabled root toggle".into());
    };
    let mut candidate = state.clone();
    candidate.set(binding, value.clone())?;
    document.validate_bindings(&candidate)?;
    *state = candidate;
    Ok(())
}

fn measure(
    state: &mut Bindings,
    document: &Document,
    events: &[UiEvent; 2],
    iterations: usize,
    apply: impl Fn(&mut Bindings, &Document, &UiEvent) -> Result<(), String>,
) -> Duration {
    let start = Instant::now();
    for index in 0..iterations {
        apply(
            black_box(state),
            black_box(document),
            black_box(&events[index % 2]),
        )
        .unwrap();
    }
    black_box(state);
    start.elapsed()
}

fn main() {
    let document = Document::parse(r#"{"version":1,"title":"Benchmark","root":{"id":"toggle","type":"toggle","label":"Enabled","binding":"enabled"}}"#).unwrap();
    let events = [true, false].map(|value| UiEvent::Change {
        node_id: "toggle".into(),
        value: Value::Bool(value),
    });
    let iterations = 1000;
    println!("Single toggle, {iterations} updates per sample, 5 samples; median ns/update");
    for bytes in [0, 1024 * 1024, 16 * 1024 * 1024] {
        let mut old = Bindings::new([
            ("enabled".into(), Value::Bool(false)),
            ("payload".into(), Value::Text("x".repeat(bytes))),
        ]);
        let mut new = old.clone();
        let mut old_samples = Vec::new();
        let mut new_samples = Vec::new();
        // Warm both paths; alternate measurement order to reduce order bias.
        measure(&mut old, &document, &events, 10, clone_baseline);
        measure(&mut new, &document, &events, 10, Bindings::apply);
        for sample in 0..5 {
            if sample % 2 == 0 {
                old_samples.push(measure(
                    &mut old,
                    &document,
                    &events,
                    iterations,
                    clone_baseline,
                ));
                new_samples.push(measure(
                    &mut new,
                    &document,
                    &events,
                    iterations,
                    Bindings::apply,
                ));
            } else {
                new_samples.push(measure(
                    &mut new,
                    &document,
                    &events,
                    iterations,
                    Bindings::apply,
                ));
                old_samples.push(measure(
                    &mut old,
                    &document,
                    &events,
                    iterations,
                    clone_baseline,
                ));
            }
            assert_eq!(old, new);
        }
        old_samples.sort();
        new_samples.sort();
        println!(
            "payload={bytes} bytes: clone={}, single-value={}",
            old_samples[2].as_nanos() / iterations as u128,
            new_samples[2].as_nanos() / iterations as u128
        );
    }
}
