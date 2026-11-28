use std::path::Path;

use eyre::{eyre, Context};
use tauri::{command, AppHandle};

use super::{frontend, AnyFileKind};
use crate::{state::ManagerExt, util::cmd::Result};

#[command]
pub fn get_config_files(app: AppHandle) -> Result<Vec<frontend::File>> {
    let mut manager = app.lock_manager();
    let profile = manager.active_profile_mut();

    profile.refresh_config();

    Ok(profile.config_cache.to_frontend())
}

#[command]
pub fn set_config_entry(
    file: &Path,
    section: &str,
    entry: &str,
    value: frontend::Value,
    app: AppHandle,
) -> Result<()> {
    let mut manager = app.lock_manager();

    let profile = manager.active_profile_mut();
    let file = profile.config_cache.find_file(file)?;

    match &mut file.kind {
        AnyFileKind::BepInEx(file) => file.find_entry(section, entry)?.set(value),
        AnyFileKind::GDWeave(file) => file.set(entry, value),
        _ => return Err(eyre!("unsupported for this format").into()),
    }?;

    file.write(&profile.path).context("failed to write file")?;
    Ok(())
}

#[command]
pub fn reset_config_entry(
    file: &Path,
    section: &str,
    entry: &str,
    app: AppHandle,
) -> Result<frontend::Value> {
    let mut manager = app.lock_manager();

    let profile = manager.active_profile_mut();
    let file = profile.config_cache.find_file(file)?;

    let value = match &mut file.kind {
        AnyFileKind::BepInEx(file) => file.find_entry(section, entry)?.reset(),
        _ => return Err(eyre!("unsupported for this format").into()),
    }?;

    file.write(&profile.path).context("failed to write file")?;
    Ok(value)
}

#[command]
pub fn open_config_file(file: &Path, app: AppHandle) -> Result<()> {
    let manager = app.lock_manager();

    let profile = manager.active_profile();
    let path = profile.path.join(file);
    crate::util::fs::open_path(&path)
        .with_context(|| format!("failed to open config file at {}", path.display()))?;

    Ok(())
}

#[command]
pub fn delete_config_file(file: &Path, app: AppHandle) -> Result<()> {
    let mut manager = app.lock_manager();

    let profile = manager.active_profile_mut();

    let Some(index) = profile
        .config_cache
        .0
        .iter()
        .position(|f| f.relative_path == file)
    else {
        return Ok(()); // ignore if the file is not in the list
    };

    profile.config_cache.0.remove(index);

    let path = profile.path.join(file);
    trash::delete(path).context("failed to move file to recycle bin")?;

    Ok(())
}

#[command]
pub fn delete_all_config_files(app: AppHandle) -> Result<usize> {
    let mut manager = app.lock_manager();

    let profile = manager.active_profile_mut();

    let paths = profile
        .config_cache
        .0
        .iter()
        .map(|file| profile.path.join(&file.relative_path))
        .filter(|path| path.exists())
        .collect::<Vec<_>>();

    trash::delete_all(&paths).context("failed to move files to recycle bin")?;
    profile.config_cache.0.clear();

    Ok(paths.len())
}
