use crate::{Entry, Id, Player, ScoresError};

type Answer<T> = Result<T, ScoresError>;
pub(crate) async fn sign_in() -> Answer<Player> {
    Err(ScoresError::Unsupported)
}
pub(crate) async fn submit(_: Id, _: i64) -> Answer<()> {
    Err(ScoresError::Unsupported)
}
pub(crate) async fn top(_: Id, _: u8) -> Answer<Vec<Entry>> {
    Err(ScoresError::Unsupported)
}
pub(crate) async fn achieve(_: Id, _: u8) -> Answer<()> {
    Err(ScoresError::Unsupported)
}
pub(crate) async fn show(_: Option<Id>) -> Answer<()> {
    Err(ScoresError::Unsupported)
}
