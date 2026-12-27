//! Isolated, safe-Rust fixed record schema checker prototype (#83).
//! Zero external dependencies, zero unsafe, no I/O, no new public syntax.

pub const MAX_SCHEMA_FIELDS: usize = 16;
pub const MAX_FIELD_NAME_LEN: usize = 32;
pub const MAX_TEXT_LEN: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarKind {
    Text,
    Number,
    Flag,
}

impl ScalarKind {
    pub fn name(self) -> &'static str {
        match self {
            ScalarKind::Text => "text",
            ScalarKind::Number => "number",
            ScalarKind::Flag => "flag",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldValue {
    Text(String),
    Number(i64),
    Flag(bool),
}

impl FieldValue {
    pub fn kind(&self) -> ScalarKind {
        match self {
            FieldValue::Text(_) => ScalarKind::Text,
            FieldValue::Number(_) => ScalarKind::Number,
            FieldValue::Flag(_) => ScalarKind::Flag,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
    pub name: String,
    pub kind: ScalarKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordSchema {
    pub name: String,
    pub fields: Vec<FieldSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedRecord {
    pub schema_name: String,
    pub fields: Vec<(String, FieldValue)>,
}

impl RecordSchema {
    pub fn new(name: &str, specs: Vec<(&str, ScalarKind)>) -> Result<Self, String> {
        if name.trim().is_empty() || name.len() > MAX_FIELD_NAME_LEN {
            return Err("invalid schema name length".to_string());
        }
        if specs.is_empty() || specs.len() > MAX_SCHEMA_FIELDS {
            return Err(format!(
                "schema must declare between 1 and {} fields",
                MAX_SCHEMA_FIELDS
            ));
        }
        let mut fields = Vec::with_capacity(specs.len());
        for (fname, kind) in specs {
            if fname.trim().is_empty() || fname.len() > MAX_FIELD_NAME_LEN {
                return Err(format!("invalid field name: {}", fname));
            }
            if fields.iter().any(|f: &FieldSpec| f.name == fname) {
                return Err(format!("duplicate field in schema: {}", fname));
            }
            fields.push(FieldSpec {
                name: fname.to_string(),
                kind,
            });
        }
        Ok(Self {
            name: name.to_string(),
            fields,
        })
    }

    pub fn construct(&self, inputs: Vec<(&str, FieldValue)>) -> Result<CheckedRecord, String> {
        let mut seen: Vec<&str> = Vec::with_capacity(inputs.len());
        for (name, _) in &inputs {
            if seen.contains(name) {
                return Err(format!("duplicate field in record construction: {}", name));
            }
            seen.push(name);
            if !self.fields.iter().any(|f| f.name == *name) {
                return Err(format!("unknown field for schema {}: {}", self.name, name));
            }
        }
        let mut ordered = Vec::with_capacity(self.fields.len());
        for spec in &self.fields {
            let found = inputs.iter().find(|(n, _)| *n == spec.name);
            let (_, val) = match found {
                Some(pair) => pair,
                None => return Err(format!("missing required field: {}", spec.name)),
            };
            if val.kind() != spec.kind {
                return Err(format!(
                    "type mismatch for field {}: expected {}, got {}",
                    spec.name,
                    spec.kind.name(),
                    val.kind().name()
                ));
            }
            if let FieldValue::Text(s) = val {
                if s.len() > MAX_TEXT_LEN {
                    return Err(format!("text value too long for field {}", spec.name));
                }
            }
            ordered.push((spec.name.clone(), val.clone()));
        }
        Ok(CheckedRecord {
            schema_name: self.name.clone(),
            fields: ordered,
        })
    }

    pub fn update(
        &self,
        record: &mut CheckedRecord,
        field: &str,
        new_val: FieldValue,
    ) -> Result<(), String> {
        let spec = self
            .fields
            .iter()
            .find(|f| f.name == field)
            .ok_or_else(|| format!("unknown field for update: {}", field))?;
        if new_val.kind() != spec.kind {
            return Err(format!(
                "type mismatch for field {}: expected {}, got {}",
                field,
                spec.kind.name(),
                new_val.kind().name()
            ));
        }
        if let FieldValue::Text(s) = &new_val {
            if s.len() > MAX_TEXT_LEN {
                return Err(format!("text value too long for field {}", field));
            }
        }
        if let Some(slot) = record.fields.iter_mut().find(|(n, _)| n == field) {
            slot.1 = new_val;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contact_schema() -> RecordSchema {
        RecordSchema::new(
            "Contact",
            vec![
                ("name", ScalarKind::Text),
                ("phone", ScalarKind::Text),
                ("age", ScalarKind::Number),
            ],
        )
        .unwrap()
    }

    #[test]
    fn valid_construction_preserves_declaration_order() {
        let schema = contact_schema();
        let rec = schema
            .construct(vec![
                ("age", FieldValue::Number(24)),
                ("name", FieldValue::Text("Asha".into())),
                ("phone", FieldValue::Text("9876543210".into())),
            ])
            .unwrap();
        let keys: Vec<&str> = rec.fields.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, vec!["name", "phone", "age"]);
    }

    #[test]
    fn rejects_duplicates_missing_unknown_and_type_mismatches() {
        assert!(
            RecordSchema::new(
                "Bad",
                vec![("a", ScalarKind::Text), ("a", ScalarKind::Number)]
            )
            .is_err()
        );
        let schema = contact_schema();
        assert!(
            schema
                .construct(vec![
                    ("name", FieldValue::Text("A".into())),
                    ("phone", FieldValue::Text("1".into()))
                ])
                .is_err()
        );
        assert!(
            schema
                .construct(vec![
                    ("name", FieldValue::Text("A".into())),
                    ("phone", FieldValue::Text("1".into())),
                    ("age", FieldValue::Number(1)),
                    ("extra", FieldValue::Flag(true))
                ])
                .is_err()
        );
        assert!(
            schema
                .construct(vec![
                    ("name", FieldValue::Text("A".into())),
                    ("phone", FieldValue::Text("1".into())),
                    ("age", FieldValue::Text("24".into()))
                ])
                .is_err()
        );
        assert!(
            schema
                .construct(vec![
                    ("name", FieldValue::Text("A".into())),
                    ("name", FieldValue::Text("B".into())),
                    ("phone", FieldValue::Text("1".into())),
                    ("age", FieldValue::Number(1))
                ])
                .is_err()
        );
    }

    #[test]
    fn invalid_update_preserves_state_and_enforces_bounds() {
        let schema = contact_schema();
        let mut rec = schema
            .construct(vec![
                ("name", FieldValue::Text("Asha".into())),
                ("phone", FieldValue::Text("9876543210".into())),
                ("age", FieldValue::Number(24)),
            ])
            .unwrap();
        let before = rec.clone();
        assert!(
            schema
                .update(&mut rec, "age", FieldValue::Text("oops".into()))
                .is_err()
        );
        assert!(
            schema
                .update(&mut rec, "missing", FieldValue::Number(1))
                .is_err()
        );
        assert!(
            schema
                .update(
                    &mut rec,
                    "name",
                    FieldValue::Text("x".repeat(MAX_TEXT_LEN + 1))
                )
                .is_err()
        );
        assert_eq!(rec, before);
        assert!(
            schema
                .update(&mut rec, "age", FieldValue::Number(25))
                .is_ok()
        );
        assert_eq!(rec.fields[2].1, FieldValue::Number(25));
    }
}
