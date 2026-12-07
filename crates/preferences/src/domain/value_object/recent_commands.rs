const MAX_RECENT_COMMANDS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecentCommands(Vec<String>);

impl RecentCommands {
    pub fn remember(&self, id: &str) -> Self {
        let id = id.trim();
        if id.is_empty() {
            return self.clone();
        }
        let mut ids = vec![id.to_string()];
        ids.extend(self.0.iter().filter(|known| *known != id).cloned());
        ids.truncate(MAX_RECENT_COMMANDS);
        Self(ids)
    }

    pub fn ids(&self) -> &[String] {
        &self.0
    }
}
