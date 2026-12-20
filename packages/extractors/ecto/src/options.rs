//! The built-in's inputs, read once from the definition ([`options`]) into the typed [`Options`] a composition is built
//! from: the only module that reads `inputs`, so each stage gets its part when it's created, never while it runs.

use anyhow::{Result, ensure};
use projections_extractor_sdk::strings;
use serde_json::Value;

/// The built-in's inputs. The default reads every `lib` directory's schemas and every `priv/<repo>/migrations`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// `inputs.paths`: the directories and files whose schemas are read, at least one, the part [`crate::files`]
    /// takes; `None` reads every `lib` directory's.
    pub paths: Option<Vec<String>>,
    /// `inputs.migrations`: the migration directories to apply, the part [`crate::migrations`] takes; `None` finds
    /// every `priv/<repo>/migrations`, and an empty list (`false`) applies none.
    pub migrations: Option<Vec<String>>,
}

/// The built-in's inputs, read from the definition, failing as the built-in does on an invalid one.
pub fn options(definition: &Value) -> Result<Options> {
    let inputs = &definition["inputs"];
    let paths = match inputs.get("paths") {
        None => None,
        Some(Value::String(path)) => Some(vec![path.clone()]),
        Some(value) => Some(strings(value, "inputs.paths")?),
    };
    if let Some(paths) = &paths {
        some_paths(paths)?;
    }
    let migrations = match inputs.get("migrations") {
        None | Some(Value::Bool(true)) => None,
        Some(Value::Bool(false)) => Some(vec![]),
        Some(Value::String(directory)) => Some(vec![directory.clone()]),
        Some(value) => Some(strings(value, "inputs.migrations")?),
    };
    Ok(Options { paths, migrations })
}

/// That `paths` names at least one directory or file, as `inputs.paths` must, and the files stage checks too.
pub(crate) fn some_paths(paths: &[String]) -> Result<()> {
    ensure!(!paths.is_empty(), "inputs.paths must name at least one directory or file");
    Ok(())
}
