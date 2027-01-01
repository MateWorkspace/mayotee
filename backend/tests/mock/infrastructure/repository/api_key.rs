use backend::domain::{
    contracts::{
        repository::{
            Pagination, RepositoryFuture,
            api_key::{ApiKeyAuth, ApiKeyRepository, CreateArgs, ListArgs, RotateArgs},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, RepositoryError, entity::ApiKey},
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
    ListByUser {
        tx: bool,
        user_id: i64,
        limit: u32,
        offset: u32,
    },
    ListAll {
        tx: bool,
        filter: ListArgs,
    },
    HashesByUser {
        tx: bool,
        user_id: i64,
    },
    Rotate {
        tx: bool,
        id: i64,
        input: RotateArgs,
    },
    SetActive {
        tx: bool,
        id: i64,
        is_active: bool,
        updated_by: Option<i64>,
    },
    Delete {
        tx: bool,
        id: i64,
    },
    DeleteByUserId {
        tx: bool,
        user_id: i64,
    },
    FindAuthByHash {
        tx: bool,
        hash: String,
    },
}

#[derive(Default)]
struct State {
    create: VecDeque<Result<ApiKey, RepositoryError>>,
    find_by_id: VecDeque<Result<Option<ApiKey>, RepositoryError>>,
    list_by_user: VecDeque<Result<PageSlice<ApiKey>, RepositoryError>>,
    list_all: VecDeque<Result<PageSlice<ApiKey>, RepositoryError>>,
    hashes_by_user: VecDeque<Result<Vec<String>, RepositoryError>>,
    rotate: VecDeque<Result<ApiKey, RepositoryError>>,
    set_active: VecDeque<Result<ApiKey, RepositoryError>>,
    delete: VecDeque<Result<ApiKey, RepositoryError>>,
    delete_by_user_id: VecDeque<Result<Vec<String>, RepositoryError>>,
    find_auth_by_hash: VecDeque<Result<Option<ApiKeyAuth>, RepositoryError>>,
    calls: Vec<Call>,
}

#[derive(Clone, Default)]
pub struct MockApiKeyRepository {
    state: Arc<Mutex<State>>,
}

impl MockApiKeyRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_create(&self, value: Result<ApiKey, RepositoryError>) -> &Self {
        self.state.lock().unwrap().create.push_back(value);
        self
    }
    pub fn push_find_by_id(&self, value: Result<Option<ApiKey>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find_by_id.push_back(value);
        self
    }
    pub fn push_list_by_user(&self, value: Result<PageSlice<ApiKey>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().list_by_user.push_back(value);
        self
    }
    pub fn push_list_all(&self, value: Result<PageSlice<ApiKey>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().list_all.push_back(value);
        self
    }
    pub fn push_hashes_by_user(&self, value: Result<Vec<String>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().hashes_by_user.push_back(value);
        self
    }
    pub fn push_rotate(&self, value: Result<ApiKey, RepositoryError>) -> &Self {
        self.state.lock().unwrap().rotate.push_back(value);
        self
    }
    pub fn push_set_active(&self, value: Result<ApiKey, RepositoryError>) -> &Self {
        self.state.lock().unwrap().set_active.push_back(value);
        self
    }
    pub fn push_delete(&self, value: Result<ApiKey, RepositoryError>) -> &Self {
        self.state.lock().unwrap().delete.push_back(value);
        self
    }
    pub fn push_delete_by_user_id(&self, value: Result<Vec<String>, RepositoryError>) -> &Self {
        self.state
            .lock()
            .unwrap()
            .delete_by_user_id
            .push_back(value);
        self
    }
    pub fn push_find_auth_by_hash(
        &self,
        value: Result<Option<ApiKeyAuth>, RepositoryError>,
    ) -> &Self {
        self.state
            .lock()
            .unwrap()
            .find_auth_by_hash
            .push_back(value);
        self
    }
    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().unwrap().calls.clone()
    }
}

impl ApiKeyRepository for MockApiKeyRepository {
    fn create<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, ApiKey> {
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
    ) -> RepositoryFuture<'a, Option<ApiKey>> {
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
    fn list_by_user<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
        pagination: Pagination,
    ) -> RepositoryFuture<'a, PageSlice<ApiKey>> {
        self.state.lock().unwrap().calls.push(Call::ListByUser {
            tx: tx.is_some(),
            user_id,
            limit: pagination.limit,
            offset: pagination.offset,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .list_by_user
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn list_all<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        filter: ListArgs,
    ) -> RepositoryFuture<'a, PageSlice<ApiKey>> {
        self.state.lock().unwrap().calls.push(Call::ListAll {
            tx: tx.is_some(),
            filter,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .list_all
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn hashes_by_user<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Vec<String>> {
        self.state.lock().unwrap().calls.push(Call::HashesByUser {
            tx: tx.is_some(),
            user_id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .hashes_by_user
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn rotate<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
        input: RotateArgs,
    ) -> RepositoryFuture<'a, ApiKey> {
        self.state.lock().unwrap().calls.push(Call::Rotate {
            tx: tx.is_some(),
            id,
            input,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .rotate
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn set_active<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
        is_active: bool,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, ApiKey> {
        self.state.lock().unwrap().calls.push(Call::SetActive {
            tx: tx.is_some(),
            id,
            is_active,
            updated_by,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .set_active
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn delete<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, ApiKey> {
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
    fn delete_by_user_id<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Vec<String>> {
        self.state.lock().unwrap().calls.push(Call::DeleteByUserId {
            tx: tx.is_some(),
            user_id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .delete_by_user_id
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find_auth_by_hash<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        hashed_key: &'a str,
    ) -> RepositoryFuture<'a, Option<ApiKeyAuth>> {
        self.state.lock().unwrap().calls.push(Call::FindAuthByHash {
            tx: tx.is_some(),
            hash: hashed_key.to_owned(),
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_auth_by_hash
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
}
