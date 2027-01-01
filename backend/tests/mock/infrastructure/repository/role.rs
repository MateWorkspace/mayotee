use backend::domain::{
    contracts::{
        repository::{
            RepositoryFuture,
            role::{CreateArgs, ListArgs, RoleRepository, UpdateArgs},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, RepositoryError, entity::Role},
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
    FindBySlug {
        tx: bool,
        slug: String,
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
    create: VecDeque<Result<Role, RepositoryError>>,
    find_by_id: VecDeque<Result<Option<Role>, RepositoryError>>,
    find_by_slug: VecDeque<Result<Option<Role>, RepositoryError>>,
    list: VecDeque<Result<PageSlice<Role>, RepositoryError>>,
    update: VecDeque<Result<Role, RepositoryError>>,
    delete: VecDeque<Result<(), RepositoryError>>,
    calls: Vec<Call>,
}

#[derive(Clone, Default)]
pub struct MockRoleRepository {
    state: Arc<Mutex<State>>,
}

impl MockRoleRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_create(&self, value: Result<Role, RepositoryError>) -> &Self {
        self.state.lock().unwrap().create.push_back(value);
        self
    }
    pub fn push_find_by_id(&self, value: Result<Option<Role>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_id.push_back(value);
        self
    }
    pub fn push_find_by_slug(&self, value: Result<Option<Role>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_slug.push_back(value);
        self
    }
    pub fn push_list(&self, value: Result<PageSlice<Role>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().list.push_back(value);
        self
    }
    pub fn push_update(&self, value: Result<Role, RepositoryError>) -> &Self {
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

impl RoleRepository for MockRoleRepository {
    fn create<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, Role> {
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
    ) -> RepositoryFuture<'a, Option<Role>> {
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
    fn find_by_slug<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        slug: &'a str,
    ) -> RepositoryFuture<'a, Option<Role>> {
        self.state.lock().unwrap().calls.push(Call::FindBySlug {
            tx: tx.is_some(),
            slug: slug.to_owned(),
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_by_slug
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn list<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        filter: ListArgs,
    ) -> RepositoryFuture<'a, PageSlice<Role>> {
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
    ) -> RepositoryFuture<'a, Role> {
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
