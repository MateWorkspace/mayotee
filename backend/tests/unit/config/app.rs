#[test]
fn app_metadata_matches_the_compiled_package() {
    let info = backend::config::app::load();
    assert_eq!(info.name, env!("CARGO_PKG_NAME"));
    assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
}
