use super::super::*;

#[test]
fn length_parser_converts_supported_units_to_points() {
    assert_eq!(parse_length_pt("24"), Some(24.0));
    assert_eq!(parse_length_pt("24pt"), Some(24.0));
    assert_eq!(parse_length_pt("24px"), Some(24.0));
    let centimetres = parse_length_pt("2.54cm").expect("centimetres convert to points");
    assert_eq!(parse_length_pt("25.4mm"), Some(72.0));
    let inches = parse_length_pt("1in").expect("inches convert to points");
    assert!((centimetres - inches).abs() < f64::EPSILON * 72.0);
    assert_eq!(inches, 72.0);
    assert_eq!(parse_length_pt("1e-6"), Some(1e-6));
    assert_eq!(parse_length_pt("1e2cm"), Some(100.0 * centimetres / 2.54));
    assert_eq!(parse_length_pt(" 2.54 cm "), Some(72.0));
    assert_eq!(parse_length_pt("24PX"), None);
    assert_eq!(parse_length_pt("24 em"), None);
    assert_eq!(parse_length_pt("NaNpt"), None);
    assert_eq!(parse_length_pt("1e308in"), None);
}

#[test]
fn cdml_centimetres_use_the_established_exact_v1_scale() {
    assert_eq!(parse_length_pt("1cm"), Some(CDML_POINTS_PER_CENTIMETRE_V1));
    let centimetres = CdmlLength::try_from_centimetres(2.54).expect("finite centimetres");
    let points = centimetres.as_scene_points().expect("representable points");
    assert_eq!(points.as_scene_points(), 72.0);
    assert_eq!(
        points.as_centimetres().expect("representable centimetres"),
        centimetres
    );
}

#[test]
fn cdml_unit_conversions_reject_nonfinite_and_overflowing_results() {
    assert_eq!(
        CdmlLength::try_from_centimetres(f64::NAN),
        Err(GeometryError::NonFiniteCoordinate)
    );
    assert_eq!(
        ScenePoints::try_from_scene_points(f64::INFINITY),
        Err(GeometryError::NonFiniteCoordinate)
    );
    assert_eq!(
        CdmlLength::try_from_centimetres(f64::MAX).and_then(CdmlLength::as_scene_points),
        Err(GeometryError::UnrepresentableGeometry)
    );
}
