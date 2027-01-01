use backend::domain::{
    contracts::{
        repository::{
            Pagination, RepositoryFuture,
            user::{CreateArgs, ListArgs, UpdateArgs, UserRepository, UserView},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, RepositoryError, entity::User},
    usecases::PageSlice,
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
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
    List {
        tx: bool,
        filter: ListArgs,
    },
    Update {
        tx: bool,
        id: i64,
        changes: UpdateArgs,
    },
    Delete {
        tx: bool,
        id: i64,
    },
}

#[derive(Default)]
struct State {
    create: VecDeque<Result<User, RepositoryError>>,
    find_by_id: VecDeque<Result<Option<UserView>, RepositoryError>>,
    list: VecDeque<Result<PageSlice<UserView>, RepositoryError>>,
    update: VecDeque<Result<User, RepositoryError>>,
    delete: VecDeque<Result<(), RepositoryError>>,
    calls: Vec<Call>,
}

#[derive(Clone, Default)]
pub struct MockUserRepository {
    state: Arc<Mutex<State>>,
}

impl MockUserRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_create(&self, value: Result<User, RepositoryError>) -> &Self {
        self.state.lock().unwrap().create.push_back(value);
        self
    }
    pub fn push_find_by_id(&self, value: Result<Option<UserView>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_id.push_back(value);
        self
    }
    pub fn push_list(&self, value: Result<PageSlice<UserView>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().list.push_back(value);
        self
    }
    pub fn push_update(&self, value: Result<User, RepositoryError>) -> &Self {
        self.state.lock().unwrap().update.push_back(value);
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

impl UserRepository for MockUserRepository {
    fn create<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, User> {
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
    ) -> RepositoryFuture<'a, Option<UserView>> {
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
    fn list<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        filter: ListArgs,
    ) -> RepositoryFuture<'a, PageSlice<UserView>> {
        self.state.lock().unwrap().calls.push(Call::List {
            tx: tx.is_some(),
            filter,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .list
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
    ) -> RepositoryFuture<'a, User> {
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

#[allow(dead_code)]
fn _pagination(_: Pagination) {}
