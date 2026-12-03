use astroraw_core::metadata::resolver::MetadataResolver;
use astroraw_models::{FrameType, RawMetadata, SessionMetadata};

fn make_raw_meta() -> RawMetadata {
    RawMetadata {
        camera_make: Some("Canon".to_string()),
        camera_model: Some("EOS 600D".to_string()),
        exposure_time: Some(120.0),
        iso_speed: Some(800),
        bit_depth: Some(14),
        bayer_pattern: Some("RGGB".to_string()),
        width: Some(5202),
        height: Some(3464),
        ..Default::default()
    }
}

#[test]
fn resolves_mandatory_keywords() {
    let session = SessionMetadata::default();
    let raw = make_raw_meta();
    let resolver = MetadataResolver::new(&session, raw, "test.CR2");
    let resolved = resolver.resolve(None, None);

    let keywords: Vec<&str> = resolved
        .header
        .records
        .iter()
        .map(|r| r.keyword.as_str())
        .collect();
    assert!(keywords.contains(&"SIMPLE"));
    assert!(keywords.contains(&"BITPIX"));
    assert!(keywords.contains(&"NAXIS"));
    assert!(keywords.contains(&"NAXIS1"));
    assert!(keywords.contains(&"NAXIS2"));
    assert!(keywords.contains(&"EXTEND"));
}

#[test]
fn resolves_camera_and_exposure() {
    let session = SessionMetadata::default();
    let raw = make_raw_meta();
    let resolver = MetadataResolver::new(&session, raw, "test.CR2");
    let resolved = resolver.resolve(None, None);

    let instrume = resolved
        .header
        .records
        .iter()
        .find(|r| r.keyword == "INSTRUME");
    assert!(instrume.is_some());

    let exptime = resolved
        .header
        .records
        .iter()
        .find(|r| r.keyword == "EXPTIME");
    assert!(exptime.is_some());
}

#[test]
fn cli_frame_type_overrides_session() {
    let session = SessionMetadata {
        frame_type: Some(FrameType::Light),
        ..Default::default()
    };
    let raw = make_raw_meta();
    let resolver = MetadataResolver::new(&session, raw, "test.CR2");
    let resolved = resolver.resolve(Some(FrameType::Dark), None);

    let imagetyp = resolved
        .header
        .records
        .iter()
        .find(|r| r.keyword == "IMAGETYP");
    assert!(imagetyp.is_some());
    if let astroraw_models::FitsValue::Str(ref v) = imagetyp.unwrap().value {
        assert_eq!(v, "DARK");
    }
}

#[test]
fn cli_object_overrides_session() {
    let session = SessionMetadata {
        object: Some("M31".to_string()),
        ..Default::default()
    };
    let raw = make_raw_meta();
    let resolver = MetadataResolver::new(&session, raw, "test.CR2");
    let resolved = resolver.resolve(None, Some("NGC 7000"));

    let object = resolved
        .header
        .records
        .iter()
        .find(|r| r.keyword == "OBJECT");
    assert!(object.is_some());
    if let astroraw_models::FitsValue::Str(ref v) = object.unwrap().value {
        assert_eq!(v, "NGC 7000");
    }
}

#[test]
fn missing_exptime_generates_warning() {
    let session = SessionMetadata::default();
    let raw = RawMetadata {
        camera_model: Some("EOS 600D".to_string()),
        width: Some(100),
        height: Some(100),
        ..Default::default()
    };
    let resolver = MetadataResolver::new(&session, raw, "test.CR2");
    let resolved = resolver.resolve(None, None);

    assert!(resolved.warnings.iter().any(|w| w.contains("EXPTIME")));
}

fn focallen(resolved: &astroraw_core::metadata::resolver::ResolvedMetadata) -> Option<f64> {
    resolved
        .header
        .records
        .iter()
        .find(|r| r.keyword == "FOCALLEN")
        .and_then(|r| match r.value {
            astroraw_models::FitsValue::Float(f) => Some(f),
            _ => None,
        })
}

#[test]
fn warns_when_focal_length_only_comes_from_exif() {
    // A DSLR on a telescope often reports a bogus lens focal length (e.g. 50 mm via T-ring).
    let session = SessionMetadata::default();
    let raw = RawMetadata {
        focal_length: Some(50.0),
        ..make_raw_meta()
    };
    let resolved = MetadataResolver::new(&session, raw, "test.CR2").resolve(None, None);

    assert_eq!(focallen(&resolved), Some(50.0));
    assert!(
        resolved
            .warnings
            .iter()
            .any(|w| w.contains("FOCALLEN") && w.contains("50")),
        "expected FOCALLEN warning, got {:?}",
        resolved.warnings
    );
}

#[test]
fn no_focal_length_warning_when_set_in_session() {
    let session: SessionMetadata = serde_json::from_str(
        r#"{ "schema_version": "1.0", "equipment": { "focal_length": 1000.0, "aperture": 200.0 } }"#,
    )
    .unwrap();
    let raw = RawMetadata {
        focal_length: Some(50.0),
        ..make_raw_meta()
    };
    let resolved = MetadataResolver::new(&session, raw, "test.CR2").resolve(None, None);

    assert_eq!(focallen(&resolved), Some(1000.0));
    assert!(
        !resolved.warnings.iter().any(|w| w.contains("FOCALLEN")),
        "unexpected warning: {:?}",
        resolved.warnings
    );
}
