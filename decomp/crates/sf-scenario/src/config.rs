//! Config files: [`MatchConfig`]'s text format read from and written to disk.

use std::path::Path;

use sf_engine::config::MatchConfig;

/// Loading and saving a [`MatchConfig`] as a TOML file.
pub trait ConfigFile: Sized {
    fn load(path: &Path) -> Result<Self, String>;
    fn load_or_default(path: &Path) -> (Self, Option<String>);
    fn save(&self, path: &Path) -> Result<(), String>;
}

impl ConfigFile for MatchConfig {
    /// Load a [`MatchConfig`] from `path`.
    fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Self::from_toml(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Load `path`, or fall back to [`MatchConfig::default`] (every fix
    /// off) with a diagnostic message when `path` is missing or invalid.
    fn load_or_default(path: &Path) -> (Self, Option<String>) {
        match Self::load(path) {
            Ok(cfg) => (cfg, None),
            Err(reason) => (
                Self::default(),
                Some(format!("{reason}; falling back to every fix off")),
            ),
        }
    }

    /// Save this [`MatchConfig`] to `path`, creating parent directories if needed.
    fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
            }
        }
        std::fs::write(path, self.to_toml())
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }
}
