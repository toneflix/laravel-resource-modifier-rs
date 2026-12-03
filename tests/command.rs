use std::fs;
use std::path::Path;

use laravel::testing::prelude::*;
use resource_modifier::ResourceModifierServiceProvider;
use tempfile::TempDir;

fn create(base: &Path) -> Application {
    let base = base.to_path_buf();

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(ResourceModifierServiceProvider);
        })
        .with_config(move |config, _| config.app.base_path = base)
        .create()
}

fn read(base: &Path, path: &str) -> String {
    fs::read_to_string(base.join(path)).unwrap()
}

#[laravel::test]
async fn can_create_modified_resource() {
    let dir = TempDir::new().unwrap();
    let app = create(dir.path());

    app.command("mod:resource XyzResource")
        .await
        .assert_successful();

    let file = read(dir.path(), "src/http/resources/xyz_resource.rs");

    assert!(file.contains("pub struct XyzResource<T>(pub T);"));
    assert!(file.contains("impl<T: Serialize> JsonResource for XyzResource<T>"));
    assert_eq!(
        read(dir.path(), "src/http/resources/mod.rs"),
        "pub mod xyz_resource;\n"
    );
}

#[laravel::test]
async fn can_create_modified_resource_collection() {
    let dir = TempDir::new().unwrap();
    let app = create(dir.path());

    app.command("mod:resource XyzCollection")
        .await
        .assert_successful();
    app.command("mod:resource Xyz --collection")
        .await
        .assert_successful();

    assert!(
        read(dir.path(), "src/http/resources/xyz_collection.rs")
            .contains("impl CollectsResources for XyzCollection")
    );
    assert!(
        read(dir.path(), "src/http/resources/xyz.rs").contains("impl CollectsResources for Xyz")
    );
    assert_eq!(
        read(dir.path(), "src/http/resources/mod.rs"),
        "pub mod xyz_collection;\npub mod xyz;\n"
    );
}

#[laravel::test]
async fn an_existing_resource_is_kept_unless_forced() {
    let dir = TempDir::new().unwrap();
    let app = create(dir.path());
    let path = dir.path().join("src/http/resources/xyz_resource.rs");

    app.command("mod:resource XyzResource")
        .await
        .assert_successful();
    fs::write(&path, "// edited").unwrap();

    app.command("mod:resource XyzResource")
        .await
        .assert_failed();
    assert_eq!(fs::read_to_string(&path).unwrap(), "// edited");

    app.command("mod:resource XyzResource --force")
        .await
        .assert_successful();
    assert!(fs::read_to_string(&path).unwrap().contains("XyzResource"));
    assert_eq!(
        read(dir.path(), "src/http/resources/mod.rs"),
        "pub mod xyz_resource;\n"
    );
}

#[laravel::test]
async fn a_stub_in_the_application_overrides_the_package_stub() {
    let dir = TempDir::new().unwrap();
    let app = create(dir.path());

    fs::create_dir_all(dir.path().join("stubs")).unwrap();
    fs::write(
        dir.path().join("stubs/resource.stub"),
        "pub struct {{ class }};\n",
    )
    .unwrap();

    app.command("mod:resource XyzResource")
        .await
        .assert_successful();

    assert_eq!(
        read(dir.path(), "src/http/resources/xyz_resource.rs"),
        "pub struct XyzResource;\n"
    );
}
