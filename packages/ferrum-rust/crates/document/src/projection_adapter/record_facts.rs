//! Decode typed CDML attribute values for the immutable projection.

use ferrum_document_projection::{
    DocumentHaworthPositionV1, DrawingStandardV1, FontFactsV1, NonZeroFiniteV1, Point3V1,
    PositiveFiniteV1, PresentationLengthV1, ProjectionError, ProjectionIssueCodeV1,
    ProjectionIssueV1, Rgb24V1, TransparentOrRgb24V1, VisibilityV1,
};

use crate::{TypedClass, TypedRecord};

const POINTS_PER_CENTIMETRE: f64 = 72.0 / 2.54;

pub(crate) fn point(record: &TypedRecord) -> Result<Point3V1, ProjectionError> {
    Point3V1::new(
        coordinate(record, "x")?,
        coordinate(record, "y")?,
        record
            .attribute("z")
            .map(|_| coordinate(record, "z"))
            .transpose()?
            .unwrap_or(0.0),
    )
}
fn coordinate(record: &TypedRecord, field: &'static str) -> Result<f64, ProjectionError> {
    let value = record
        .attribute(field)
        .ok_or_else(|| ProjectionError::InvalidValue {
            context: context(record),
            field,
            value: "<absent>".to_owned(),
        })?;
    let (raw, scale) = value
        .strip_suffix("cm")
        .map(|raw| (raw, POINTS_PER_CENTIMETRE))
        .unwrap_or((value, 1.0));
    raw.parse::<f64>()
        .map(|value| value * scale)
        .map_err(|_| ProjectionError::InvalidValue {
            context: context(record),
            field,
            value: value.to_owned(),
        })
}
pub(super) fn optional_scalar<T: std::str::FromStr>(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Option<T> {
    let value = record.attribute(field)?;
    match value.parse() {
        Ok(value) => Some(value),
        Err(_) => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                format!("{field} value {value:?} is invalid"),
            ));
            None
        }
    }
}
pub(super) fn font_facts(
    record: &TypedRecord,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<FontFactsV1, ProjectionError> {
    Ok(FontFactsV1::new(
        record.attribute("family").map(str::to_owned),
        optional_positive(record, "size", issues)?,
        optional_color(record, "color", issues)?,
    ))
}
pub(super) fn drawing_standard(
    record: &TypedRecord,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<DrawingStandardV1, ProjectionError> {
    let atom_standard = record.children_of(TypedClass::StandardAtom).next();
    let bond_standard = record.children_of(TypedClass::StandardBond).next();
    Ok(DrawingStandardV1::new(
        optional_positive(record, "line_width", issues)?,
        bond_standard
            .map(|bond| optional_positive(bond, "width", issues))
            .transpose()?
            .flatten(),
        bond_standard
            .map(|bond| optional_positive(bond, "wedge-width", issues))
            .transpose()?
            .flatten(),
        bond_standard
            .map(|bond| optional_ratio(bond, "double-ratio", issues))
            .transpose()?
            .flatten(),
        optional_positive(record, "font_size", issues)?,
        record.attribute("font_family").map(str::to_owned),
        optional_color(record, "line_color", issues)?,
        atom_standard.and_then(|atom| optional_visibility(atom, "show_hydrogens", issues)),
        optional_transparent_color(record, "area_color", issues)?,
    ))
}

fn optional_ratio(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<Option<PositiveFiniteV1>, ProjectionError> {
    let value = optional_positive(record, field, issues)?;
    if value.is_some_and(|value| value.value() > 1.0) {
        issues.push(projection_issue_from_record_v1(
            ProjectionIssueCodeV1::InvalidPresentationFact,
            record,
            format!("{field} must be at most 1"),
        ));
        return Ok(None);
    }
    Ok(value)
}

pub(super) fn optional_signed_spacing(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Option<NonZeroFiniteV1> {
    let value = record.attribute(field)?;
    let number = value
        .strip_suffix("px")
        .unwrap_or(value)
        .parse::<f64>()
        .ok();
    let spacing = number.and_then(NonZeroFiniteV1::new);
    if spacing.is_none() {
        issues.push(projection_issue_from_record_v1(
            ProjectionIssueCodeV1::InvalidPresentationFact,
            record,
            format!("{field} must be finite and non-zero"),
        ));
    }
    spacing
}
pub(super) fn optional_positive(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<Option<PositiveFiniteV1>, ProjectionError> {
    let Some(value) = record.attribute(field) else {
        return Ok(None);
    };
    match PresentationLengthV1::parse(value) {
        Some(value) => Ok(Some(value.value())),
        None => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                format!("{field} must be positive and finite"),
            ));
            Ok(None)
        }
    }
}

pub(super) fn optional_color(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<Option<Rgb24V1>, ProjectionError> {
    let Some(value) = record.attribute(field) else {
        return Ok(None);
    };
    match Rgb24V1::new(value) {
        Some(value) => Ok(Some(value)),
        None => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                format!("{field} must be #rgb or #rrggbb"),
            ));
            Ok(None)
        }
    }
}

pub(super) fn optional_transparent_color(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Result<Option<TransparentOrRgb24V1>, ProjectionError> {
    let Some(value) = record.attribute(field) else {
        return Ok(None);
    };
    match TransparentOrRgb24V1::new(value) {
        Some(value) => Ok(Some(value)),
        None => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                format!("{field} must be empty, none, #rgb, or #rrggbb"),
            ));
            Ok(None)
        }
    }
}

pub(super) fn optional_visibility(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Option<VisibilityV1> {
    let value = record.attribute(field)?;
    match VisibilityV1::parse(value) {
        Some(value) => Some(value),
        None => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                format!("{field} must be one of 0,false,no,off,1,true,yes,on"),
            ));
            None
        }
    }
}

pub(super) fn optional_positive_integer(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Option<u64> {
    let value = record.attribute(field)?;
    match value.parse::<u64>().ok().filter(|value| *value > 0) {
        Some(number) if number.to_string() == value => Some(number),
        _ => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                format!("{field} must be a canonical positive decimal integer"),
            ));
            None
        }
    }
}

pub(super) fn optional_bool(
    record: &TypedRecord,
    field: &'static str,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Option<bool> {
    match optional_visibility(record, field, issues) {
        Some(VisibilityV1::Enabled) => Some(true),
        Some(VisibilityV1::Disabled) => Some(false),
        None => None,
    }
}

pub(super) fn optional_haworth_position(
    record: &TypedRecord,
    issues: &mut Vec<ProjectionIssueV1>,
) -> Option<DocumentHaworthPositionV1> {
    match record.attribute("haworth_position") {
        Some("front") => Some(DocumentHaworthPositionV1::Front),
        Some("back") => Some(DocumentHaworthPositionV1::Back),
        Some(_) => {
            issues.push(projection_issue_from_record_v1(
                ProjectionIssueCodeV1::InvalidPresentationFact,
                record,
                "haworth_position must be front or back",
            ));
            None
        }
        None => None,
    }
}
pub(super) fn context(record: &TypedRecord) -> String {
    format!("{} at {}", record.class().name(), record.path())
}

pub(super) fn projection_issue_from_record_v1(
    code: ProjectionIssueCodeV1,
    record: &TypedRecord,
    detail: impl Into<String>,
) -> ProjectionIssueV1 {
    ProjectionIssueV1::try_new(code, record.path().to_string(), detail.into())
        .expect("typed record paths are nonempty structural locations")
}
