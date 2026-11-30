//! Synthetic, in-memory SQLite replay timing.
use agentbell_adapters::Observation;
use agentbell_domain::event::{Agent, EventKind, Id, SessionKey, Source};
use agentbell_persistence::Store;
use std::{hint::black_box, path::Path, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut store = Store::open(Path::new(":memory:")).map_err(|error| format!("{error:?}"))?;
    for index in 0..10_000 {
        let observation = Observation {
            key: SessionKey {
                agent: Agent::Codex,
                source: Source::Cli,
                id: Id::parse(&format!("s{}", index % 100)).unwrap(),
            },
            kind: EventKind::TurnStarted,
        };
        let id = Id::parse(&format!("e{index}")).unwrap();
        store
            .record(&id, &observation)
            .map_err(|error| format!("{error:?}"))?;
        if matches!(index + 1, 100 | 1_000 | 10_000) {
            measure(&store, index + 1)?;
        }
    }
    Ok(())
}

fn measure(store: &Store, events: usize) -> Result<(), Box<dyn std::error::Error>> {
    let warm = store.sessions().map_err(|error| format!("{error:?}"))?;
    if warm.len() != 100 {
        return Err(format!("expected 100 sessions, found {}", warm.len()).into());
    }
    let mut micros = [0; 25];
    for sample in &mut micros {
        let start = Instant::now();
        let sessions = store.sessions().map_err(|error| format!("{error:?}"))?;
        *sample = start.elapsed().as_micros();
        black_box(sessions);
    }
    micros.sort_unstable();
    println!(
        "events={events} sessions=100 samples=25 median_us={} p95_us={}",
        micros[12], micros[23]
    );
    Ok(())
}
