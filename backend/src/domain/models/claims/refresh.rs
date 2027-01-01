/// Minimal identity and role embedded in a signed refresh token.
///
/// Refreshing never restores grants by itself; application code must recheck live
/// identity and membership before issuing new tokens.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefreshClaims {
    pub user_id: i64,
    pub role_id: i64,
}
