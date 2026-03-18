use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

const KEYCHAIN_SERVICE: &str = "com.biaoma.omniterm.desktop";
const KEYCHAIN_ACCOUNT: &str = "agent/api-remote";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSettings {
    #[serde(default = "default_true")]
    pub allow_cli_provider: bool,
    #[serde(default = "default_true")]
    pub allow_api_provider: bool,
    #[serde(default = "default_true")]
    pub confirm_before_new_session: bool,
    #[serde(default)]
    pub require_run_approval: bool,
    #[serde(default)]
    pub selected_provider_id: Option<String>,
    #[serde(default)]
    pub cli_command: String,
    #[serde(default = "default_api_base_url")]
    pub api_base_url: String,
    #[serde(default = "default_api_model")]
    pub api_model: String,
    #[serde(default = "default_auth_env")]
    pub api_auth_env: String,
    #[serde(skip_serializing, default)]
    pub api_key: String,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self {
            allow_cli_provider: true,
            allow_api_provider: true,
            confirm_before_new_session: true,
            require_run_approval: false,
            selected_provider_id: None,
            cli_command: String::new(),
            api_base_url: default_api_base_url(),
            api_model: default_api_model(),
            api_auth_env: default_auth_env(),
            api_key: String::new(),
        }
    }
}

pub struct AgentSettingsStore {
    storage_path: PathBuf,
    settings: AgentSettings,
    secret_store: Arc<dyn SecretStore>,
}

trait SecretStore: Send + Sync {
    fn load_api_key(&self) -> Result<Option<String>, String>;
    fn save_api_key(&self, api_key: &str) -> Result<(), String>;
    fn delete_api_key(&self) -> Result<(), String>;
}

struct KeychainSecretStore;

impl AgentSettingsStore {
    pub fn load_default() -> Self {
        Self::load_from(default_storage_path())
    }

    pub fn load_from(storage_path: PathBuf) -> Self {
        Self::load_from_with_secret_store(storage_path, Arc::new(KeychainSecretStore))
    }

    pub fn settings(&self) -> &AgentSettings {
        &self.settings
    }

    pub fn save(&mut self, settings: AgentSettings) -> Result<(), String> {
        let api_key = settings.api_key.trim().to_owned();
        if api_key.is_empty() {
            self.secret_store.delete_api_key()?;
        } else {
            self.secret_store.save_api_key(&api_key)?;
        }

        write_settings_file(&self.storage_path, &settings)?;
        self.settings = settings;
        Ok(())
    }

    fn load_from_with_secret_store(
        storage_path: PathBuf,
        secret_store: Arc<dyn SecretStore>,
    ) -> Self {
        let mut settings = read_settings_file(&storage_path).unwrap_or_default();
        let legacy_api_key = settings.api_key.trim().to_owned();

        match secret_store.load_api_key() {
            Ok(Some(api_key)) => {
                settings.api_key = api_key;
            }
            Ok(None) if !legacy_api_key.is_empty() => {
                if secret_store.save_api_key(&legacy_api_key).is_ok() {
                    settings.api_key = legacy_api_key;
                    let _ = write_settings_file(&storage_path, &settings);
                }
            }
            Ok(None) => {}
            Err(_) => {}
        }

        Self {
            storage_path,
            settings,
            secret_store,
        }
    }
}

impl SecretStore for KeychainSecretStore {
    fn load_api_key(&self) -> Result<Option<String>, String> {
        let entry = keychain_entry()?;
        match entry.get_password() {
            Ok(api_key) => Ok(Some(api_key)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(format!(
                "Failed to read API key from system keychain: {error}"
            )),
        }
    }

    fn save_api_key(&self, api_key: &str) -> Result<(), String> {
        let entry = keychain_entry()?;
        entry
            .set_password(api_key)
            .map_err(|error| format!("Failed to store API key in system keychain: {error}"))
    }

    fn delete_api_key(&self) -> Result<(), String> {
        let entry = keychain_entry()?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(format!(
                "Failed to delete API key from system keychain: {error}"
            )),
        }
    }
}

fn keychain_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_ACCOUNT)
        .map_err(|error| format!("Failed to initialize system keychain entry: {error}"))
}

fn read_settings_file(storage_path: &Path) -> Option<AgentSettings> {
    fs::read_to_string(storage_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<AgentSettings>(&raw).ok())
}

fn write_settings_file(storage_path: &Path, settings: &AgentSettings) -> Result<(), String> {
    let parent = storage_path
        .parent()
        .ok_or_else(|| "Settings path has no parent directory.".to_string())?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("Failed to create settings directory: {error}"))?;
    let payload = serde_json::to_string_pretty(settings)
        .map_err(|error| format!("Failed to encode agent settings: {error}"))?;
    fs::write(storage_path, payload)
        .map_err(|error| format!("Failed to write agent settings: {error}"))
}

fn default_storage_path() -> PathBuf {
    if let Some(config_home) = env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(config_home)
            .join("omniterm")
            .join("agent-settings.json");
    }

    if let Some(home) = env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".omniterm")
            .join("agent-settings.json");
    }

    PathBuf::from(".omniterm").join("agent-settings.json")
}

fn default_true() -> bool {
    true
}

fn default_api_base_url() -> String {
    "https://api.openai.com/v1".into()
}

fn default_api_model() -> String {
    "gpt-5.1".into()
}

fn default_auth_env() -> String {
    "OPENAI_API_KEY".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use tempfile::tempdir;

    #[derive(Default)]
    struct MemorySecretStore {
        secret: Mutex<Option<String>>,
    }

    impl SecretStore for MemorySecretStore {
        fn load_api_key(&self) -> Result<Option<String>, String> {
            Ok(self.secret.lock().expect("secret lock").clone())
        }

        fn save_api_key(&self, api_key: &str) -> Result<(), String> {
            *self.secret.lock().expect("secret lock") = Some(api_key.into());
            Ok(())
        }

        fn delete_api_key(&self) -> Result<(), String> {
            *self.secret.lock().expect("secret lock") = None;
            Ok(())
        }
    }

    #[test]
    fn save_and_reload_agent_settings_uses_secret_store_for_api_key() {
        let tempdir = tempdir().expect("tempdir");
        let storage_path = tempdir.path().join("agent-settings.json");
        let secret_store = Arc::new(MemorySecretStore::default());
        let mut store =
            AgentSettingsStore::load_from_with_secret_store(storage_path.clone(), secret_store);
        let settings = AgentSettings {
            allow_cli_provider: false,
            allow_api_provider: true,
            confirm_before_new_session: false,
            require_run_approval: true,
            selected_provider_id: Some("api-remote".into()),
            cli_command: "claude -p".into(),
            api_base_url: "https://example.invalid/v1".into(),
            api_model: "gpt-test".into(),
            api_auth_env: "OMNITERM_API_TEST_KEY".into(),
            api_key: "secret".into(),
        };

        store.save(settings.clone()).expect("save settings");

        let file_contents = fs::read_to_string(&storage_path).expect("settings file");
        assert!(!file_contents.contains("secret"));
        let reloaded = AgentSettingsStore::load_from_with_secret_store(
            storage_path,
            Arc::new(MemorySecretStore {
                secret: Mutex::new(Some("secret".into())),
            }),
        );
        assert_eq!(reloaded.settings(), &settings);
    }

    #[test]
    fn legacy_plaintext_api_key_is_migrated_out_of_settings_file() {
        let tempdir = tempdir().expect("tempdir");
        let storage_path = tempdir.path().join("agent-settings.json");
        let secret_store = Arc::new(MemorySecretStore::default());
        fs::write(
            &storage_path,
            r#"{
  "allowCliProvider": true,
  "allowApiProvider": true,
  "confirmBeforeNewSession": true,
  "requireRunApproval": false,
  "selectedProviderId": "api-remote",
  "cliCommand": "",
  "apiBaseUrl": "https://api.openai.com/v1",
  "apiModel": "gpt-5.1",
  "apiAuthEnv": "OPENAI_API_KEY",
  "apiKey": "legacy-secret"
}"#,
        )
        .expect("legacy settings");

        let store =
            AgentSettingsStore::load_from_with_secret_store(storage_path.clone(), secret_store);

        assert_eq!(store.settings().api_key, "legacy-secret");
        let file_contents = fs::read_to_string(storage_path).expect("settings file");
        assert!(!file_contents.contains("legacy-secret"));
    }
}
