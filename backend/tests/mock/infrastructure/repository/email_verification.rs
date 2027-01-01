use backend::domain::{
    contracts::{
        repository::{
            RepositoryFuture,
            email_verification::{CreateArgs, EmailVerificationRepository},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, RepositoryError, entity::EmailVerification},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

#[derive(Clone, Debug)]
pub enum Call {
    Upsert { tx: bool, input: CreateArgs },
    FindBySession { tx: bool, session: String },
    FindByUser { tx: bool, user_id: i64 },
    RecordFailure { tx: bool, id: i64 },
    DeleteBySession { tx: bool, session: String },
    DeleteByUser { tx: bool, user_id: i64 },
}

#[derive(Default)]
struct State {
    upsert: VecDeque<Result<EmailVerification, RepositoryError>>,
    find_by_session: VecDeque<Result<Option<EmailVerification>, RepositoryError>>,
    find_by_user: VecDeque<Result<Option<EmailVerification>, RepositoryError>>,
    record_failure: VecDeque<Result<i32, RepositoryError>>,
    delete_by_session: VecDeque<Result<(), RepositoryError>>,
    delete_by_user: VecDeque<Result<(), RepositoryError>>,
    calls: Vec<Call>,
}

#[derive(Clone, Default)]
pub struct MockEmailVerificationRepository {
    state: Arc<Mutex<State>>,
}

impl MockEmailVerificationRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_upsert(&self, value: Result<EmailVerification, RepositoryError>) -> &Self {
        self.state.lock().unwrap().upsert.push_back(value);
        self
    }
    pub fn push_find_by_session(
        &self,
        value: Result<Option<EmailVerification>, RepositoryError>,
    ) -> &Self {
        self.state.lock().unwrap().find_by_session.push_back(value);
        self
    }
    pub fn push_find_by_user(
        &self,
        value: Result<Option<EmailVerification>, RepositoryError>,
    ) -> &Self {
        self.state.lock().unwrap().find_by_user.push_back(value);
        self
    }
    pub fn push_record_failure(&self, value: Result<i32, RepositoryError>) -> &Self {
        self.state.lock().unwrap().record_failure.push_back(value);
        self
    }
    pub fn push_delete_by_session(&self, value: Result<(), RepositoryError>) -> &Self {
        self.state
            .lock()
            .unwrap()
            .delete_by_session
            .push_back(value);
        self
    }
    pub fn push_delete_by_user(&self, value: Result<(), RepositoryError>) -> &Self {
        self.state.lock().unwrap().delete_by_user.push_back(value);
        self
    }
    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().unwrap().calls.clone()
    }
}

impl EmailVerificationRepository for MockEmailVerificationRepository {
    fn upsert<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, EmailVerification> {
        self.state.lock().unwrap().calls.push(Call::Upsert {
            tx: tx.is_some(),
            input,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .upsert
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find_by_session<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, Option<EmailVerification>> {
        self.state.lock().unwrap().calls.push(Call::FindBySession {
            tx: tx.is_some(),
            session: session_id.to_owned(),
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_by_session
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find_by_user<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Option<EmailVerification>> {
        self.state.lock().unwrap().calls.push(Call::FindByUser {
            tx: tx.is_some(),
            user_id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_by_user
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn record_failure<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, i32> {
        self.state.lock().unwrap().calls.push(Call::RecordFailure {
            tx: tx.is_some(),
            id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .record_failure
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn delete_by_session<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, ()> {
        self.state
            .lock()
            .unwrap()
            .calls
            .push(Call::DeleteBySession {
                tx: tx.is_some(),
                session: session_id.to_owned(),
            });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .delete_by_session
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn delete_by_user<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
    ) -> RepositoryFuture<'a, ()> {
        self.state.lock().unwrap().calls.push(Call::DeleteByUser {
            tx: tx.is_some(),
            user_id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .delete_by_user
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
}
