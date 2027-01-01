use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError},
    usecases::{
        UsecaseFuture,
        profile::password::{ChangePassword, ChangePasswordInput},
    },
};
#[derive(Clone, Default)]
pub struct MockChangePassword;
impl MockChangePassword {
    pub fn new() -> Self {
        Self
    }
}
impl ChangePassword for MockChangePassword {
    fn change_password<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: ChangePasswordInput,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
}
