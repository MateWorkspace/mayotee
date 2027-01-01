use backend::domain::{
    models::{AppContext, RepositoryError, UsecaseError},
    usecases::{
        UsecaseFuture,
        profile::email_verify::{EmailVerificationChallenge, ManageEmailVerification, VerifyEmail},
    },
};
#[derive(Clone, Default)]
pub struct MockManageEmailVerification;
impl MockManageEmailVerification {
    pub fn new() -> Self {
        Self
    }
}
impl ManageEmailVerification for MockManageEmailVerification {
    fn send_email_verification<'a>(
        &'a self,
        _context: &'a AppContext,
    ) -> UsecaseFuture<'a, EmailVerificationChallenge> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
    fn verify_email<'a>(
        &'a self,
        _context: &'a AppContext,
        _input: VerifyEmail,
    ) -> UsecaseFuture<'a, ()> {
        Box::pin(async { Err(UsecaseError::Repository(RepositoryError::Unimplemented)) })
    }
}
