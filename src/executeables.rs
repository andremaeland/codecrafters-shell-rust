use std::{env, fs::DirEntry, os::unix::fs::PermissionsExt, path::PathBuf};

use anyhow::Context;

pub fn get_external_executables_in_path() -> anyhow::Result<Vec<DirEntry>> {
    let mut executables: Vec<DirEntry> = Vec::new();

    if let Some(paths) = env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            if path.is_dir() {
                for entry in path
                    .read_dir()
                    .context(format!("Failed to read directory in {}", path.display()))?
                {
                    let entry = entry?;

                    executables.push(entry);
                }
            }
        }
    }
    Ok(executables)
}

pub fn search_for_executable(executables: &[DirEntry], search: &str) -> Option<PathBuf> {
    let executable = executables
        .iter()
        .find(|entry| entry.file_name() == search && is_executable(entry))?;

    let full_path = executable.path();

    Some(full_path)
}

fn is_executable(entry: &DirEntry) -> bool {
    if let Ok(meta_data) = entry.metadata() {
        let file_permissions_mode = meta_data.permissions().mode();
        let is_any_executable = (file_permissions_mode & 0o111) != 0;

        return is_any_executable;
    }
    false
}
