//! The factories work as their inputs do: a stage made by hand keeps the invariants the definition's inputs have.

use projections_extractor_ecto::{Pipeline, entities, extract, files, migrations, options, schemas_stage};
use projections_extractor_sdk::testing;
use serde_json::json;

#[test]
fn the_files_stage_needs_a_path_as_inputs_paths_does() {
    let root = tempfile::tempdir().unwrap();
    let definition = json!({"id": "db", "extractor": "ecto-schema", "inputs": {}});
    let cx = testing::context(root.path(), definition).with_files(vec![]);
    let by_hand = Pipeline::from(vec![files(Some(vec![])), schemas_stage(), migrations(None), entities()]);
    let failure = extract(&cx, |_| by_hand).unwrap_err();
    let input = options(&json!({"inputs": {"paths": []}})).unwrap_err();
    assert_eq!(format!("{failure:#}"), format!("{input:#}"));
}
