use jade_shared::application::use_case::UseCase;

use super::error::PreferencesError;
use crate::domain::model::Preferences;
use crate::domain::port::PreferencesRepository;

pub struct RememberCommandRequest {
    pub id: String,
}

pub struct RememberCommand<R> {
    repository: R,
}

impl<R: PreferencesRepository> RememberCommand<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

impl<R: PreferencesRepository> UseCase for RememberCommand<R> {
    type Request = RememberCommandRequest;
    type Response = Preferences;
    type Error = PreferencesError;

    fn execute(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let preferences = self.repository.load()?.remember_command(&request.id);
        self.repository.save(&preferences)?;
        Ok(preferences)
    }
}
