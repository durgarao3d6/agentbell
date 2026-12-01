//! Pure, bounded hook configuration plans. No filesystem or credential mutation.
use serde::{
    de::{self, MapAccess, SeqAccess, Visitor},
    Deserialize, Deserializer,
};
use serde_json::{
    json,
    value::{to_raw_value, RawValue},
    Map, Value,
};
use std::{collections::BTreeMap, fmt};

pub const MAX_CONFIG_BYTES: usize = 1024 * 1024;

#[derive(Clone, Copy)]
pub enum Target {
    CodexCli,
    AntigravityCli,
    AntigravityDesktop,
}

impl Target {
    fn name(self) -> &'static str {
        match self {
            Self::CodexCli => "codex-cli",
            Self::AntigravityCli => "antigravity-cli",
            Self::AntigravityDesktop => "antigravity-desktop",
        }
    }

    pub fn hooks(self) -> &'static [&'static str] {
        match self {
            Self::CodexCli => &[
                "SessionStart",
                "UserPromptSubmit",
                "Stop",
                "PermissionRequest",
                "SessionEnd",
            ],
            Self::AntigravityCli | Self::AntigravityDesktop => {
                &["SessionStart", "PreInvocation", "Stop"]
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlanError {
    Oversized,
    InvalidJson,
    InvalidShape,
    InvalidInstance,
    UnsupportedExecutablePath,
    Conflict,
    StaleConfig,
}

/// Contains the full user's configuration. Intentionally has no Debug/Serialize
/// implementation: preview only in a trusted local surface, never diagnostics.
pub struct InstallPlan {
    before: Option<Vec<u8>>,
    after: Vec<u8>,
}

impl InstallPlan {
    pub fn new(
        current: Option<&[u8]>,
        target: Target,
        instance: &str,
        executable: &str,
    ) -> Result<Self, PlanError> {
        if instance.len() != 32 || !instance.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(PlanError::InvalidInstance);
        }
        let executable = executable_path(executable)?;
        let instance = instance.to_ascii_lowercase();
        let mut document = match current {
            Some(bytes) => parse(bytes)?,
            None => json!({}),
        };
        let object = document.as_object_mut().ok_or(PlanError::InvalidShape)?;
        let mut changed = false;
        match target {
            Target::CodexCli => {
                let hooks = object
                    .entry("hooks")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
                    .ok_or(PlanError::InvalidShape)?;
                for event in target.hooks() {
                    let command = format!("{executable} {} {event} {instance}", target.name());
                    let group =
                        json!({"hooks": [{"type": "command", "command": command, "timeout": 3}]});
                    let groups = hooks
                        .entry(*event)
                        .or_insert_with(|| json!([]))
                        .as_array_mut()
                        .ok_or(PlanError::InvalidShape)?;
                    if groups.iter().any(|g| !g.is_object()) {
                        return Err(PlanError::InvalidShape);
                    }
                    let matches = groups.iter().filter(|g| **g == group).count();
                    if matches > 1
                        || groups
                            .iter()
                            .any(|g| *g != group && has_command(g, &command))
                    {
                        return Err(PlanError::Conflict);
                    }
                    if matches == 0 {
                        groups.push(group);
                        changed = true;
                    }
                }
            }
            Target::AntigravityCli | Target::AntigravityDesktop => {
                let mut definition = Map::new();
                for event in target.hooks() {
                    let command = format!("{executable} {} {event} {instance}", target.name());
                    definition.insert(
                        (*event).to_owned(),
                        json!([{"type": "command", "command": command, "timeout": 3}]),
                    );
                }
                let key = format!("agentbell-{}-{instance}", target.name());
                let definition = Value::Object(definition);
                match object.get(&key) {
                    Some(existing) if *existing == definition => {}
                    Some(_) => return Err(PlanError::Conflict),
                    None => {
                        object.insert(key, definition);
                        changed = true;
                    }
                }
            }
        }
        let after = if changed {
            let mut bytes = preserve_existing_values(current, target, &document)?;
            bytes.push(b'\n');
            if bytes.len() > MAX_CONFIG_BYTES {
                return Err(PlanError::Oversized);
            }
            bytes
        } else {
            current.ok_or(PlanError::InvalidShape)?.to_vec()
        };
        Ok(Self {
            before: current.map(<[u8]>::to_vec),
            after,
        })
    }

    /// Exact bytes to back up before applying. None means the file was absent.
    pub fn original(&self) -> Option<&[u8]> {
        self.before.as_deref()
    }

    pub fn preview(&self) -> &[u8] {
        &self.after
    }

    pub fn changes(&self) -> bool {
        self.original() != Some(self.preview())
    }

    /// A filesystem layer must still serialize writers and replace atomically.
    pub fn apply_to(&self, current: Option<&[u8]>) -> Result<&[u8], PlanError> {
        if current != self.original() {
            return Err(PlanError::StaleConfig);
        }
        Ok(self.preview())
    }

    /// Refuse rollback over any later edit, including formatting changes.
    pub fn rollback(&self, current: Option<&[u8]>) -> Result<Option<&[u8]>, PlanError> {
        if current != Some(self.preview()) {
            return Err(PlanError::StaleConfig);
        }
        Ok(self.original())
    }
}

// Validation uses Value for schema inspection; emission keeps untouched raw JSON
// values so parsing a high-precision number cannot silently round user settings.
fn preserve_existing_values(
    current: Option<&[u8]>,
    target: Target,
    proposed: &Value,
) -> Result<Vec<u8>, PlanError> {
    type Object = BTreeMap<String, Box<RawValue>>;
    let mut original: Object = match current {
        Some(bytes) => serde_json::from_slice(bytes).map_err(|_| PlanError::InvalidJson)?,
        None => Object::new(),
    };
    if matches!(target, Target::CodexCli) {
        let mut hooks: Object = match original.get("hooks") {
            Some(raw) => serde_json::from_str(raw.get()).map_err(|_| PlanError::InvalidShape)?,
            None => Object::new(),
        };
        for event in target.hooks() {
            let mut groups: Vec<Box<RawValue>> = match hooks.get(*event) {
                Some(raw) => {
                    serde_json::from_str(raw.get()).map_err(|_| PlanError::InvalidShape)?
                }
                None => Vec::new(),
            };
            let proposed_groups = proposed["hooks"][*event]
                .as_array()
                .ok_or(PlanError::InvalidShape)?;
            if groups.len() < proposed_groups.len() {
                for group in &proposed_groups[groups.len()..] {
                    groups.push(to_raw_value(group).map_err(|_| PlanError::InvalidJson)?);
                }
                hooks.insert(
                    (*event).to_owned(),
                    to_raw_value(&groups).map_err(|_| PlanError::InvalidJson)?,
                );
            }
        }
        original.insert(
            "hooks".to_owned(),
            to_raw_value(&hooks).map_err(|_| PlanError::InvalidJson)?,
        );
    }
    for (key, value) in proposed.as_object().ok_or(PlanError::InvalidShape)? {
        if !original.contains_key(key) {
            original.insert(
                key.clone(),
                to_raw_value(value).map_err(|_| PlanError::InvalidJson)?,
            );
        }
    }
    serde_json::to_vec_pretty(&original).map_err(|_| PlanError::InvalidJson)
}

fn has_command(group: &Value, command: &str) -> bool {
    group
        .get("hooks")
        .and_then(Value::as_array)
        .is_some_and(|handlers| {
            handlers.iter().any(|h| {
                h.get("command").and_then(Value::as_str) == Some(command)
                    || h.get("commandWindows").and_then(Value::as_str) == Some(command)
            })
        })
}

/// Until a shell-specific launcher is verified, accept only an unquoted,
/// drive-absolute executable token with no expansion or shell metacharacters.
fn executable_path(path: &str) -> Result<String, PlanError> {
    let path = path.replace('\\', "/");
    let bytes = path.as_bytes();
    if bytes.len() > 240
        || bytes.len() < 4
        || !bytes[0].is_ascii_alphabetic()
        || &bytes[1..3] != b":/"
        || !bytes[3..]
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b"/._-~".contains(b))
        || !path
            .rsplit('/')
            .next()
            .is_some_and(|p| p.eq_ignore_ascii_case("agentbell-hook.exe"))
    {
        return Err(PlanError::UnsupportedExecutablePath);
    }
    for component in path[3..].split('/') {
        let stem = component
            .split('.')
            .next()
            .unwrap_or("")
            .to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && matches!(stem.as_bytes()[3], b'1'..=b'9'));
        if component.is_empty() || component.ends_with('.') || device {
            return Err(PlanError::UnsupportedExecutablePath);
        }
    }
    Ok(path)
}

fn parse(bytes: &[u8]) -> Result<Value, PlanError> {
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err(PlanError::Oversized);
    }
    serde_json::from_slice::<Unique>(bytes)
        .map(|value| value.0)
        .map_err(|_| PlanError::InvalidJson)
}

// serde_json::Value normally keeps the last duplicate member. A configuration
// editor must reject ambiguity instead of silently deleting a user's setting.
struct Unique(Value);

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct UniqueVisitor;
        impl<'de> Visitor<'de> for UniqueVisitor {
            type Value = Unique;
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("unambiguous JSON")
            }
            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Unique, E> {
                serde_json::Number::from_f64(value)
                    .map(|n| Unique(Value::Number(n)))
                    .ok_or_else(|| E::custom("invalid number"))
            }
            fn visit_str<E: de::Error>(self, value: &str) -> Result<Unique, E> {
                Ok(Unique(value.into()))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Unique, A::Error> {
                let mut values = Vec::new();
                while let Some(value) = seq.next_element::<Unique>()? {
                    values.push(value.0);
                }
                Ok(Unique(Value::Array(values)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Unique, A::Error> {
                let mut values = Map::new();
                while let Some((key, value)) = map.next_entry::<String, Unique>()? {
                    if values.insert(key, value.0).is_some() {
                        return Err(de::Error::custom("duplicate member"));
                    }
                }
                Ok(Unique(Value::Object(values)))
            }
        }
        deserializer.deserialize_any(UniqueVisitor)
    }
}
