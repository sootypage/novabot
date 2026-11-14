use anyhow::{Context, Result};
use serde::{de::DeserializeOwned, Serialize};
use std::{env, fs, path::PathBuf};

// Shared by synchronous economy/level transactions and their dashboard forms.
// Never hold this guard across a network request or .await.
static TRANSACTION_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
pub struct TestStores(pub Vec<u64>);
#[cfg(test)]
impl TestStores {
    pub fn new(count: usize) -> Self {
        Self(
            (0..count)
                .map(|_| (1u64 << 63) | fastrand::u64(1..(1u64 << 62)))
                .collect(),
        )
    }
}
#[cfg(test)]
impl Drop for TestStores {
    fn drop(&mut self) {
        if let Ok(root) = storage_directory() {
            for id in &self.0 {
                let folder = root.join(id.to_string());
                // Only remove the high-ID test directory directly inside storage.
                if *id >= (1u64 << 63) && folder.parent() == Some(root.as_path()) {
                    let _ = fs::remove_dir_all(folder);
                }
            }
        }
    }
}

pub fn transaction_lock() -> Result<std::sync::MutexGuard<'static, ()>> {
    TRANSACTION_LOCK
        .lock()
        .map_err(|_| anyhow::anyhow!("Storage transaction lock is unavailable"))
}

pub fn save_json_atomic<T: Serialize>(guild_id: u64, name: &str, data: &T) -> Result<()> {
    use std::io::Write;
    let path = server_file(guild_id, name)?;
    let temporary = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let result = (|| -> Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(&serde_json::to_vec_pretty(data)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

/// Returns the directory where the bot executable is located.
fn bot_directory() -> Result<PathBuf> {
    let executable =
        env::current_exe().context("Failed to determine the bot executable location")?;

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
        .with_context(|| format!("Failed to create server storage directory: {:?}", directory))?;

    Ok(directory)
}

/// Returns the path to a file belonging to a server.
pub fn server_file(guild_id: u64, file_name: &str) -> Result<PathBuf> {
    let directory = ensure_server_directory(guild_id)?;

    Ok(directory.join(file_name))
}

/// Saves data as formatted JSON.
pub fn save_json<T>(guild_id: u64, file_name: &str, data: &T) -> Result<()>
where
    T: Serialize,
{
    let path = server_file(guild_id, file_name)?;

    let json = serde_json::to_string_pretty(data)
        .with_context(|| format!("Failed to convert {} to JSON", file_name))?;

    fs::write(&path, json).with_context(|| format!("Failed to write storage file: {:?}", path))?;

    Ok(())
}

/// Loads data from a JSON file.
///
/// Returns `Ok(None)` when the file doesn't exist yet.
pub fn load_json<T>(guild_id: u64, file_name: &str) -> Result<Option<T>>
where
    T: DeserializeOwned,
{
    let path = server_file(guild_id, file_name)?;

    if !path.exists() {
        return Ok(None);
    }

    let contents = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read storage file: {:?}", path))?;

    let data = serde_json::from_str::<T>(&contents)
        .with_context(|| format!("Failed to parse storage file: {:?}", path))?;

    Ok(Some(data))
}

/// Deletes a server storage file if it exists.
pub fn delete_file(guild_id: u64, file_name: &str) -> Result<()> {
    let path = server_file(guild_id, file_name)?;

    if path.exists() {
        fs::remove_file(&path)
            .with_context(|| format!("Failed to delete storage file: {:?}", path))?;
    }

    Ok(())
}
