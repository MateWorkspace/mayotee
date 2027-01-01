use sqlx::{Row, postgres::PgRow};

use crate::domain::contracts::repository::user::UserView;

use super::user;

pub(crate) fn decode(row: &PgRow) -> Result<UserView, sqlx::Error> {
    Ok(UserView {
        user: user::decode(row)?,
        username: row.try_get("username")?,
        email: row.try_get("email")?,
    })
}
