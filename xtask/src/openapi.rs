//! OpenAPI generation task.

use std::path::Path;

const OUTPUT: &str = "openapi/openapi.json";

/// Generates `openapi/openapi.json`, or verifies it with `check`.
pub fn generate(check: bool) -> Result<(), String> {
    let document = hostmetrics_server::document_json()?;
    let expected = format!("{document}\n");
    let path = Path::new(OUTPUT);

    if check {
        let current = std::fs::read_to_string(path)
            .map_err(|error| format!("read {}: {error}", path.display()))?;
        if current != expected {
            return Err(format!(
                "{} is out of date; run `cargo xtask openapi` and commit the result",
                path.display()
            ));
        }
        println!("{} is up to date", path.display());
        return Ok(());
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("create {}: {error}", parent.display()))?;
    }
    std::fs::write(path, expected).map_err(|error| format!("write {}: {error}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}
