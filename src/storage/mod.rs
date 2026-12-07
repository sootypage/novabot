use anyhow::{Context, Result};
use serde::{de::DeserializeOwned, Serialize};
use std::{
    env,
    fs,
    path::PathBuf,
};

/// Returns the directory where the bot executable is located.
fn bot_directory() -> Result<PathBuf> {
    let executable = env::current_exe()
        .context("Failed to determine the bot executable location")?;

    let directory = executable
        .parent()
        .context("Failed to determine the bot directory")?;

    Ok(directory.to_path_buf())
}

/// Returns the main storage directory.
///
/// Storage is always located beside the bot executable:
///
/// <bot directory>/storage/
pub fn storage_directory() -> Result<PathBuf> {
    Ok(bot_directory()?.join("storage"))
}

/// Returns the storage directory for a Discord server.
///
/// <bot directory>/storage/<guild_id>/
pub fn server_directory(guild_id: u64) -> Result<PathBuf> {
    Ok(storage_directory()?.join(guild_id.to_string()))
}

/// Makes sure the server storage directory exists.
pub fn ensure_server_directory(guild_id: u64) -> Result<PathBuf> {
    let directory = server_directory(guild_id)?;

    fs::create_dir_all(&directory)
        .with_context(|| {
            format!(
                "Failed to create server storage directory: {:?}",
                directory
            )
        })?;

    Ok(directory)
}

/// Returns the path to a file belonging to a server.
pub fn server_file(guild_id: u64, file_name: &str) -> Result<PathBuf> {
    let directory = ensure_server_directory(guild_id)?;

    Ok(directory.join(file_name))
}

/// Saves data as formatted JSON.
pub fn save_json<T>(
    guild_id: u64,
    file_name: &str,
    data: &T,
) -> Result<()>
where
    T: Serialize,
{
    let path = server_file(guild_id, file_name)?;

    let json = serde_json::to_string_pretty(data)
        .with_context(|| {
            format!("Failed to convert {} to JSON", file_name)
        })?;

    let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = fs::write(&temp, json).and_then(|()| fs::rename(&temp, &path));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.with_context(|| format!("Failed to replace storage file: {path:?}"))?;

    Ok(())
}

/// Loads data from a JSON file.
///
/// Returns `Ok(None)` when the file doesn't exist yet.
pub fn load_json<T>(
    guild_id: u64,
    file_name: &str,
) -> Result<Option<T>>
where
    T: DeserializeOwned,
{
    let path = server_file(guild_id, file_name)?;

    if !path.exists() {
        return Ok(None);
    }

    let contents = fs::read_to_string(&path)
        .with_context(|| {
            format!("Failed to read storage file: {:?}", path)
        })?;

    let data = serde_json::from_str::<T>(&contents)
        .with_context(|| {
            format!("Failed to parse storage file: {:?}", path)
        })?;

    Ok(Some(data))
}

/// Deletes a server storage file if it exists.
pub fn delete_file(
    guild_id: u64,
    file_name: &str,
) -> Result<()> {
    let path = server_file(guild_id, file_name)?;

    if path.exists() {
        fs::remove_file(&path)
            .with_context(|| {
                format!("Failed to delete storage file: {:?}", path)
            })?;
    }

    Ok(())
}
