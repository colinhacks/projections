//! The built-in's inputs, read once from the definition ([`options`]) into the typed [`Options`] a composition is built
//! from: the only module that reads `inputs`, so each stage gets its part when it's created, never while it runs.

use crate::{Command, MAX_COMMANDS, is_stable_id};
use anyhow::{Result, ensure};
use projections_extractor_sdk::array;
use serde_json::Value;
use std::collections::BTreeSet;

/// The built-in's inputs: the commands to run (`inputs.commands`), the part [`crate::commands`] takes. The default names
/// none, so it's for a composition that runs none of its own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub commands: Vec<Command>,
}

/// The built-in's inputs, read from the definition, failing as the built-in does on an invalid one.
pub fn options(definition: &Value) -> Result<Options> {
    Ok(Options {
        commands: read_commands(&definition["inputs"])?,
    })
}

/// Reads `inputs.commands`: 1 to [`MAX_COMMANDS`] commands with distinct IDs, each read in order ([`Command::read`],
/// with a duplicate ID the error before the rest of its command). The first that isn't valid is the error.
pub fn read_commands(inputs: &Value) -> Result<Vec<Command>> {
    let commands = array(&inputs["commands"], "inputs.commands")?;
    ensure!(
        !commands.is_empty() && commands.len() <= MAX_COMMANDS,
        "inputs.commands must contain 1–{MAX_COMMANDS} commands"
    );
    let mut seen = BTreeSet::new();
    commands
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let id = Command::read_id(value, index)?;
            ensure!(seen.insert(id), "Duplicate command-output command ID: {id}");
            Command::read(value, index)
        })
        .collect()
}

/// That `commands` are what `inputs.commands` must be, failing as [`read_commands`] does: 1 to [`MAX_COMMANDS`], with
/// distinct stable IDs, each labelled and with a nonempty argv without NULs, checked in order.
pub(crate) fn check_commands(commands: &[Command]) -> Result<()> {
    ensure!(
        !commands.is_empty() && commands.len() <= MAX_COMMANDS,
        "inputs.commands must contain 1–{MAX_COMMANDS} commands"
    );
    let text = |value: &str| !value.trim().is_empty() && !value.contains('\0');
    let mut seen = BTreeSet::new();
    for (index, command) in commands.iter().enumerate() {
        ensure!(text(&command.id), "command.id must be a nonempty string without NULs");
        ensure!(is_stable_id(&command.id), "inputs.commands[{index}].id must be a stable name");
        ensure!(
            seen.insert(command.id.as_str()),
            "Duplicate command-output command ID: {}",
            command.id
        );
        ensure!(text(&command.label), "command.label must be a nonempty string without NULs");
        ensure!(
            !command.argv.is_empty() && command.argv.iter().all(|argument| !argument.is_empty() && !argument.contains('\0')),
            "command must be a nonempty argv array without NULs"
        );
    }
    Ok(())
}
