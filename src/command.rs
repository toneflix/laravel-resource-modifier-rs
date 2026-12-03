use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use laravel::console::{Console, clap};
use laravel::str::Str;

const RESOURCE_STUB: &str = include_str!("../stubs/resource.stub");
const COLLECTION_STUB: &str = include_str!("../stubs/resource-collection.stub");

/// Create a new modified resource.
#[derive(clap::Parser)]
#[command(name = "mod:resource")]
pub struct ResourceMakeCommand {
    /// The name of the resource, such as `UserResource` or `UserCollection`.
    name: String,
    /// Create the class even if the resource already exists.
    #[arg(short, long)]
    force: bool,
    /// Create a resource collection.
    #[arg(short, long)]
    collection: bool,
}

#[laravel::console::command]
impl ResourceMakeCommand {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let class = self.name.studly();

        if class.is_empty() || !class.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(laravel::Error::msg(format!(
                "resource name `{}` can only have letters and digits",
                self.name
            )));
        }

        let collection = self.collection || class.ends_with("Collection");
        let kind = if collection {
            "Resource collection"
        } else {
            "Resource"
        };

        let base = laravel::config().app.base_path.clone();
        let module = class.snake();
        let path = format!("src/http/resources/{module}.rs");
        let file = base.join(&path);

        if file.exists() && !self.force {
            return Err(laravel::Error::msg(format!("{kind} already exists.")));
        }

        let contents = stub(&base, collection)?.replace("{{ class }}", &class);

        fs::create_dir_all(file.parent().expect("the path has a directory"))?;
        fs::write(&file, contents)?;
        declare(&base.join("src/http/resources/mod.rs"), &module)?;

        console.success(format!("{kind} [{path}] created successfully."));
        console.info("Declare `pub mod resources;` in `src/http/mod.rs` if it isn't already.");

        Ok(())
    }
}

/// The application's own stub from `stubs/`, or the package's.
fn stub(base: &Path, collection: bool) -> std::io::Result<String> {
    let (name, fallback) = if collection {
        ("resource-collection.stub", COLLECTION_STUB)
    } else {
        ("resource.stub", RESOURCE_STUB)
    };
    let custom = base.join("stubs").join(name);

    if custom.exists() {
        return fs::read_to_string(custom);
    }

    Ok(fallback.to_owned())
}

/// Add `pub mod <module>;` to the resources `mod.rs`, creating it when missing.
fn declare(mod_file: &Path, module: &str) -> std::io::Result<()> {
    let line = format!("pub mod {module};");
    let existing = fs::read_to_string(mod_file).unwrap_or_default();

    if existing.lines().any(|existing| existing.trim() == line) {
        return Ok(());
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(mod_file)?;

    if !existing.is_empty() && !existing.ends_with('\n') {
        writeln!(file)?;
    }

    writeln!(file, "{line}")
}
