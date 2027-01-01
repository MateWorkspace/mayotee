use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

use backend::domain::{
    contracts::{
        repository::{
            RepositoryFuture,
            base_auth::{BaseAuthRepository, CreateArgs, UpdateArgs},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, RepositoryError, entity::BaseAuth},
};

#[derive(Clone, Debug)]
pub enum Call {
    Create {
        tx: bool,
        input: CreateArgs,
    },
    FindById {
        tx: bool,
        id: i64,
    },
    FindByUserId {
        tx: bool,
        user_id: i64,
    },
    FindByLogin {
        tx: bool,
        identifier: String,
    },
    FindForPasswordReset {
        tx: bool,
        identifier: String,
    },
    Update {
        tx: bool,
        id: i64,
        changes: UpdateArgs,
    },
    MarkEmailVerified {
        tx: bool,
        id: i64,
        updated_by: Option<i64>,
    },
    Delete {
        tx: bool,
        id: i64,
    },
}

#[derive(Default)]
struct State {
    create: VecDeque<Result<BaseAuth, RepositoryError>>,
    find_by_id: VecDeque<Result<Option<BaseAuth>, RepositoryError>>,
    find_by_user_id: VecDeque<Result<Option<BaseAuth>, RepositoryError>>,
    find_by_login: VecDeque<Result<Option<BaseAuth>, RepositoryError>>,
    find_for_password_reset: VecDeque<Result<Option<BaseAuth>, RepositoryError>>,
    update: VecDeque<Result<BaseAuth, RepositoryError>>,
    mark_email_verified: VecDeque<Result<BaseAuth, RepositoryError>>,
    delete: VecDeque<Result<(), RepositoryError>>,
    calls: Vec<Call>,
}

#[derive(Clone, Default)]
pub struct MockBaseAuthRepository {
    state: Arc<Mutex<State>>,
}

impl MockBaseAuthRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_create(&self, value: Result<BaseAuth, RepositoryError>) -> &Self {
        self.state.lock().unwrap().create.push_back(value);
        self
    }
    pub fn push_find_by_id(&self, value: Result<Option<BaseAuth>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_id.push_back(value);
        self
    }
    pub fn push_find_by_user_id(&self, value: Result<Option<BaseAuth>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_user_id.push_back(value);
        self
    }
    pub fn push_find_by_login(&self, value: Result<Option<BaseAuth>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_login.push_back(value);
        self
    }
    pub fn push_find_for_password_reset(
        &self,
        value: Result<Option<BaseAuth>, RepositoryError>,
    ) -> &Self {
        self.state
            .lock()
            .unwrap()
            .find_for_password_reset
            .push_back(value);
        self
    }
    pub fn push_update(&self, value: Result<BaseAuth, RepositoryError>) -> &Self {
        self.state.lock().unwrap().update.push_back(value);
        self
    }
    pub fn push_mark_email_verified(&self, value: Result<BaseAuth, RepositoryError>) -> &Self {
        self.state
            .lock()
            .unwrap()
            .mark_email_verified
            .push_back(value);
        self
    }
    pub fn push_delete(&self, value: Result<(), RepositoryError>) -> &Self {
        self.state.lock().unwrap().delete.push_back(value);
        self
    }
    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().unwrap().calls.clone()
    }
}

impl BaseAuthRepository for MockBaseAuthRepository {
    fn create<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        self.state.lock().unwrap().calls.push(Call::Create {
            tx: tx.is_some(),
            input,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .create
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find_by_id<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        self.state.lock().unwrap().calls.push(Call::FindById {
            tx: tx.is_some(),
            id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_by_id
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find_by_user_id<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        self.state.lock().unwrap().calls.push(Call::FindByUserId {
            tx: tx.is_some(),
            user_id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_by_user_id
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find_by_login<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        identifier: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        self.state.lock().unwrap().calls.push(Call::FindByLogin {
            tx: tx.is_some(),
            identifier: identifier.to_owned(),
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_by_login
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find_for_password_reset<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        identifier: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        self.state
            .lock()
            .unwrap()
            .calls
            .push(Call::FindForPasswordReset {
                tx: tx.is_some(),
                identifier: identifier.to_owned(),
            });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_for_password_reset
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn update<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
        changes: UpdateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        self.state.lock().unwrap().calls.push(Call::Update {
            tx: tx.is_some(),
            id,
            changes,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .update
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn mark_email_verified<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        self.state
            .lock()
            .unwrap()
            .calls
            .push(Call::MarkEmailVerified {
                tx: tx.is_some(),
                id,
                updated_by,
            });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .mark_email_verified
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn delete<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, ()> {
        self.state.lock().unwrap().calls.push(Call::Delete {
            tx: tx.is_some(),
            id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .delete
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
}
