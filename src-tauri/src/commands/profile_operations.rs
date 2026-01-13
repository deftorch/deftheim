use crate::{error::{Result, AppError}, models::Profile, state::AppState};
use tauri::State;
use std::io::{Read, Write};
use base64::{Engine as _, engine::general_purpose};
use flate2::write::GzEncoder;
use flate2::read::GzDecoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use rusqlite::Connection;

#[derive(Debug, Serialize, Deserialize)]
struct ProfileManifest {
    name: String,
    mods: Vec<ProfileModEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct ProfileModEntry {
    name: String, // Full name: Team-Name-Version
    enabled: bool,
}

#[tauri::command]
pub async fn create_profile(state: State<'_, AppState>, name: String) -> Result<Profile> {
    tracing::info!("Creating profile: {}", name);
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let profile = Profile {
        id: id.clone(),
        name: name.clone(),
        description: String::new(),
        icon: String::new(),
        color: String::new(),
        mods: vec![],
        active: false,
        created: now.clone(),
        last_used: now.clone(),
        play_time: 0,
    };

    let conn = state.db.lock().map_err(|_| AppError::Custom("DB lock poisoned".to_string()))?;
    conn.execute(
        "INSERT INTO profiles (id, name, description, icon, color, active, created, last_used, play_time)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        (
            &profile.id,
            &profile.name,
            &profile.description,
            &profile.icon,
            &profile.color,
            false,
            &profile.created,
            &profile.last_used,
            profile.play_time
        ),
    )?;

    Ok(profile)
}

#[tauri::command]
pub async fn update_profile(state: State<'_, AppState>, id: String, updates: serde_json::Value) -> Result<()> {
    tracing::info!("Updating profile: {}", id);
    let conn = state.db.lock().map_err(|_| AppError::Custom("DB lock poisoned".to_string()))?;
    update_profile_db(&conn, &id, &updates)
}

fn update_profile_db(conn: &Connection, id: &str, updates: &serde_json::Value) -> Result<()> {
    let updates_obj = updates.as_object().ok_or_else(|| AppError::Custom("Updates must be a JSON object".to_string()))?;

    // Check if profile exists and get current values
    let mut stmt = conn.prepare("SELECT name, description, icon, color, active, last_used, play_time FROM profiles WHERE id = ?1")?;

    let mut current_values = stmt.query_row([id], |row| {
        Ok((
            row.get::<_, String>(0)?, // name
            row.get::<_, String>(1)?, // description
            row.get::<_, String>(2)?, // icon
            row.get::<_, String>(3)?, // color
            row.get::<_, bool>(4)?,   // active
            row.get::<_, String>(5)?, // last_used
            row.get::<_, i64>(6)?,    // play_time
        ))
    }).map_err(|_| AppError::ProfileNotFound(id.to_string()))?;

    // Update values based on input
    if let Some(val) = updates_obj.get("name").and_then(|v| v.as_str()) {
        current_values.0 = val.to_string();
    }
    if let Some(val) = updates_obj.get("description").and_then(|v| v.as_str()) {
        current_values.1 = val.to_string();
    }
    if let Some(val) = updates_obj.get("icon").and_then(|v| v.as_str()) {
        current_values.2 = val.to_string();
    }
    if let Some(val) = updates_obj.get("color").and_then(|v| v.as_str()) {
        current_values.3 = val.to_string();
    }
    if let Some(val) = updates_obj.get("active").and_then(|v| v.as_bool()) {
        current_values.4 = val;
    }
    if let Some(val) = updates_obj.get("lastUsed").or(updates_obj.get("last_used")).and_then(|v| v.as_str()) {
        current_values.5 = val.to_string();
    }
    if let Some(val) = updates_obj.get("playTime").or(updates_obj.get("play_time")) {
        if let Some(i) = val.as_i64() {
             current_values.6 = i;
        } else if let Some(u) = val.as_u64() {
             current_values.6 = u as i64;
        }
    }

    conn.execute(
        "UPDATE profiles SET name=?1, description=?2, icon=?3, color=?4, active=?5, last_used=?6, play_time=?7 WHERE id=?8",
        (
            &current_values.0,
            &current_values.1,
            &current_values.2,
            &current_values.3,
            current_values.4,
            &current_values.5,
            current_values.6,
            id
        ),
    )?;

    Ok(())
}

#[tauri::command]
pub async fn delete_profile(id: String) -> Result<()> {
    tracing::info!("Deleting profile: {}", id);

    // TODO: Implement profile deletion

    Ok(())
}

#[tauri::command]
pub async fn switch_profile(id: String) -> Result<()> {
    tracing::info!("Switching to profile: {}", id);

    // TODO: Implement profile switching
    // 1. Disable current profile mods
    // 2. Enable new profile mods
    // 3. Update database

    Ok(())
}

#[tauri::command]
pub async fn list_profiles(state: State<'_, AppState>) -> Result<Vec<Profile>> {
    tracing::info!("Listing profiles");
    let conn = state.db.lock().map_err(|_| AppError::Custom("DB lock poisoned".to_string()))?;
    let mut stmt = conn.prepare("SELECT id, name, description, icon, color, active, created, last_used, play_time FROM profiles")?;

    let rows = stmt.query_map([], |row| {
        Ok(Profile {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            icon: row.get(3)?,
            color: row.get(4)?,
            active: row.get(5)?,
            created: row.get(6)?,
            last_used: row.get(7)?,
            play_time: row.get(8)?,
            mods: vec![], // TODO: Load mods for each profile if needed
        })
    })?;

    let mut profiles = Vec::new();
    for row in rows {
        profiles.push(row?);
    }

    Ok(profiles)
}

#[tauri::command]
pub async fn export_profile_to_code(state: State<'_, AppState>, profile_id: String) -> Result<String> {
    tracing::info!("Exporting profile: {}", profile_id);
    let conn = state.db.lock().map_err(|_| AppError::Custom("DB lock poisoned".to_string()))?;

    // Get profile name
    let profile_name: String = conn.query_row(
        "SELECT name FROM profiles WHERE id = ?1",
        [&profile_id],
        |row| row.get(0),
    )?;

    // Get mods
    let mut stmt = conn.prepare("SELECT mod_id, enabled, version FROM profile_mods WHERE profile_id = ?1")?;
    let mod_rows = stmt.query_map([&profile_id], |row| {
        let mod_id: String = row.get(0)?;
        let enabled: bool = row.get(1)?;
        let _version: String = row.get(2)?; // Not using version in simple export yet, assuming mod_id has it or handled
        Ok(ProfileModEntry {
            name: mod_id, // This should be full name like Team-Name-Version
            enabled,
        })
    })?;

    let mut mods = Vec::new();
    for m in mod_rows {
        mods.push(m?);
    }

    let manifest = ProfileManifest {
        name: profile_name,
        mods,
    };

    let json = serde_json::to_string(&manifest).map_err(|e| AppError::Custom(e.to_string()))?;

    // Gzip
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(json.as_bytes())?;
    let compressed = encoder.finish()?;

    // Base64
    let code = general_purpose::STANDARD.encode(compressed);

    Ok(code)
}

#[tauri::command]
pub async fn import_profile_from_code(state: State<'_, AppState>, code: String, new_name: String) -> Result<Profile> {
    tracing::info!("Importing profile from code...");

    // Decode Base64
    let compressed = general_purpose::STANDARD.decode(&code).map_err(|e| AppError::Custom(format!("Base64 decode failed: {}", e)))?;

    // Gunzip
    let mut decoder = GzDecoder::new(&compressed[..]);
    let mut json = String::new();
    decoder.read_to_string(&mut json)?;

    // Parse JSON
    let manifest: ProfileManifest = serde_json::from_str(&json).map_err(|e| AppError::Custom(format!("JSON parse failed: {}", e)))?;

    // Create Profile
    let mut new_profile = create_profile(state.clone(), new_name).await?;

    // Add mods to profile_mods
    // Also trigger install? Ideally yes, but install_mod requires repository path etc.
    // For now we just populate the database. The user might need to "Sync" or "Update All".
    // Or we can assume we need to trigger installs.

    // To properly install, we need to know repository path, which is in settings.
    // Since we don't have settings passed here easily without reading DB or args,
    // we will just register the mods in the profile.
    // The frontend should probably trigger "Sync Profile" or "Install Missing Mods" after import.

    let conn = state.db.lock().map_err(|_| AppError::Custom("DB lock poisoned".to_string()))?;

    for mod_entry in manifest.mods {
        // mod_entry.name is "Team-Name-Version"
        // Insert into profile_mods
        conn.execute(
            "INSERT OR REPLACE INTO profile_mods (profile_id, mod_id, enabled, version) VALUES (?1, ?2, ?3, ?4)",
            (&new_profile.id, &mod_entry.name, mod_entry.enabled, "0.0.0"), // TODO: Parse version from name
        )?;
    }

    Ok(new_profile)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use serde_json::json;

    fn setup_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        // Create profiles table (simplified schema for test)
        conn.execute(
            "CREATE TABLE profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL,
                icon TEXT NOT NULL,
                color TEXT NOT NULL,
                active BOOLEAN NOT NULL DEFAULT 0,
                created TEXT NOT NULL,
                last_used TEXT NOT NULL,
                play_time INTEGER NOT NULL DEFAULT 0
            )",
            [],
        ).unwrap();
        conn
    }

    #[test]
    fn test_update_profile_db() {
        let conn = setup_db();
        let id = "test-id";

        // Insert initial profile
        conn.execute(
            "INSERT INTO profiles (id, name, description, icon, color, active, created, last_used, play_time)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            (
                id,
                "Old Name",
                "Old Desc",
                "icon",
                "red",
                false,
                "2023-01-01",
                "2023-01-01",
                100
            ),
        ).unwrap();

        // Update with various fields, including camelCase
        let updates = json!({
            "name": "New Name",
            "active": true,
            "playTime": 200,
            "lastUsed": "2023-01-02",
            "description": "New Desc"
        });

        update_profile_db(&conn, id, &updates).expect("Update failed");

        // Verify
        let mut stmt = conn.prepare("SELECT name, description, active, play_time, last_used FROM profiles WHERE id = ?").unwrap();
        let row = stmt.query_row([id], |row| {
             Ok((
                 row.get::<_, String>(0)?,
                 row.get::<_, String>(1)?,
                 row.get::<_, bool>(2)?,
                 row.get::<_, i64>(3)?,
                 row.get::<_, String>(4)?
             ))
        }).unwrap();

        assert_eq!(row.0, "New Name");
        assert_eq!(row.1, "New Desc");
        assert_eq!(row.2, true);
        assert_eq!(row.3, 200);
        assert_eq!(row.4, "2023-01-02");
    }

    #[test]
    fn test_update_profile_partial() {
        let conn = setup_db();
        let id = "test-id-2";

        // Insert initial profile
        conn.execute(
            "INSERT INTO profiles (id, name, description, icon, color, active, created, last_used, play_time)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            (
                id,
                "Name",
                "Desc",
                "icon",
                "color",
                false,
                "now",
                "now",
                0
            ),
        ).unwrap();

        // Partial update (only color)
        let updates = json!({
            "color": "blue"
        });

        update_profile_db(&conn, id, &updates).expect("Update failed");

        // Verify
        let color: String = conn.query_row("SELECT color FROM profiles WHERE id = ?", [id], |r| r.get(0)).unwrap();
        let name: String = conn.query_row("SELECT name FROM profiles WHERE id = ?", [id], |r| r.get(0)).unwrap();

        assert_eq!(color, "blue");
        assert_eq!(name, "Name"); // Unchanged
    }
}
