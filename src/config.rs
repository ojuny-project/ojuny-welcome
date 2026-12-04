use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

use nix_settings_gui::config::ViewMode;

#[derive(Debug, Clone)]
pub struct GuiSettings {
    pub view_mode: ViewMode,
    pub live_apply: bool,
    pub expand_details_by_default: bool,
    pub auto_git_sync: bool,
    pub reload_mango_on_rebuild: bool,
    pub reload_dms_on_rebuild: bool,
}

impl Default for GuiSettings {
    fn default() -> Self {
        Self {
            view_mode: ViewMode::List,
            live_apply: true,
            expand_details_by_default: false,
            auto_git_sync: false,
            reload_mango_on_rebuild: false,
            reload_dms_on_rebuild: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct NixSettingsGuiConfig {
    #[serde(default)]
    pub terminal_command: Option<String>,
    #[serde(default)]
    pub rebuild_command: Option<String>,
}

impl NixSettingsGuiConfig {
    pub fn load() -> Option<Self> {
        let path = gui_config_path();
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
    }
}

/// Read the settings GUI's own preferences, keeping the defaults of fields the
/// file does not contain.
pub fn load_gui_settings() -> GuiSettings {
    gui_settings_from_value(&gui_document())
}

/// Write only the preferences this page owns. Every other key in the settings
/// GUI config stays untouched.
pub fn save_gui_settings(settings: &GuiSettings) -> Result<(), String> {
    let mut value = gui_document();
    apply_gui_settings(&mut value, settings);
    let path = gui_config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create config dir: {error}"))?;
    }
    let json = serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?;
    std::fs::write(&path, json).map_err(|error| format!("cannot write config: {error}"))
}

fn gui_config_path() -> PathBuf {
    config_base().join("nix-settings-gui").join("config.json")
}

fn gui_document() -> Value {
    std::fs::read_to_string(gui_config_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_else(|| Value::Object(serde_json::Map::new()))
}

fn gui_settings_from_value(value: &Value) -> GuiSettings {
    let flag =
        |key: &str, default: bool| value.get(key).and_then(Value::as_bool).unwrap_or(default);
    GuiSettings {
        view_mode: value
            .get("view_mode")
            .and_then(Value::as_str)
            .and_then(ViewMode::parse)
            .unwrap_or_default(),
        live_apply: flag("live_apply", true),
        expand_details_by_default: flag("expand_details_by_default", false),
        auto_git_sync: flag("auto_git_sync", false),
        reload_mango_on_rebuild: flag("reload_mango_on_rebuild", false),
        reload_dms_on_rebuild: flag("reload_dms_on_rebuild", false),
    }
}

fn apply_gui_settings(value: &mut Value, settings: &GuiSettings) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    object.insert(
        "view_mode".to_string(),
        Value::String(settings.view_mode.as_str().to_string()),
    );
    object.insert("live_apply".to_string(), Value::Bool(settings.live_apply));
    object.insert(
        "expand_details_by_default".to_string(),
        Value::Bool(settings.expand_details_by_default),
    );
    object.insert(
        "auto_git_sync".to_string(),
        Value::Bool(settings.auto_git_sync),
    );
    object.insert(
        "reload_mango_on_rebuild".to_string(),
        Value::Bool(settings.reload_mango_on_rebuild),
    );
    object.insert(
        "reload_dms_on_rebuild".to_string(),
        Value::Bool(settings.reload_dms_on_rebuild),
    );
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WelcomeConfig {
    #[serde(default)]
    pub flake_path: Option<String>,
    #[serde(default)]
    pub terminal_command: Option<String>,
    #[serde(default)]
    pub rebuild_command: Option<String>,
    #[serde(default)]
    pub setup_completed: bool,
    #[serde(default)]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub last_page: Option<String>,
}

impl Default for WelcomeConfig {
    fn default() -> Self {
        Self {
            flake_path: None,
            terminal_command: None,
            rebuild_command: None,
            setup_completed: false,
            completed_at: None,
            last_page: None,
        }
    }
}

impl WelcomeConfig {
    pub fn path() -> PathBuf {
        if let Some(path) = std::env::var_os("OJUNY_WELCOME_CONFIG") {
            return PathBuf::from(path);
        }
        config_base().join("ojuny-welcome").join("config.json")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create config dir: {error}"))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|error| error.to_string())?;
        std::fs::write(&path, json).map_err(|error| format!("cannot write config: {error}"))
    }

    pub fn mark_completed(&mut self) {
        self.setup_completed = true;
        self.completed_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .map(|duration| duration.as_secs().to_string());
    }

    pub fn reset(&mut self) {
        self.setup_completed = false;
        self.completed_at = None;
        self.last_page = None;
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

fn config_base() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());
    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct EnvRestore {
        saved: Vec<(String, Option<std::ffi::OsString>)>,
    }

    impl Drop for EnvRestore {
        fn drop(&mut self) {
            for (key, value) in &self.saved {
                match value {
                    Some(value) => std::env::set_var(key, value),
                    None => std::env::remove_var(key),
                }
            }
        }
    }

    fn set_env(pairs: &[(&str, Option<&str>)]) -> EnvRestore {
        let saved = pairs
            .iter()
            .map(|(key, _)| (key.to_string(), std::env::var_os(key)))
            .collect();
        for (key, value) in pairs {
            match value {
                Some(value) => std::env::set_var(key, value),
                None => std::env::remove_var(key),
            }
        }
        EnvRestore { saved }
    }

    fn temp_dir(label: &str) -> PathBuf {
        let serial = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "ojuny-welcome-config-{label}-{}-{serial}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn welcome_path(xdg: &PathBuf) -> PathBuf {
        xdg.join("ojuny-welcome").join("config.json")
    }

    fn gui_path(xdg: &PathBuf) -> PathBuf {
        xdg.join("nix-settings-gui").join("config.json")
    }

    #[test]
    // INVENTORY: state.1.1
    fn welcome_config_default_path_uses_xdg_config_home() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("default-path");
        let _env = set_env(&[
            ("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap())),
            ("HOME", None),
            ("OJUNY_WELCOME_CONFIG", None),
        ]);
        assert_eq!(
            WelcomeConfig::path(),
            xdg.join("ojuny-welcome").join("config.json")
        );
    }

    #[test]
    // INVENTORY: state.1.2
    fn welcome_config_default_path_uses_home_when_xdg_is_unset() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let home = temp_dir("home-path");
        let _env = set_env(&[
            ("XDG_CONFIG_HOME", None),
            ("HOME", Some(home.to_str().unwrap())),
            ("OJUNY_WELCOME_CONFIG", None),
        ]);
        assert_eq!(
            WelcomeConfig::path(),
            home.join(".config")
                .join("ojuny-welcome")
                .join("config.json")
        );
    }

    #[test]
    // INVENTORY: state.1.3
    fn welcome_config_override_replaces_the_whole_path() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("override-xdg");
        let target = temp_dir("override-target").join("custom.json");
        let _env = set_env(&[
            ("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap())),
            ("OJUNY_WELCOME_CONFIG", Some(target.to_str().unwrap())),
        ]);
        assert_eq!(WelcomeConfig::path(), target);
    }

    #[test]
    // INVENTORY: state.1.4
    fn welcome_config_override_does_not_change_xdg_config_home() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("override-xdg-unchanged");
        let target = temp_dir("override-other").join("custom.json");
        let _env = set_env(&[
            ("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap())),
            ("OJUNY_WELCOME_CONFIG", Some(target.to_str().unwrap())),
        ]);
        assert_eq!(WelcomeConfig::path(), target);
        assert_eq!(
            std::env::var_os("XDG_CONFIG_HOME"),
            Some(xdg.clone().into_os_string())
        );
    }

    #[test]
    // INVENTORY: state.1.5
    fn welcome_config_override_relative_value_is_used_as_written() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let _env = set_env(&[("OJUNY_WELCOME_CONFIG", Some("relative/config.json"))]);
        assert_eq!(WelcomeConfig::path(), PathBuf::from("relative/config.json"));
    }

    #[test]
    // INVENTORY: state.1.6
    fn welcome_config_override_empty_value_yields_an_empty_path() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let _env = set_env(&[("OJUNY_WELCOME_CONFIG", Some(""))]);
        assert_eq!(WelcomeConfig::path(), PathBuf::new());
    }

    #[test]
    // INVENTORY: state.1.7
    fn welcome_config_base_is_relative_when_home_is_unset() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let _env = set_env(&[("HOME", None), ("XDG_CONFIG_HOME", None)]);
        assert_eq!(config_base(), PathBuf::from(".config"));
    }

    #[test]
    // INVENTORY: state.2.1
    fn welcome_config_serialization_writes_the_six_keys() {
        let value = serde_json::to_value(WelcomeConfig::default()).unwrap();
        let object = value.as_object().unwrap();
        for key in [
            "flake_path",
            "terminal_command",
            "rebuild_command",
            "setup_completed",
            "completed_at",
            "last_page",
        ] {
            assert!(object.contains_key(key), "missing key {key}");
        }
        assert_eq!(object.len(), 6);
    }

    #[test]
    // INVENTORY: state.2.2
    fn welcome_config_missing_keys_load_defaults() {
        let config: WelcomeConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(config.flake_path, None);
        assert_eq!(config.terminal_command, None);
        assert_eq!(config.rebuild_command, None);
        assert!(!config.setup_completed);
        assert_eq!(config.completed_at, None);
        assert_eq!(config.last_page, None);
    }

    #[test]
    // INVENTORY: state.2.3
    fn welcome_config_serde_defaults_match_the_documented_values() {
        let config: WelcomeConfig = serde_json::from_str("{}").unwrap();
        assert!(!config.setup_completed);
        assert!(config.flake_path.is_none());
        assert!(config.terminal_command.is_none());
        assert!(config.rebuild_command.is_none());
        assert!(config.completed_at.is_none());
        assert!(config.last_page.is_none());
    }

    #[test]
    // INVENTORY: state.2.4
    fn welcome_config_only_flake_path_loads_other_defaults() {
        let config: WelcomeConfig = serde_json::from_str(r#"{"flake_path": "/repo"}"#).unwrap();
        assert_eq!(config.flake_path.as_deref(), Some("/repo"));
        assert!(config.terminal_command.is_none());
        assert!(config.rebuild_command.is_none());
        assert!(!config.setup_completed);
        assert!(config.completed_at.is_none());
        assert!(config.last_page.is_none());
    }

    #[test]
    // INVENTORY: state.2.5
    fn welcome_config_unknown_keys_are_ignored() {
        let config: WelcomeConfig =
            serde_json::from_str(r#"{"flake_path": "/repo", "unknown": 7}"#).unwrap();
        assert_eq!(config.flake_path.as_deref(), Some("/repo"));
    }

    #[test]
    // INVENTORY: state.2.6
    fn welcome_config_default_matches_serde_defaults() {
        let config = WelcomeConfig::default();
        let parsed: WelcomeConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(config.flake_path, parsed.flake_path);
        assert_eq!(config.terminal_command, parsed.terminal_command);
        assert_eq!(config.rebuild_command, parsed.rebuild_command);
        assert_eq!(config.setup_completed, parsed.setup_completed);
        assert_eq!(config.completed_at, parsed.completed_at);
        assert_eq!(config.last_page, parsed.last_page);
    }

    #[test]
    // INVENTORY: state.2.7
    fn welcome_config_non_string_flake_path_falls_back_to_defaults() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("bad-flake-path");
        std::fs::create_dir_all(welcome_path(&xdg).parent().unwrap()).unwrap();
        std::fs::write(welcome_path(&xdg), r#"{"flake_path": 7}"#).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(serde_json::from_str::<WelcomeConfig>(r#"{"flake_path": 7}"#).is_err());
        assert_eq!(WelcomeConfig::load().flake_path, None);
    }

    #[test]
    // INVENTORY: state.2.8
    fn welcome_config_full_document_round_trips() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("round-trip");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let config = WelcomeConfig {
            flake_path: Some("/repo".into()),
            terminal_command: Some("kitty".into()),
            rebuild_command: Some("rebuild".into()),
            setup_completed: true,
            completed_at: Some("1700000000".into()),
            last_page: Some("audio".into()),
        };
        config.save().unwrap();
        let loaded = WelcomeConfig::load();
        assert_eq!(loaded.flake_path, config.flake_path);
        assert_eq!(loaded.terminal_command, config.terminal_command);
        assert_eq!(loaded.rebuild_command, config.rebuild_command);
        assert_eq!(loaded.setup_completed, config.setup_completed);
        assert_eq!(loaded.completed_at, config.completed_at);
        assert_eq!(loaded.last_page, config.last_page);
    }

    #[test]
    // INVENTORY: state.3.1
    fn config_load_missing_file_returns_the_default() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-missing");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let loaded = WelcomeConfig::load();
        assert!(loaded.flake_path.is_none());
        assert!(!loaded.setup_completed);
    }

    #[test]
    // INVENTORY: state.3.2
    fn config_load_unreadable_file_returns_the_default() {
        use std::os::unix::fs::PermissionsExt;
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-unreadable");
        let path = welcome_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{"flake_path": "/secret"}"#).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        let readable = std::fs::read_to_string(&path).is_ok();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let loaded = WelcomeConfig::load();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        if readable {
            return;
        }
        assert_eq!(loaded.flake_path, None);
    }

    #[test]
    // INVENTORY: state.3.3
    fn config_load_corrupt_json_returns_the_default() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-corrupt");
        let path = welcome_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{not json").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(WelcomeConfig::load().flake_path.is_none());
    }

    #[test]
    // INVENTORY: state.3.4
    fn config_load_empty_file_returns_the_default() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-empty");
        let path = welcome_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(WelcomeConfig::load().flake_path.is_none());
    }

    #[test]
    // INVENTORY: state.3.5
    fn config_load_top_level_array_returns_the_default() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-array");
        let path = welcome_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"[]").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(WelcomeConfig::load().flake_path.is_none());
    }

    #[test]
    // INVENTORY: state.3.6
    fn config_load_valid_document_returns_stored_values() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-valid");
        let path = welcome_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"flake_path": "/repo", "setup_completed": true, "last_page": "audio"}"#,
        )
        .unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let loaded = WelcomeConfig::load();
        assert_eq!(loaded.flake_path.as_deref(), Some("/repo"));
        assert!(loaded.setup_completed);
        assert_eq!(loaded.last_page.as_deref(), Some("audio"));
    }

    #[test]
    // INVENTORY: state.3.7
    fn config_load_non_utf8_bytes_returns_the_default() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-non-utf8");
        let path = welcome_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(WelcomeConfig::load().flake_path.is_none());
    }

    #[test]
    // INVENTORY: state.3.8
    fn config_load_directory_at_path_returns_the_default() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-directory");
        let path = welcome_path(&xdg);
        std::fs::create_dir_all(&path).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(WelcomeConfig::load().flake_path.is_none());
    }

    #[test]
    // INVENTORY: state.3.9
    fn config_load_never_panics_and_never_writes() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("load-read-only");
        let path = welcome_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{"flake_path": "/repo"}"#).unwrap();
        let before = std::fs::read(&path).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let _ = WelcomeConfig::load();
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    // INVENTORY: state.4.1
    fn config_save_creates_the_parent_directory() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("save-parent");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        WelcomeConfig::default().save().unwrap();
        assert!(xdg.join("ojuny-welcome").is_dir());
        assert!(welcome_path(&xdg).is_file());
    }

    #[test]
    // INVENTORY: state.4.2
    fn config_save_writes_pretty_json() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("save-pretty");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let mut config = WelcomeConfig::default();
        config.flake_path = Some("/repo".into());
        config.save().unwrap();
        let text = std::fs::read_to_string(welcome_path(&xdg)).unwrap();
        assert!(text.contains("\n  \"flake_path\": \"/repo\""));
    }

    #[test]
    // INVENTORY: state.4.3
    fn config_save_overwrites_an_existing_file() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("save-overwrite");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let mut config = WelcomeConfig::default();
        config.flake_path = Some("/first".into());
        config.save().unwrap();
        config.flake_path = Some("/second".into());
        config.save().unwrap();
        assert_eq!(WelcomeConfig::load().flake_path.as_deref(), Some("/second"));
    }

    #[test]
    // INVENTORY: state.4.4
    fn config_save_directory_error_reports_the_prefix() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let root = temp_dir("save-dir-error");
        let blocker = root.join("blocker");
        std::fs::write(&blocker, b"x").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(blocker.to_str().unwrap()))]);
        let error = WelcomeConfig::default().save().unwrap_err();
        assert!(error.starts_with("cannot create config dir: "), "{error}");
    }

    #[test]
    // INVENTORY: state.4.5
    fn config_save_write_error_reports_the_prefix() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("save-write-error");
        std::fs::create_dir_all(welcome_path(&xdg)).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let error = WelcomeConfig::default().save().unwrap_err();
        assert!(error.starts_with("cannot write config: "), "{error}");
    }

    #[test]
    // INVENTORY: state.4.6
    fn config_save_read_only_target_leaves_no_partial_file() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("save-read-only");
        let target = welcome_path(&xdg);
        std::fs::create_dir_all(&target).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(WelcomeConfig::default().save().is_err());
        assert!(!target.is_file());
    }

    #[test]
    // INVENTORY: state.4.7
    fn config_save_has_no_trailing_newline() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("save-no-newline");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        WelcomeConfig::default().save().unwrap();
        let bytes = std::fs::read(welcome_path(&xdg)).unwrap();
        assert_ne!(bytes.last(), Some(&b'\n'));
    }

    #[test]
    // INVENTORY: state.4.8
    fn config_save_honors_the_override_path() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let root = temp_dir("save-override");
        let target = root.join("custom.json");
        let _env = set_env(&[("OJUNY_WELCOME_CONFIG", Some(target.to_str().unwrap()))]);
        WelcomeConfig::default().save().unwrap();
        assert!(target.is_file());
    }

    #[test]
    // INVENTORY: state.5.1
    fn mark_and_reset_round_trip() {
        let mut config = WelcomeConfig::default();
        assert!(!config.setup_completed);
        config.mark_completed();
        assert!(config.setup_completed);
        assert!(config.completed_at.is_some());
        config.last_page = Some("audio".into());
        config.reset();
        assert!(!config.setup_completed);
        assert!(config.completed_at.is_none());
        assert!(config.last_page.is_none());
    }

    #[test]
    // INVENTORY: state.5.2
    fn mark_completed_stores_unix_seconds() {
        let before = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let mut config = WelcomeConfig::default();
        config.mark_completed();
        let after = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let stored: u64 = config.completed_at.as_deref().unwrap().parse().unwrap();
        assert!(stored >= before && stored <= after);
    }

    #[test]
    // INVENTORY: state.5.3
    fn mark_completed_timestamp_parses_as_u64() {
        let mut config = WelcomeConfig::default();
        config.mark_completed();
        assert!(config.completed_at.unwrap().parse::<u64>().is_ok());
    }

    #[test]
    // INVENTORY: state.5.4
    fn mark_completed_second_call_advances_the_timestamp() {
        let mut config = WelcomeConfig::default();
        config.mark_completed();
        let first: u64 = config.completed_at.as_deref().unwrap().parse().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(1));
        config.mark_completed();
        let second: u64 = config.completed_at.as_deref().unwrap().parse().unwrap();
        assert!(second > first);
    }

    #[test]
    // INVENTORY: state.5.6
    fn mark_completed_leaves_the_commands_unchanged() {
        let mut config = WelcomeConfig {
            flake_path: Some("/repo".into()),
            terminal_command: Some("kitty".into()),
            rebuild_command: Some("rebuild".into()),
            ..WelcomeConfig::default()
        };
        config.mark_completed();
        assert_eq!(config.flake_path.as_deref(), Some("/repo"));
        assert_eq!(config.terminal_command.as_deref(), Some("kitty"));
        assert_eq!(config.rebuild_command.as_deref(), Some("rebuild"));
    }

    #[test]
    // INVENTORY: state.5.7
    fn mark_completed_leaves_last_page_unchanged() {
        let mut config = WelcomeConfig {
            last_page: Some("audio".into()),
            ..WelcomeConfig::default()
        };
        config.mark_completed();
        assert_eq!(config.last_page.as_deref(), Some("audio"));
    }

    #[test]
    // INVENTORY: state.6.1
    fn reset_clears_the_completion_flag() {
        let mut config = WelcomeConfig {
            setup_completed: true,
            ..WelcomeConfig::default()
        };
        config.reset();
        assert!(!config.setup_completed);
    }

    #[test]
    // INVENTORY: state.6.2
    fn reset_clears_completed_at() {
        let mut config = WelcomeConfig {
            completed_at: Some("1700000000".into()),
            ..WelcomeConfig::default()
        };
        config.reset();
        assert!(config.completed_at.is_none());
    }

    #[test]
    // INVENTORY: state.6.3
    fn reset_clears_last_page() {
        let mut config = WelcomeConfig {
            last_page: Some("audio".into()),
            ..WelcomeConfig::default()
        };
        config.reset();
        assert!(config.last_page.is_none());
    }

    #[test]
    // INVENTORY: state.6.4
    fn reset_preserves_the_commands() {
        let mut config = WelcomeConfig {
            flake_path: Some("/repo".into()),
            terminal_command: Some("kitty".into()),
            rebuild_command: Some("rebuild".into()),
            ..WelcomeConfig::default()
        };
        config.reset();
        assert_eq!(config.flake_path.as_deref(), Some("/repo"));
        assert_eq!(config.terminal_command.as_deref(), Some("kitty"));
        assert_eq!(config.rebuild_command.as_deref(), Some("rebuild"));
    }

    #[test]
    // INVENTORY: state.6.5
    fn reset_on_default_config_changes_nothing() {
        let mut config = WelcomeConfig::default();
        config.reset();
        assert_eq!(config.flake_path, None);
        assert_eq!(config.terminal_command, None);
        assert_eq!(config.rebuild_command, None);
        assert!(!config.setup_completed);
        assert_eq!(config.completed_at, None);
        assert_eq!(config.last_page, None);
    }

    #[test]
    // INVENTORY: state.6.6
    fn reset_twice_equals_reset_once() {
        let mut once = WelcomeConfig {
            setup_completed: true,
            completed_at: Some("1700000000".into()),
            last_page: Some("audio".into()),
            ..WelcomeConfig::default()
        };
        once.reset();
        let mut twice = once.clone();
        twice.reset();
        assert_eq!(once.flake_path, twice.flake_path);
        assert_eq!(once.terminal_command, twice.terminal_command);
        assert_eq!(once.rebuild_command, twice.rebuild_command);
        assert_eq!(once.setup_completed, twice.setup_completed);
        assert_eq!(once.completed_at, twice.completed_at);
        assert_eq!(once.last_page, twice.last_page);
    }

    #[test]
    // INVENTORY: state.8.1
    fn gui_config_path_uses_xdg_config_home() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-path");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert_eq!(
            gui_config_path(),
            xdg.join("nix-settings-gui").join("config.json")
        );
    }

    #[test]
    // INVENTORY: state.8.2
    fn gui_config_path_ignores_the_welcome_override() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-path-override");
        let other = temp_dir("gui-path-other").join("welcome.json");
        let _env = set_env(&[
            ("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap())),
            ("OJUNY_WELCOME_CONFIG", Some(other.to_str().unwrap())),
        ]);
        assert_eq!(
            gui_config_path(),
            xdg.join("nix-settings-gui").join("config.json")
        );
    }

    #[test]
    // INVENTORY: state.8.3
    fn gui_document_missing_file_is_an_empty_object() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-missing");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert_eq!(gui_document(), json!({}));
    }

    #[test]
    // INVENTORY: state.8.4
    fn gui_document_corrupt_file_is_an_empty_object() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-corrupt");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{broken").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert_eq!(gui_document(), json!({}));
    }

    #[test]
    // INVENTORY: state.8.5
    fn gui_document_non_object_is_returned_as_is() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-non-object");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"[]").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let mut value = gui_document();
        assert_eq!(value, json!([]));
        apply_gui_settings(&mut value, &GuiSettings::default());
        assert_eq!(value, json!([]));
    }

    #[test]
    // INVENTORY: state.8.6
    fn load_gui_settings_missing_file_returns_defaults() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-load-missing");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let settings = load_gui_settings();
        assert_eq!(settings.view_mode, ViewMode::List);
        assert!(settings.live_apply);
        assert!(!settings.expand_details_by_default);
        assert!(!settings.auto_git_sync);
        assert!(!settings.reload_mango_on_rebuild);
        assert!(!settings.reload_dms_on_rebuild);
    }

    #[test]
    // INVENTORY: state.8.7
    fn load_gui_settings_ignores_unknown_keys() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-load-unknown");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"view_mode": "categories", "live_apply": false, "unknown": {"nested": 1}}"#,
        )
        .unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let settings = load_gui_settings();
        assert_eq!(settings.view_mode, ViewMode::Categories);
        assert!(!settings.live_apply);
    }

    #[test]
    // INVENTORY: state.8.8
    fn unknown_style_falls_back_to_list() {
        let settings = gui_settings_from_value(&json!({"view_mode": "grid"}));
        assert_eq!(settings.view_mode, ViewMode::List);
    }

    #[test]
    // INVENTORY: state.8.9
    fn gui_settings_default_when_the_file_has_no_keys() {
        let settings = gui_settings_from_value(&json!({}));
        assert_eq!(settings.view_mode, ViewMode::List);
        assert!(settings.live_apply);
        assert!(!settings.expand_details_by_default);
        assert!(!settings.auto_git_sync);
        assert!(!settings.reload_mango_on_rebuild);
        assert!(!settings.reload_dms_on_rebuild);
    }

    #[test]
    // INVENTORY: state.10.1
    fn gui_settings_round_trip_and_preserve_other_keys() {
        let mut value = json!({"flake_path": "/repo", "live_apply": false});
        let settings = GuiSettings {
            view_mode: ViewMode::Categories,
            live_apply: true,
            expand_details_by_default: true,
            auto_git_sync: true,
            reload_mango_on_rebuild: true,
            reload_dms_on_rebuild: true,
        };
        apply_gui_settings(&mut value, &settings);
        assert_eq!(value["flake_path"], "/repo");
        let back = gui_settings_from_value(&value);
        assert_eq!(back.view_mode, ViewMode::Categories);
        assert!(back.live_apply);
        assert!(back.expand_details_by_default);
        assert!(back.auto_git_sync);
        assert!(back.reload_mango_on_rebuild);
        assert!(back.reload_dms_on_rebuild);
    }

    #[test]
    // INVENTORY: state.10.2
    fn gui_settings_writes_exactly_owned_keys() {
        let mut value = json!({"flake_path": "/repo"});
        apply_gui_settings(&mut value, &GuiSettings::default());
        let mut keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "auto_git_sync",
                "expand_details_by_default",
                "flake_path",
                "live_apply",
                "reload_dms_on_rebuild",
                "reload_mango_on_rebuild",
                "view_mode"
            ]
        );
    }

    #[test]
    // INVENTORY: state.10.3
    fn gui_settings_preserves_nested_keys() {
        let mut value = json!({"plugin": {"nested": {"key": 1}}, "live_apply": false});
        apply_gui_settings(&mut value, &GuiSettings::default());
        assert_eq!(value["plugin"]["nested"]["key"], 1);
    }

    #[test]
    // INVENTORY: state.10.4
    fn gui_settings_object_round_trips_the_six_values() {
        let settings = GuiSettings {
            view_mode: ViewMode::Categories,
            live_apply: false,
            expand_details_by_default: true,
            auto_git_sync: true,
            reload_mango_on_rebuild: true,
            reload_dms_on_rebuild: false,
        };
        let mut value = json!({});
        apply_gui_settings(&mut value, &settings);
        let back = gui_settings_from_value(&value);
        assert_eq!(back.view_mode, settings.view_mode);
        assert_eq!(back.live_apply, settings.live_apply);
        assert_eq!(
            back.expand_details_by_default,
            settings.expand_details_by_default
        );
        assert_eq!(back.auto_git_sync, settings.auto_git_sync);
        assert_eq!(
            back.reload_mango_on_rebuild,
            settings.reload_mango_on_rebuild
        );
        assert_eq!(back.reload_dms_on_rebuild, settings.reload_dms_on_rebuild);
    }

    #[test]
    // INVENTORY: state.10.5
    fn gui_settings_save_creates_parent() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-save-parent");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        save_gui_settings(&GuiSettings::default()).unwrap();
        assert!(xdg.join("nix-settings-gui").is_dir());
        assert!(gui_path(&xdg).is_file());
    }

    #[test]
    // INVENTORY: state.10.6
    fn gui_settings_save_dir_error() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let root = temp_dir("gui-save-dir-error");
        let blocker = root.join("blocker");
        std::fs::write(&blocker, b"x").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(blocker.to_str().unwrap()))]);
        let error = save_gui_settings(&GuiSettings::default()).unwrap_err();
        assert!(error.starts_with("cannot create config dir: "), "{error}");
    }

    #[test]
    // INVENTORY: state.10.7
    fn gui_settings_save_write_error() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-save-write-error");
        std::fs::create_dir_all(gui_path(&xdg)).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let error = save_gui_settings(&GuiSettings::default()).unwrap_err();
        assert!(error.starts_with("cannot write config: "), "{error}");
    }

    #[test]
    // INVENTORY: state.10.8
    fn gui_settings_save_non_object() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("gui-save-non-object");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"[]").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        save_gui_settings(&GuiSettings::default()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[]");
    }

    #[test]
    // INVENTORY: state.11.1
    fn nix_settings_gui_config_load_reads_both_commands() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("nix-gui-load");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"terminal_command": "kitty", "rebuild_command": "rebuild"}"#,
        )
        .unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let loaded = NixSettingsGuiConfig::load().unwrap();
        assert_eq!(loaded.terminal_command.as_deref(), Some("kitty"));
        assert_eq!(loaded.rebuild_command.as_deref(), Some("rebuild"));
    }

    #[test]
    // INVENTORY: state.11.2
    fn nix_settings_gui_config_missing_fields_are_null() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("nix-gui-missing-fields");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{}").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let loaded = NixSettingsGuiConfig::load().unwrap();
        assert!(loaded.terminal_command.is_none());
        assert!(loaded.rebuild_command.is_none());
    }

    #[test]
    // INVENTORY: state.11.3
    fn nix_settings_gui_config_ignores_unknown_keys() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("nix-gui-unknown");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{"view_mode": "categories"}"#).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let loaded = NixSettingsGuiConfig::load().unwrap();
        assert!(loaded.terminal_command.is_none());
        assert!(loaded.rebuild_command.is_none());
    }

    #[test]
    // INVENTORY: state.11.4
    fn nix_settings_gui_config_missing_file_is_none() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("nix-gui-none");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(NixSettingsGuiConfig::load().is_none());
    }

    #[test]
    // INVENTORY: state.11.5
    fn nix_settings_gui_config_corrupt_file_is_none() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("nix-gui-corrupt");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{broken").unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(NixSettingsGuiConfig::load().is_none());
    }

    #[test]
    // INVENTORY: state.11.6
    fn nix_settings_gui_config_non_string_command_is_none() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("nix-gui-non-string");
        let path = gui_path(&xdg);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{"terminal_command": 7}"#).unwrap();
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        assert!(NixSettingsGuiConfig::load().is_none());
    }

    #[test]
    // INVENTORY: state.11.7
    fn nix_settings_gui_config_default_is_null() {
        let config = NixSettingsGuiConfig::default();
        assert!(config.terminal_command.is_none());
        assert!(config.rebuild_command.is_none());
    }

    #[test]
    // INVENTORY: state.11.8
    fn nix_settings_gui_config_exposes_only_the_two_commands() {
        let config = NixSettingsGuiConfig {
            terminal_command: Some("kitty".into()),
            rebuild_command: Some("rebuild".into()),
        };
        assert_eq!(config.terminal_command.as_deref(), Some("kitty"));
        assert_eq!(config.rebuild_command.as_deref(), Some("rebuild"));
    }

    #[test]
    // INVENTORY: integration.1.1
    fn gui_document_uses_the_upstream_config_path() {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let xdg = temp_dir("integration-path");
        let _env = set_env(&[("XDG_CONFIG_HOME", Some(xdg.to_str().unwrap()))]);
        let path = gui_config_path();
        assert!(path.ends_with("nix-settings-gui/config.json"));
        assert_eq!(path, xdg.join("nix-settings-gui").join("config.json"));
    }

    #[test]
    // INVENTORY: integration.1.2
    fn gui_settings_writes_the_upstream_keys() {
        let mut value = json!({});
        apply_gui_settings(&mut value, &GuiSettings::default());
        assert_eq!(
            value,
            json!({
                "view_mode": "list",
                "live_apply": true,
                "expand_details_by_default": false,
                "auto_git_sync": false,
                "reload_mango_on_rebuild": false,
                "reload_dms_on_rebuild": false,
            })
        );
    }

    #[test]
    // INVENTORY: integration.1.3
    fn gui_settings_preserve_upstream_keys_outside_the_owned_set() {
        let mut value = json!({"terminal_command": "kitty", "plugin_registry": {"a": 1}});
        apply_gui_settings(&mut value, &GuiSettings::default());
        assert_eq!(value["terminal_command"], "kitty");
        assert_eq!(value["plugin_registry"]["a"], 1);
    }

    #[test]
    // INVENTORY: integration.1.4
    fn view_mode_choices_round_trip_through_the_upstream_type() {
        for mode in [ViewMode::List, ViewMode::Categories] {
            let mut value = json!({});
            apply_gui_settings(
                &mut value,
                &GuiSettings {
                    view_mode: mode,
                    ..GuiSettings::default()
                },
            );
            assert_eq!(gui_settings_from_value(&value).view_mode, mode);
        }
    }
}
