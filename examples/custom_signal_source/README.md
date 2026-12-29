# Example: Extending KAIROS Signal Sources 📡

The KAIROS background daemon uses signals to decide when to take initiative.

## Custom Signal Source
`SignalSource` is defined in `src/daemon/signals.rs` (a single file, not a directory).
Implement it and return `Signal` values:

```rust
use chrono::Utc;
use dreamswarm::daemon::signals::{
    Signal, SignalKind, SignalSeverity, SignalSource,
};

pub struct MyCustomSignalSource;

impl SignalSource for MyCustomSignalSource {
    fn poll(&mut self) -> Vec<Signal> {
        // Your logic to detect events. Return an empty Vec when nothing happened.
        vec![Signal {
            kind: SignalKind::Custom("my_event".to_string()),
            source: "my_custom_signal".to_string(),
            description: "My custom event was detected".to_string(),
            timestamp: Utc::now(),
            severity: SignalSeverity::Info,
            metadata: serde_json::json!({ "detail": "value" }),
        }]
    }

    fn name(&self) -> &str {
        "my_custom_signal"
    }
}
```

`SignalKind` has variants for file changes, git and CI events, build/test failures,
`IdleTimeout`, `CronTrigger`, `DependencyUpdate`, `ConflictImminent`, and `Custom(String)`.
There is no `Signal::Idle` constructor.

## Registration

`SignalGatherer` accepts extra sources at runtime with `add_source`:

```rust
use dreamswarm::daemon::signals::SignalGatherer;

let mut gatherer = SignalGatherer::new(working_dir).with_defaults();
gatherer.add_source(Box::new(MyCustomSignalSource));
```

To make a source part of the defaults, add the same `push` call in
`SignalGatherer::with_defaults()` in `src/daemon/signals.rs`.

## Concepts
- **Signals**: Passive observations like file changes, git commits, or idle time.
- **Initiative**: The daemon's internal score (0.0 to 1.0) derived from gathered signals.
- **Trust**: The user-controlled safety gate for autonomous actions.
