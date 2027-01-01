use backend::domain::{
    contracts::{
        repository::{
            Pagination, RepositoryFuture,
            role_permission::{GrantArgs, RolePermissionRepository},
        },
        utility::transactor::TransactionContext,
    },
    models::{AppContext, RepositoryError, entity::RolePermission},
};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

#[derive(Clone, Debug)]
pub enum Call {
    Grant {
        tx: bool,
        input: GrantArgs,
    },
    Find {
        tx: bool,
        role_id: i64,
        permission_id: i64,
    },
    FindByRoleSlug {
        tx: bool,
        role_slug: String,
    },
    ListByRole {
        tx: bool,
        role_id: i64,
        limit: u32,
        offset: u32,
    },
    Revoke {
        tx: bool,
        role_id: i64,
        permission_id: i64,
    },
}

#[derive(Default)]
struct State {
    grant: VecDeque<Result<RolePermission, RepositoryError>>,
    find: VecDeque<Result<Option<RolePermission>, RepositoryError>>,
    find_by_role_slug: VecDeque<Result<Vec<String>, RepositoryError>>,
    list_by_role: VecDeque<Result<Vec<RolePermission>, RepositoryError>>,
    revoke: VecDeque<Result<(), RepositoryError>>,
    calls: Vec<Call>,
}

#[derive(Clone, Default)]
pub struct MockRolePermissionRepository {
    state: Arc<Mutex<State>>,
}

impl MockRolePermissionRepository {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn push_grant(&self, value: Result<RolePermission, RepositoryError>) -> &Self {
        self.state.lock().unwrap().grant.push_back(value);
        self
    }
    pub fn push_find(&self, value: Result<Option<RolePermission>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().find.push_back(value);
        self
    }
    pub fn push_find_by_role_slug(&self, value: Result<Vec<String>, RepositoryError>) -> &Self {
        self.state
            .lock()
            .unwrap()
            .find_by_role_slug
            .push_back(value);
        self
    }
    pub fn push_list_by_role(&self, value: Result<Vec<RolePermission>, RepositoryError>) -> &Self {
        self.state.lock().unwrap().list_by_role.push_back(value);
        self
    }
    pub fn push_revoke(&self, value: Result<(), RepositoryError>) -> &Self {
        self.state.lock().unwrap().revoke.push_back(value);
        self
    }
    pub fn calls(&self) -> Vec<Call> {
        self.state.lock().unwrap().calls.clone()
    }
}

impl RolePermissionRepository for MockRolePermissionRepository {
    fn grant<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: GrantArgs,
    ) -> RepositoryFuture<'a, RolePermission> {
        self.state.lock().unwrap().calls.push(Call::Grant {
            tx: tx.is_some(),
            input,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .grant
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        role_id: i64,
        permission_id: i64,
    ) -> RepositoryFuture<'a, Option<RolePermission>> {
        self.state.lock().unwrap().calls.push(Call::Find {
            tx: tx.is_some(),
            role_id,
            permission_id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn find_by_role_slug<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        role_slug: &'a str,
    ) -> RepositoryFuture<'a, Vec<String>> {
        self.state.lock().unwrap().calls.push(Call::FindByRoleSlug {
            tx: tx.is_some(),
            role_slug: role_slug.to_owned(),
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .find_by_role_slug
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn list_by_role<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        role_id: i64,
        pagination: Pagination,
    ) -> RepositoryFuture<'a, Vec<RolePermission>> {
        self.state.lock().unwrap().calls.push(Call::ListByRole {
            tx: tx.is_some(),
            role_id,
            limit: pagination.limit,
            offset: pagination.offset,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .list_by_role
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
    fn revoke<'a>(
        &'a self,
        _context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        role_id: i64,
        permission_id: i64,
    ) -> RepositoryFuture<'a, ()> {
        self.state.lock().unwrap().calls.push(Call::Revoke {
            tx: tx.is_some(),
            role_id,
            permission_id,
        });
        Box::pin(async move {
            self.state
                .lock()
                .unwrap()
                .revoke
                .pop_front()
                .unwrap_or(Err(RepositoryError::Unimplemented))
        })
    }
}
