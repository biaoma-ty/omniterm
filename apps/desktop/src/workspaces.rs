use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const MAX_RECENT_WORKSPACES: usize = 8;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceEntry {
    pub path: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub last_opened_at: u64,
}

impl WorkspaceEntry {
    pub fn exists(&self) -> bool {
        Path::new(&self.path).is_dir()
    }
}

#[derive(Debug, Clone)]
pub struct RecentWorkspaces {
    storage_path: PathBuf,
    entries: Vec<WorkspaceEntry>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecentWorkspaceFile {
    #[serde(default)]
    recent: Vec<String>,
    #[serde(default)]
    entries: Vec<WorkspaceEntry>,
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

    pub fn entries(&self) -> &[WorkspaceEntry] {
        &self.entries
    }

    pub fn remember(&mut self, workspace_root: &Path) -> Result<(), String> {
        if !workspace_root.is_dir() {
            return Err(format!(
                "Workspace path `{}` is not a directory.",
                workspace_root.display()
            ));
        }

        let normalized = normalize_workspace_path(workspace_root);
        let name = workspace_display_name(Path::new(&normalized));
        let opened_at = now_timestamp();

        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| entry.path == normalized)
        {
            entry.name = name;
            entry.last_opened_at = opened_at;
        } else {
            self.entries.push(WorkspaceEntry {
                path: normalized,
                name,
                pinned: false,
                last_opened_at: opened_at,
            });
        }

        sort_entries(&mut self.entries);
        truncate_entries(&mut self.entries);
        self.save()
    }

    pub fn toggle_pinned(&mut self, workspace_root: &str) -> Result<bool, String> {
        let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| entry.path == workspace_root)
        else {
            return Err(format!("Unknown workspace entry `{workspace_root}`."));
        };

        entry.pinned = !entry.pinned;
        entry.last_opened_at = now_timestamp();
        let pinned = entry.pinned;
        sort_entries(&mut self.entries);
        self.save()?;
        Ok(pinned)
    }

    pub fn remove(&mut self, workspace_root: &str) -> Result<(), String> {
        let previous_len = self.entries.len();
        self.entries.retain(|entry| entry.path != workspace_root);
        if self.entries.len() == previous_len {
            return Err(format!("Unknown workspace entry `{workspace_root}`."));
        }
        self.save()
    }

    pub fn prune_missing(&mut self) -> Result<usize, String> {
        let previous_len = self.entries.len();
        self.entries.retain(WorkspaceEntry::exists);
        let removed = previous_len.saturating_sub(self.entries.len());
        self.save()?;
        Ok(removed)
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
            recent: self
                .entries
                .iter()
                .map(|entry| entry.path.clone())
                .collect(),
            entries: self.entries.clone(),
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

fn read_entries(storage_path: &Path) -> Vec<WorkspaceEntry> {
    let Ok(body) = fs::read(storage_path) else {
        return Vec::new();
    };

    let Ok(file) = serde_json::from_slice::<RecentWorkspaceFile>(&body) else {
        return Vec::new();
    };

    if !file.entries.is_empty() {
        return normalize_entries(file.entries);
    }

    let mut fallback = file
        .recent
        .into_iter()
        .enumerate()
        .map(|(index, path)| WorkspaceEntry {
            name: workspace_display_name(Path::new(&path)),
            path,
            pinned: false,
            last_opened_at: now_timestamp().saturating_sub(index as u64),
        })
        .collect::<Vec<_>>();
    sort_entries(&mut fallback);
    truncate_entries(&mut fallback);
    fallback
}

fn normalize_entries(entries: Vec<WorkspaceEntry>) -> Vec<WorkspaceEntry> {
    let mut normalized: Vec<WorkspaceEntry> = Vec::new();
    for (index, mut entry) in entries.into_iter().enumerate() {
        if entry.path.trim().is_empty() {
            continue;
        }

        entry.path = normalize_workspace_path(Path::new(&entry.path));
        if entry.name.trim().is_empty() {
            entry.name = workspace_display_name(Path::new(&entry.path));
        }
        if entry.last_opened_at == 0 {
            entry.last_opened_at = now_timestamp().saturating_sub(index as u64);
        }

        if let Some(existing) = normalized
            .iter_mut()
            .find(|existing| existing.path == entry.path)
        {
            existing.pinned |= entry.pinned;
            existing.last_opened_at = existing.last_opened_at.max(entry.last_opened_at);
            if existing.name.trim().is_empty() {
                existing.name = entry.name.clone();
            }
            continue;
        }

        normalized.push(entry);
    }

    sort_entries(&mut normalized);
    truncate_entries(&mut normalized);
    normalized
}

fn sort_entries(entries: &mut [WorkspaceEntry]) {
    entries.sort_by(|left, right| {
        right
            .pinned
            .cmp(&left.pinned)
            .then_with(|| right.last_opened_at.cmp(&left.last_opened_at))
            .then_with(|| left.name.cmp(&right.name))
            .then_with(|| left.path.cmp(&right.path))
    });
}

fn truncate_entries(entries: &mut Vec<WorkspaceEntry>) {
    if entries.len() <= MAX_RECENT_WORKSPACES {
        return;
    }

    while entries.len() > MAX_RECENT_WORKSPACES && entries.last().is_some_and(|entry| !entry.pinned)
    {
        entries.pop();
    }

    if entries.len() > MAX_RECENT_WORKSPACES {
        entries.truncate(MAX_RECENT_WORKSPACES);
    }
}

fn normalize_workspace_path(workspace_root: &Path) -> String {
    workspace_root
        .canonicalize()
        .unwrap_or_else(|_| workspace_root.to_path_buf())
        .display()
        .to_string()
}

fn workspace_display_name(workspace_root: &Path) -> String {
    workspace_root
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| workspace_root.display().to_string())
}

fn now_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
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
            recent.entries()[0].path,
            workspace_a
                .canonicalize()
                .expect("canonical a")
                .display()
                .to_string()
        );
        assert_eq!(recent.entries()[0].name, "workspace-a");
        assert_eq!(
            recent.entries()[1].path,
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
    fn pin_remove_and_prune_update_workspace_entries() {
        let tempdir = tempdir().expect("tempdir");
        let storage_path = tempdir.path().join("recent-workspaces.json");
        let workspace_a = tempdir.path().join("workspace-a");
        let workspace_b = tempdir.path().join("workspace-b");
        fs::create_dir_all(&workspace_a).expect("workspace a");
        fs::create_dir_all(&workspace_b).expect("workspace b");

        let mut recent = RecentWorkspaces::load_from(storage_path.clone());
        recent.remember(&workspace_a).expect("remember a");
        recent.remember(&workspace_b).expect("remember b");

        let workspace_a_path = workspace_a
            .canonicalize()
            .expect("canonical a")
            .display()
            .to_string();
        let workspace_b_path = workspace_b
            .canonicalize()
            .expect("canonical b")
            .display()
            .to_string();

        assert!(recent.toggle_pinned(&workspace_a_path).expect("pin a"));
        assert!(recent.entries()[0].pinned);
        assert_eq!(recent.entries()[0].path, workspace_a_path);

        fs::remove_dir_all(&workspace_b).expect("remove workspace b");
        assert_eq!(recent.prune_missing().expect("prune missing"), 1);
        assert_eq!(recent.entries().len(), 1);
        assert_eq!(recent.entries()[0].path, workspace_a_path);

        recent.remove(&workspace_a_path).expect("remove a");
        assert!(recent.entries().is_empty());

        let reloaded = RecentWorkspaces::load_from(storage_path);
        assert!(reloaded.entries().is_empty());

        let _ = workspace_b_path;
    }

    #[test]
    fn load_migrates_legacy_recent_workspace_file() {
        let tempdir = tempdir().expect("tempdir");
        let storage_path = tempdir.path().join("recent-workspaces.json");
        let workspace = tempdir.path().join("legacy-workspace");
        fs::create_dir_all(&workspace).expect("workspace");

        fs::write(
            &storage_path,
            format!(
                "{{\"recent\":[\"{}\"]}}",
                workspace.display().to_string().replace('\\', "\\\\")
            ),
        )
        .expect("write legacy workspace file");

        let recent = RecentWorkspaces::load_from(storage_path);
        assert_eq!(recent.entries().len(), 1);
        assert_eq!(recent.entries()[0].name, "legacy-workspace");
        assert!(!recent.entries()[0].pinned);
        assert!(recent.entries()[0].last_opened_at > 0);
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
