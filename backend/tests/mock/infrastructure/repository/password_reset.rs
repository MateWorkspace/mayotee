use backend::domain::{
    contracts::{
        repository::{
            RepositoryFuture,
            password_reset::{CreateArgs, PasswordResetRepository},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, RepositoryError, entity::PasswordReset},
};
use chrono::{DateTime, Utc};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

#[derive(Clone, Debug)]
pub enum Call {
    Upsert {
        tx: bool,
        input: CreateArgs,
    },
    FindBySession {
        tx: bool,
        session: String,
    },
    FindByUser {
        tx: bool,
        user_id: i64,
    },
    RecordFailure {
        tx: bool,
        id: i64,
    },
    MarkVerified {
        tx: bool,
        id: i64,
        expires_at: DateTime<Utc>,
        verified_at: DateTime<Utc>,
    },
    DeleteBySession {
        tx: bool,
        session: String,
    },
    DeleteByUser {
        tx: bool,
        user_id: i64,
    },
    Complete {
        tx: bool,
        user_id: i64,
        password_hash: String,
        session: String,
    },
}

#[derive(Default)]
struct State {
    upsert: VecDeque<Result<PasswordReset, RepositoryError>>,
    find_by_session: VecDeque<Result<Option<PasswordReset>, RepositoryError>>,
    find_by_user: VecDeque<Result<Option<PasswordReset>, RepositoryError>>,
    record_failure: VecDeque<Result<i32, RepositoryError>>,
    mark_verified: VecDeque<Result<PasswordReset, RepositoryError>>,
    delete_by_session: VecDeque<Result<(), RepositoryError>>,
    delete_by_user: VecDeque<Result<(), RepositoryError>>,
    complete: VecDeque<Result<(), RepositoryError>>,
    calls: Vec<Call>,
}

#[derive(Clone, Default)]
pub struct MockPasswordResetRepository {
    state: Arc<Mutex<State>>,
}

impl MockPasswordResetRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_upsert(&self, value: Result<PasswordReset, RepositoryError>) -> &Self {
        self.state.lock().unwrap().upsert.push_back(value);
        self
    }
    pub fn push_find_by_session(
        &self,
        value: Result<Option<PasswordReset>, RepositoryError>,
    ) -> &Self {
        self.state.lock().unwrap().find_by_session.push_back(value);
        self
    }
    pub fn push_find_by_user(
        &self,
        value: Result<Option<PasswordReset>, RepositoryError>,
    ) -> &Self {
        self.state.lock().unwrap().find_by_user.push_back(value);
        self
    }
    pub fn push_record_failure(&self, value: Result<i32, RepositoryError>) -> &Self {
        self.state.lock().unwrap().record_failure.push_back(value);
        self
    }
    pub fn push_mark_verified(&self, value: Result<PasswordReset, RepositoryError>) -> &Self {
        self.state.lock().unwrap().mark_verified.push_back(value);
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
    pub fn push_complete(&self, value: Result<(), RepositoryError>) -> &Self {
        self.state.lock().unwrap().complete.push_back(value);
        self
    }
    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().unwrap().calls.clone()
    }
}

impl PasswordResetRepository for MockPasswordResetRepository {
    fn upsert<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, PasswordReset> {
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
    ) -> RepositoryFuture<'a, Option<PasswordReset>> {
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
    ) -> RepositoryFuture<'a, Option<PasswordReset>> {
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
    fn mark_verified<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
        expires_at: DateTime<Utc>,
        verified_at: DateTime<Utc>,
    ) -> RepositoryFuture<'a, PasswordReset> {
        self.state.lock().unwrap().calls.push(Call::MarkVerified {
            tx: tx.is_some(),
            id,
            expires_at,
            verified_at,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .mark_verified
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
    fn complete<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
        password_hash: &'a str,
        session_id: &'a str,
    ) -> RepositoryFuture<'a, ()> {
        self.state.lock().unwrap().calls.push(Call::Complete {
            tx: tx.is_some(),
            user_id,
            password_hash: password_hash.to_owned(),
            session: session_id.to_owned(),
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .complete
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
}
