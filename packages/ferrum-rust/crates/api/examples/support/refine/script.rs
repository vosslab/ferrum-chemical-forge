//! Source-preserving updates to authored reaction motion and name coordinates.

use std::{collections::BTreeMap, error::Error, ops::Range};

use ferrum_api::reaction::ReactionDocument;
use serde::{Deserialize, Serialize};
use serde_json::{Value, value::RawValue};

#[derive(Deserialize)]
struct ScriptLayout<'a> {
    #[serde(borrow)]
    molecule_names: Option<&'a RawValue>,
    #[serde(borrow)]
    steps: Vec<StepLayout<'a>>,
}

#[derive(Deserialize)]
struct StepLayout<'a> {
    #[serde(borrow)]
    molecule_names: Option<&'a RawValue>,
    #[serde(borrow)]
    motions: Option<&'a RawValue>,
}

/// Apply changed motion and molecule name values at their original JSON spans.
///
/// # Errors
///
/// Returns an error for malformed inputs or a proposal outside the authored
/// motion and molecule name records.
pub fn update_script(
    text: &str,
    original: &ReactionDocument,
    candidate: &ReactionDocument,
) -> Result<String, Box<dyn Error>> {
    let layout: ScriptLayout<'_> = serde_json::from_str(text)?;
    if original.steps.len() != layout.steps.len() || candidate.steps.len() != layout.steps.len() {
        return Err("a layout proposal must retain the authored reaction steps".into());
    }

    let mut patch = LayoutPatch {
        text,
        replacements: Vec::new(),
    };
    patch.section(
        layout.molecule_names,
        &original.molecule_names,
        &candidate.molecule_names,
    )?;
    for ((layout, original), candidate) in layout
        .steps
        .iter()
        .zip(&original.steps)
        .zip(&candidate.steps)
    {
        patch.section(
            layout.molecule_names,
            &original.molecule_names,
            &candidate.molecule_names,
        )?;
        patch.section(layout.motions, &original.motions, &candidate.motions)?;
    }

    let output = patch.apply();
    let decoded: ReactionDocument = serde_json::from_str(&output)?;
    if decoded != *candidate {
        return Err("the patched reaction does not match the layout proposal".into());
    }
    Ok(output)
}

struct LayoutPatch<'a> {
    text: &'a str,
    replacements: Vec<(Range<usize>, String)>,
}

impl LayoutPatch<'_> {
    fn section<T: PartialEq + Serialize>(
        &mut self,
        raw: Option<&RawValue>,
        original: &T,
        candidate: &T,
    ) -> Result<(), Box<dyn Error>> {
        if original == candidate {
            return Ok(());
        }
        let raw = raw.ok_or("a changed layout section must be present in the authored script")?;
        self.value(
            raw,
            &serde_json::to_value(original)?,
            &serde_json::to_value(candidate)?,
        )
    }

    fn value(
        &mut self,
        raw: &RawValue,
        original: &Value,
        candidate: &Value,
    ) -> Result<(), Box<dyn Error>> {
        if original == candidate {
            return Ok(());
        }
        match (original, candidate) {
            (Value::Array(original), Value::Array(candidate)) => {
                let items: Vec<&RawValue> = serde_json::from_str(raw.get())?;
                if original.len() != items.len() || candidate.len() != items.len() {
                    return Err("a layout proposal must retain the authored list entries".into());
                }
                for ((item, original), candidate) in items.into_iter().zip(original).zip(candidate)
                {
                    self.value(item, original, candidate)?;
                }
            }
            (Value::Object(original), Value::Object(candidate)) => {
                let fields: BTreeMap<String, &RawValue> = serde_json::from_str(raw.get())?;
                for (name, value) in candidate.iter().filter(|(name, _)| {
                    matches!(name.as_str(), "x" | "y" | "to" | "by" | "control")
                }) {
                    if let Some(field) = fields.get(name) {
                        self.value(field, &original[name], value)?;
                    } else if original.get(name) != Some(value) {
                        if name != "control" || original.get(name) != Some(&Value::Null) {
                            return Err(format!("missing authored layout field {name}").into());
                        }
                        let end = fields
                            .values()
                            .map(|field| self.range(field).end)
                            .max()
                            .ok_or("an authored motion must have fields")?;
                        let control = serde_json::to_string(value)?;
                        self.replacements
                            .push((end..end, format!(", \"control\": {control}")));
                    }
                }
            }
            _ => self
                .replacements
                .push((self.range(raw), serde_json::to_string(candidate)?)),
        }
        Ok(())
    }

    fn range(&self, raw: &RawValue) -> Range<usize> {
        // The borrowed raw value points into the original script, including
        // when it was deserialized from another raw value's text.
        let start = raw.get().as_ptr() as usize - self.text.as_ptr() as usize;
        start..start + raw.get().len()
    }

    fn apply(mut self) -> String {
        let mut output = self.text.to_owned();
        self.replacements
            .sort_unstable_by_key(|(range, _)| range.start);
        for (range, replacement) in self.replacements.into_iter().rev() {
            output.replace_range(range, &replacement);
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ferrum_api::reaction::{Motion, Point};

    #[test]
    fn preserves_untouched_fields_and_inserts_missing_control() -> Result<(), Box<dyn Error>> {
        let text = r##"{
  "schema": "ferrum-reaction-v2",
  "initial": {"cdml_file": "initial.cdml"},
  "molecule_names": [{"text": "GAP", "x": 25.000, "y": 27.000, "size": 24}],
  "steps": [{"duration_ms": 100, "motions": [
    {"atom":"sugar/h4", "to": {"y": 1e2, "x": 0}, "kind":"move_atom"},
    {"atom":"sugar/h3", "to": {"x": 1, "y": 1}, "kind":"move_atom", "control": null}
  ]}]
}
"##;
        let original: ReactionDocument = serde_json::from_str(text)?;
        let mut candidate = original.clone();
        candidate.molecule_names[0].y = 28.0;
        if let Motion::MoveAtom { to, control, .. } = &mut candidate.steps[0].motions[0] {
            to.x = 24.0;
            *control = Some(Point { x: 1.0, y: 2.0 });
        }
        if let Motion::MoveAtom { control, .. } = &mut candidate.steps[0].motions[1] {
            *control = Some(Point { x: 3.0, y: 4.0 });
        }

        let updated = update_script(text, &original, &candidate)?;
        assert_eq!(
            updated,
            text.replace("27.000", "28.0")
                .replace(
                    r#""x": 0}, "kind":"move_atom"}"#,
                    r#""x": 24.0}, "kind":"move_atom", "control": {"x":1.0,"y":2.0}}"#
                )
                .replace("null", r#"{"x":3.0,"y":4.0}"#)
        );
        Ok(())
    }
}
