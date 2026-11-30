//! In-memory notification policy for successive snapshots of one journal.
//! No OS notifications are emitted by this module.
use crate::Dashboard;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, Default)]
pub struct Preferences {
    pub input: bool,
    pub errors: bool,
    pub stops: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct AlertCounts {
    pub input: usize,
    pub errors: usize,
    pub stops: usize,
}

#[derive(Debug, Default)]
pub struct AlertPolicy {
    watermark: Option<u64>,
}

impl AlertPolicy {
    /// First snapshot establishes a baseline. Disabled categories still advance
    /// the watermark. A journal replacement requires a fresh policy instance.
    pub fn observe(
        &mut self,
        snapshot: &Dashboard,
        prefs: Preferences,
    ) -> Result<AlertCounts, &'static str> {
        let mut highest = 0;
        let mut sequences = BTreeSet::new();
        let mut counts = AlertCounts::default();
        for session in &snapshot.sessions {
            let sequence = session
                .sequence
                .parse::<u64>()
                .map_err(|_| "invalid sequence")?;
            if sequence == 0 || sequence.to_string() != session.sequence {
                return Err("invalid sequence");
            }
            if !sequences.insert(sequence) {
                return Err("duplicate journal sequence");
            }
            highest = highest.max(sequence);
            if self.watermark.is_some_and(|previous| sequence > previous)
                && snapshot.live_monitoring_verified
            {
                match session.last_observed_status {
                    "waiting" if prefs.input => counts.input += 1,
                    "error_reported" if prefs.errors => counts.errors += 1,
                    "stop_observed" if prefs.stops => counts.stops += 1,
                    _ => {}
                }
            }
        }
        self.watermark = Some(self.watermark.unwrap_or(0).max(highest));
        Ok(counts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SessionView;
    fn view(sequence: &str, status: &'static str, verified: bool) -> Dashboard {
        Dashboard {
            live_monitoring_verified: verified,
            sessions: vec![SessionView {
                id: "s1".into(),
                agent: "codex",
                source: "cli",
                last_observed_status: status,
                sequence: sequence.into(),
            }],
        }
    }
    #[test]
    fn baseline_deduplication_and_out_of_order() {
        let mut policy = AlertPolicy::default();
        let prefs = Preferences {
            input: true,
            errors: true,
            stops: true,
        };
        assert_eq!(
            policy.observe(&view("1", "waiting", true), prefs).unwrap(),
            AlertCounts::default()
        );
        assert_eq!(
            policy
                .observe(&view("2", "waiting", true), prefs)
                .unwrap()
                .input,
            1
        );
        assert_eq!(
            policy.observe(&view("2", "waiting", true), prefs).unwrap(),
            AlertCounts::default()
        );
        assert_eq!(
            policy.observe(&view("1", "waiting", true), prefs).unwrap(),
            AlertCounts::default()
        );
        assert_eq!(
            policy
                .observe(&view("3", "error_reported", true), prefs)
                .unwrap()
                .errors,
            1
        );
        assert_eq!(
            policy
                .observe(&view("4", "stop_observed", true), prefs)
                .unwrap()
                .stops,
            1
        );
    }
    #[test]
    fn disabled_and_unverified_signals_are_not_replayed() {
        let mut policy = AlertPolicy::default();
        let prefs = Preferences {
            input: true,
            ..Preferences::default()
        };
        policy.observe(&view("1", "waiting", false), prefs).unwrap();
        assert_eq!(
            policy
                .observe(&view("2", "waiting", false), prefs)
                .unwrap()
                .input,
            0
        );
        assert_eq!(
            policy
                .observe(&view("2", "waiting", true), prefs)
                .unwrap()
                .input,
            0
        );
        assert_eq!(
            policy
                .observe(&view("3", "waiting", true), Preferences::default())
                .unwrap()
                .input,
            0
        );
        assert_eq!(
            policy
                .observe(&view("3", "waiting", true), prefs)
                .unwrap()
                .input,
            0
        );
        assert_eq!(
            policy
                .observe(&view("4", "waiting", true), prefs)
                .unwrap()
                .input,
            1
        );
    }
    #[test]
    fn multiple_sessions_and_duplicate_sequences() {
        let mut policy = AlertPolicy::default();
        let prefs = Preferences {
            input: true,
            errors: true,
            stops: true,
        };
        policy.observe(&view("1", "waiting", true), prefs).unwrap();
        let mut batch = view("2", "waiting", true);
        let mut second = view("2", "error_reported", true).sessions.remove(0);
        second.id = "s2".into();
        batch.sessions.push(second);
        assert!(policy.observe(&batch, prefs).is_err());
        batch.sessions[1].sequence = "3".into();
        assert_eq!(
            policy.observe(&batch, prefs).unwrap(),
            AlertCounts {
                input: 1,
                errors: 1,
                stops: 0
            }
        );
        assert_eq!(
            policy.observe(&batch, prefs).unwrap(),
            AlertCounts::default()
        );
    }
    #[test]
    fn invalid_snapshot_does_not_advance_watermark() {
        let mut policy = AlertPolicy::default();
        let prefs = Preferences {
            input: true,
            ..Preferences::default()
        };
        policy.observe(&view("1", "waiting", true), prefs).unwrap();
        assert!(policy.observe(&view("02", "waiting", true), prefs).is_err());
        assert_eq!(
            policy
                .observe(&view("2", "waiting", true), prefs)
                .unwrap()
                .input,
            1
        );
    }
}
