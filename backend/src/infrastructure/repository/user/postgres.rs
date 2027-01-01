use std::sync::Arc;

use sqlx::PgPool;

use crate::domain::{
    contracts::{
        repository::{
            RepositoryFuture,
            user::{CreateArgs, ListArgs, UpdateArgs, UserRepository, UserView},
        },
        utility::{Logger, transactor::TransactionContext},
    },
    models::{AppContext, RepositoryError, entity::User},
    usecases::PageSlice,
};

use super::{
    super::shared::{
        error::{OperationError, finish, require_affected},
        executor::PgExecutor,
        query::count_total,
        scan,
    },
    postgres_query as query,
};

pub struct PostgresUser {
    database: PgPool,
    logger: Arc<dyn Logger>,
}

impl PostgresUser {
    pub fn new(database: PgPool, logger: Arc<dyn Logger>) -> Self {
        Self { database, logger }
    }
}

impl UserRepository for PostgresUser {
    fn create<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        input: CreateArgs,
    ) -> RepositoryFuture<'a, User> {
        Box::pin(async move {
            let result: Result<User, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::create(&input);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::user::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/user/create",
                result,
                || RepositoryError::UserNotFound,
            )
        })
    }

    fn find_by_id<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
    ) -> RepositoryFuture<'a, Option<UserView>> {
        Box::pin(async move {
            let result: Result<Option<UserView>, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::find_by_id(id);
                match executor.fetch_optional(query.build()).await? {
                    Some(row) => Ok(Some(scan::user_view::decode(&row)?)),
                    None => Ok(None),
                }
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/user/find_by_id",
                result,
                || RepositoryError::UserNotFound,
            )
        })
    }

    fn list<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        filter: ListArgs,
    ) -> RepositoryFuture<'a, PageSlice<UserView>> {
        Box::pin(async move {
            let result: Result<PageSlice<UserView>, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::list(&filter);
                let rows = executor.fetch_all(query.build()).await?;
                let mut items = Vec::with_capacity(rows.len());
                for row in &rows {
                    items.push(scan::user_view::decode(row)?);
                }

                let mut counting = query::count(&filter);
                let total = count_total(&executor.fetch_one(counting.build()).await?)?;
                Ok(PageSlice::new(items, total))
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/user/list",
                result,
                || RepositoryError::UserNotFound,
            )
        })
    }

    fn update<'a>(
        &'a self,
        context: &'a AppContext,
        tx: Option<&'a mut dyn TransactionContext>,
        id: i64,
        changes: UpdateArgs,
    ) -> RepositoryFuture<'a, User> {
        Box::pin(async move {
            let result: Result<User, OperationError> = async {
                let mut executor = PgExecutor::resolve(&self.database, tx)?;
                let mut query = query::update(id, &changes);
                let row = executor.fetch_one(query.build()).await?;
                Ok(scan::user::decode(&row)?)
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/user/update",
                result,
                || RepositoryError::UserNotFound,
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
                    || RepositoryError::UserNotFound,
                )
            }
            .await;
            finish(
                self.logger.as_ref(),
                context,
                "repository/user/delete",
                result,
                || RepositoryError::UserNotFound,
            )
        })
    }
}
