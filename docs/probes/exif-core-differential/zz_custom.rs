use exif_core::audit::Category;
use exif_core::{StripPolicy, StripSpec};
#[test]
fn custom_gps_plus_jumbf() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["tests/fixtures/c2pa/signed_gps.jpg", "tests/fixtures/c2pa/signed.png"] {
        let b = std::fs::read(format!("{root}/{f}")).unwrap();
        let spec = StripPolicy::Gps.spec().include(Category::Jumbf);
        let out = exif_core::sanitize(&b, StripPolicy::Custom(spec)).map(|v| v.len());
        let legacy = crustyimg::metadata::clean_gps_legacy(&b).map(|v| v.len()).map_err(|e| e.to_string());
        let has = crustyimg::metadata::has_manifest(&exif_core::sanitize(&b, StripPolicy::Custom(spec)).unwrap());
        println!("CUSTOM {f} in={} gps+jumbf={out:?} manifest_after={has} legacy={legacy:?}", b.len());
    }
    let _ = StripSpec::none();
}
