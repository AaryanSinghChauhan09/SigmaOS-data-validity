#![forbid(unsafe_code)]
//! SigmaOS-data-validity: data validity model.
//!
//! Real implementation: schemas, type checking, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Validity schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValiditySchema {
    pub id: String,
    pub name: String,
    pub entity: String,
    pub type_check: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidityError {
    EmptyName,
    DuplicateSchema(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ValidityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "schema name must not be empty"),
            Self::DuplicateSchema(id) => write!(f, "duplicate schema {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ValidityError {}

/// Data validity manager.
pub struct DataValidity {
    pub name: String,
    schemas: BTreeMap<String, ValiditySchema>,
}

impl DataValidity {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            schemas: BTreeMap::new(),
        }
    }

    pub fn add_schema(&mut self, schema: ValiditySchema) -> Result<(), ValidityError> {
        if schema.name.trim().is_empty() {
            return Err(ValidityError::EmptyName);
        }
        let id = schema.id.clone();
        if self.schemas.contains_key(&id) {
            return Err(ValidityError::DuplicateSchema(id.clone()));
        }
        self.schemas.insert(id, schema);
        Ok(())
    }

    pub fn schema_count(&self) -> usize {
        self.schemas.len()
    }

    pub fn get_schema(&self, id: &str) -> Option<&ValiditySchema> {
        self.schemas.get(id)
    }
    /// Iterate all schema entries in id-sorted order.
    pub fn schema_items(&self) -> impl Iterator<Item = &ValiditySchema> {
        self.schemas.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.schemas.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [
                    flat(&e.id),
                    flat(&e.name),
                    flat(&e.entity),
                    flat(&e.type_check)
                ]
                .join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ValidityError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ValidityError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ValidityError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_schema(ValiditySchema {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        entity: v[2].to_string(),
                        type_check: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validity_create_aaa() {
        let v = DataValidity::new("My Validity");
        assert_eq!(v.name, "My Validity");
        assert_eq!(v.schema_count(), 0);
    }

    #[test]
    fn test_add_schema_aaa() {
        let mut v = DataValidity::new("My Validity");
        let s = ValiditySchema {
            id: "s1".into(),
            name: "email-schema".into(),
            entity: "user".into(),
            type_check: "email-format".into(),
        };
        v.add_schema(s).unwrap();
        assert_eq!(v.schema_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut v = DataValidity::new("My Validity");
        let s = ValiditySchema {
            id: "x".into(),
            name: "".into(),
            entity: "a".into(),
            type_check: "b".into(),
        };
        assert!(v.add_schema(s).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut v = DataValidity::new("My Validity");
        let s = ValiditySchema {
            id: "x".into(),
            name: "X".into(),
            entity: "a".into(),
            type_check: "b".into(),
        };
        v.add_schema(s).unwrap();
        let s2 = ValiditySchema {
            id: "x".into(),
            name: "X".into(),
            entity: "a".into(),
            type_check: "b".into(),
        };
        assert!(v.add_schema(s2).is_err());
    }
}
