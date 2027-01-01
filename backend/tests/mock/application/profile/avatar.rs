use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError},
    usecases::{
        UsecaseFuture,
        profile::avatar::{AvatarResult, ManageAvatar, UploadAvatar},
    },
};
use std::sync::{Arc, Mutex};
#[derive(Default)]
struct State {
    upload: Option<Result<AvatarResult, UsecaseError>>,
    remove: Option<Result<(), UsecaseError>>,
    read: Option<Result<Option<String>, UsecaseError>>,
}
#[derive(Clone, Default)]
pub struct MockManageAvatar {
    state: Arc<Mutex<State>>,
}
impl MockManageAvatar {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn upload_result(&self, value: Result<AvatarResult, UsecaseError>) -> &Self {
        self.state.lock().unwrap().upload = Some(value);
        self
    }
    pub fn read_result(&self, value: Result<Option<String>, UsecaseError>) -> &Self {
        self.state.lock().unwrap().read = Some(value);
        self
    }
    pub fn remove_result(&self, value: Result<(), UsecaseError>) -> &Self {
        self.state.lock().unwrap().remove = Some(value);
        self
    }
}
impl ManageAvatar for MockManageAvatar {
    fn upload_avatar<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: UploadAvatar,
    ) -> UsecaseFuture<'a, AvatarResult> {
        let r = self.state.lock().unwrap().upload.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn remove_avatar<'a>(&'a self, _context: &'a AppContext) -> UsecaseFuture<'a, ()> {
        let r = self.state.lock().unwrap().remove.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
    fn read_avatar_url<'a>(
        &'a self,
        _context: &'a AppContext,
    ) -> UsecaseFuture<'a, Option<String>> {
        let r = self.state.lock().unwrap().read.take();
        Box::pin(async move {
            r.unwrap_or(Err(UsecaseError::Repository(
                RepositoryError::Unimplemented,
            )))
        })
    }
}
