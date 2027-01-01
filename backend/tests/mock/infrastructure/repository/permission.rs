use backend::domain::{
    contracts::{
        repository::{
            RepositoryFuture,
            permission::{ListArgs, PermissionRepository},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, RepositoryError, entity::Permission},
    usecases::PageSlice,
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

#[derive(Clone, Debug)]
pub enum Call {
    FindById { tx: bool, id: i64 },
    FindBySlug { tx: bool, slug: String },
    List { tx: bool, filter: ListArgs },
    ListBySlugs { tx: bool, slugs: Vec<String> },
}

#[derive(Default)]
struct State {
    find_by_id: VecDeque<Result<Option<Permission>, RepositoryError>>,
    find_by_slug: VecDeque<Result<Option<Permission>, RepositoryError>>,
    list: VecDeque<Result<PageSlice<Permission>, RepositoryError>>,
    list_by_slugs: VecDeque<Result<Vec<Permission>, RepositoryError>>,
    calls: Vec<Call>,
}

#[derive(Clone, Default)]
pub struct MockPermissionRepository {
    state: Arc<Mutex<State>>,
}

impl MockPermissionRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_find_by_id(&self, value: Result<Option<Permission>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_id.push_back(value);
        self
    }
    pub fn push_find_by_slug(&self, value: Result<Option<Permission>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_slug.push_back(value);
        self
    }
    pub fn push_list(&self, value: Result<PageSlice<Permission>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().list.push_back(value);
        self
    }
    pub fn push_list_by_slugs(&self, value: Result<Vec<Permission>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().list_by_slugs.push_back(value);
        self
    }
    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().unwrap().calls.clone()
    }
}

impl PermissionRepository for MockPermissionRepository {
    fn find_by_id<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<Permission>> {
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
    ) -> RepositoryFuture<'a, Option<Permission>> {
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
    ) -> RepositoryFuture<'a, PageSlice<Permission>> {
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
    fn list_by_slugs<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        slugs: Vec<String>,
    ) -> RepositoryFuture<'a, Vec<Permission>> {
        self.state.lock().unwrap().calls.push(Call::ListBySlugs {
            tx: tx.is_some(),
            slugs,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .list_by_slugs
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
}
