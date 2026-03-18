use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const MAX_RECENT_WORKSPACES: usize = 8;

#[derive(Debug, Clone)]
pub struct RecentWorkspaces {
    storage_path: PathBuf,
    entries: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct RecentWorkspaceFile {
    #[serde(default)]
    recent: Vec<String>,
}

impl RecentWorkspaces {
    pub fn load_default() -> Self {
        Self::load_from(default_storage_path())
    }

    pub fn load_from(storage_path: PathBuf) -> Self {
        let entries = read_entries(&storage_path);
        Self {
            storage_path,
            entries,
        }
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    pub fn remember(&mut self, workspace_root: &Path) -> Result<(), String> {
        if !workspace_root.is_dir() {
            return Err(format!(
                "Workspace path `{}` is not a directory.",
                workspace_root.display()
            ));
        }

        let workspace_root = workspace_root
            .canonicalize()
            .unwrap_or_else(|_| workspace_root.to_path_buf())
            .display()
            .to_string();

        self.entries.retain(|entry| entry != &workspace_root);
        self.entries.insert(0, workspace_root);
        self.entries.retain(|entry| Path::new(entry).is_dir());
        self.entries.truncate(MAX_RECENT_WORKSPACES);
        self.save()
    }

    pub fn clear(&mut self) -> Result<(), String> {
        self.entries.clear();
        self.save()
    }

    fn save(&self) -> Result<(), String> {
        if let Some(parent) = self.storage_path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                format!(
                    "Failed to create workspace storage directory `{}`: {error}",
                    parent.display()
                )
            })?;
        }

        let body = serde_json::to_vec_pretty(&RecentWorkspaceFile {
            recent: self.entries.clone(),
        })
        .map_err(|error| format!("Failed to encode recent workspaces: {error}"))?;

        fs::write(&self.storage_path, body).map_err(|error| {
            format!(
                "Failed to write recent workspaces file `{}`: {error}",
                self.storage_path.display()
            )
        })
    }
}

fn read_entries(storage_path: &Path) -> Vec<String> {
    let Ok(body) = fs::read(storage_path) else {
        return Vec::new();
    };

    let Ok(file) = serde_json::from_slice::<RecentWorkspaceFile>(&body) else {
        return Vec::new();
    };

    let mut entries = Vec::new();
    for entry in file.recent {
        if Path::new(&entry).is_dir() && !entries.iter().any(|existing| existing == &entry) {
            entries.push(entry);
        }
        if entries.len() == MAX_RECENT_WORKSPACES {
            break;
        }
    }
    entries
}

fn default_storage_path() -> PathBuf {
    if let Some(config_home) = env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(config_home)
            .join("omniterm")
            .join("recent-workspaces.json");
    }

    if let Some(home) = env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".omniterm")
            .join("recent-workspaces.json");
    }

    env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(".omniterm")
        .join("recent-workspaces.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn remember_moves_existing_workspace_to_front_and_persists() {
        let tempdir = tempdir().expect("tempdir");
        let storage_path = tempdir.path().join("recent-workspaces.json");
        let workspace_a = tempdir.path().join("workspace-a");
        let workspace_b = tempdir.path().join("workspace-b");
        fs::create_dir_all(&workspace_a).expect("workspace a");
        fs::create_dir_all(&workspace_b).expect("workspace b");

        let mut recent = RecentWorkspaces::load_from(storage_path.clone());
        recent.remember(&workspace_a).expect("remember a");
        recent.remember(&workspace_b).expect("remember b");
        recent.remember(&workspace_a).expect("remember a again");

        assert_eq!(recent.entries().len(), 2);
        assert_eq!(
            recent.entries()[0],
            workspace_a
                .canonicalize()
                .expect("canonical a")
                .display()
                .to_string()
        );
        assert_eq!(
            recent.entries()[1],
            workspace_b
                .canonicalize()
                .expect("canonical b")
                .display()
                .to_string()
        );

        let reloaded = RecentWorkspaces::load_from(storage_path);
        assert_eq!(reloaded.entries(), recent.entries());
    }

    #[test]
    fn clear_removes_recent_entries() {
        let tempdir = tempdir().expect("tempdir");
        let storage_path = tempdir.path().join("recent-workspaces.json");
        let workspace = tempdir.path().join("workspace");
        fs::create_dir_all(&workspace).expect("workspace");

        let mut recent = RecentWorkspaces::load_from(storage_path.clone());
        recent.remember(&workspace).expect("remember workspace");
        recent.clear().expect("clear recent");

        assert!(recent.entries().is_empty());
        assert!(RecentWorkspaces::load_from(storage_path)
            .entries()
            .is_empty());
    }
}
