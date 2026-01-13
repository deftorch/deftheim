use crate::error::Result;
use crate::commands::settings_operations::load_settings;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use std::path::PathBuf;
use chrono::{DateTime, Local};
use tokio::fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupInfo {
    pub id: String,
    pub description: String,
    pub timestamp: String,
    pub size: u64,
}

#[tauri::command]
pub async fn create_backup(description: Option<String>) -> Result<()> {
    tracing::info!("Creating backup: {:?}", description);

    // TODO: Create backup

    Ok(())
}

#[tauri::command]
pub async fn restore_backup(backup_id: String) -> Result<()> {
    tracing::info!("Restoring backup: {}", backup_id);

    // TODO: Restore from backup

    Ok(())
}

#[tauri::command]
pub async fn list_backups(app: AppHandle) -> Result<Vec<BackupInfo>> {
    tracing::info!("Listing backups");

    // Load settings to find backup path
    let settings = load_settings(app.clone())
        .await
        .map_err(|e| crate::error::AppError::Custom(format!("Failed to load settings: {}", e)))?;

    let backup_path = if settings.backup_path.is_empty() {
        // Default to app_data_dir/backups
        app.path()
            .app_data_dir()
            .map_err(|e| crate::error::AppError::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())))?
            .join("backups")
    } else {
        PathBuf::from(settings.backup_path)
    };

    if !backup_path.exists() {
        return Ok(vec![]);
    }

    let mut backups = Vec::new();
    // Use tokio::fs::read_dir for async I/O
    let mut entries = fs::read_dir(backup_path).await?;

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();

        if path.is_file() {
            // Get metadata async
            let metadata = entry.metadata().await?;

            // Try created() first, fallback to modified() for Linux compatibility
            let created = metadata.created().or_else(|_| metadata.modified())?;
            let timestamp: DateTime<Local> = created.into();

            let file_name = path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            // For now, use filename as ID and Description
            backups.push(BackupInfo {
                id: file_name.clone(),
                description: file_name,
                timestamp: timestamp.format("%Y-%m-%d %H:%M:%S").to_string(),
                size: metadata.len(),
            });
        }
    }

    // Sort backups by timestamp descending (newest first)
    backups.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    Ok(backups)
}
