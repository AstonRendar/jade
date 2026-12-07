use crate::domain::value_object::{
    AutoSyncMinutes, Locale, RecentCommands, RecentVaults, RelativeVaultPathError, Theme,
};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Preferences {
    locale: Option<Locale>,
    theme: Theme,
    auto_sync_minutes: AutoSyncMinutes,
    recent_vaults: RecentVaults,
    recent_commands: RecentCommands,
}

impl Preferences {
    pub fn restore(
        locale: Option<Locale>,
        theme: Theme,
        auto_sync_minutes: AutoSyncMinutes,
        recent_vaults: RecentVaults,
        recent_commands: RecentCommands,
    ) -> Self {
        Self {
            locale,
            theme,
            auto_sync_minutes,
            recent_vaults,
            recent_commands,
        }
    }

    pub fn with_settings(
        &self,
        locale: Option<Locale>,
        theme: Theme,
        auto_sync_minutes: AutoSyncMinutes,
    ) -> Self {
        Self {
            locale,
            theme,
            auto_sync_minutes,
            ..self.clone()
        }
    }

    pub fn remember_vault(&self, path: &str) -> Result<Self, RelativeVaultPathError> {
        Ok(Self {
            recent_vaults: self.recent_vaults.remember(path)?,
            ..self.clone()
        })
    }

    pub fn remember_command(&self, id: &str) -> Self {
        Self {
            recent_commands: self.recent_commands.remember(id),
            ..self.clone()
        }
    }

    pub fn forget_vault(&self, path: &str) -> Self {
        Self {
            recent_vaults: self.recent_vaults.forget(path),
            ..self.clone()
        }
    }

    pub fn locale(&self) -> Option<Locale> {
        self.locale
    }

    pub fn theme(&self) -> Theme {
        self.theme
    }

    pub fn auto_sync_minutes(&self) -> AutoSyncMinutes {
        self.auto_sync_minutes
    }

    pub fn recent_vaults(&self) -> &RecentVaults {
        &self.recent_vaults
    }

    pub fn recent_commands(&self) -> &RecentCommands {
        &self.recent_commands
    }

    pub fn last_vault(&self) -> Option<&str> {
        self.recent_vaults.paths().first().map(String::as_str)
    }
}
