use std::sync::Arc;

use sqlx::PgPool;

use crate::domain::{
    contracts::{
        repository::{
            RepositoryFuture,
            base_auth::{BaseAuthRepository, CreateArgs, UpdateArgs},
        },
        utility::{Logger, transactor::TransactionContext},
    },
    models::{AppContext, RepositoryError, entity::BaseAuth},
};

use super::{
    super::shared::{
        error::{OperationError, finish, require_affected},
        executor::PgExecutor,
        scan,
    },
    postgres_query as query,
};

pub struct PostgresBaseAuth {
    database: PgPool,
    logger: Arc<dyn Logger>,
}

impl PostgresBaseAuth {
    pub fn new(database: PgPool, logger: Arc<dyn Logger>) -> Self {
        Self { database, logger }
    }
}

impl BaseAuthRepository for PostgresBaseAuth {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async move {
            let result: Result<BaseAuth, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::create(&input);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::base_auth::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/create",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async move {
            let result: Result<Option<BaseAuth>, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::find_by_id(id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::base_auth::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/find_by_id",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn find_by_user_id<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        user_id: i64,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async move {
            let result: Result<Option<BaseAuth>, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::find_by_user_id(user_id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::base_auth::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/find_by_user_id",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn find_by_login<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        identifier: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async move {
            let result: Result<Option<BaseAuth>, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::find_by_login(identifier);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::base_auth::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/find_by_login",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn find_for_password_reset<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        identifier: &'a str,
    ) -> RepositoryFuture<'a, Option<BaseAuth>> {
        Box::pin(async move {
            let result: Result<Option<BaseAuth>, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::find_for_password_reset(identifier);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::base_auth::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/find_for_password_reset",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn update<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
        changes: UpdateArgs,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async move {
            let result: Result<BaseAuth, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::update(id, &changes);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::base_auth::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/update",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn mark_email_verified<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
        updated_by: Option<i64>,
    ) -> RepositoryFuture<'a, BaseAuth> {
        Box::pin(async move {
            let result: Result<BaseAuth, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::mark_email_verified(id, updated_by);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::base_auth::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/mark_email_verified",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }

    fn delete<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, ()> {
        Box::pin(async move {
            let result: Result<(), OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::delete(id);
                require_affected(
                    executor.execute(query.build()).await?.rows_affected(),
                    || RepositoryError::BaseAuthNotFound,
                )
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/base_auth/delete",
                result,
                || RepositoryError::BaseAuthNotFound,
            )
        })
    }
}
