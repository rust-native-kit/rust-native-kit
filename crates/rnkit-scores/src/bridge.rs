//! Swift and Kotlin take the same JSON requests and give the same answers.
//! An answer has the number of its request.
use crate::{Entry, Id, Player, ScoresError, platform::send};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
};
use tokio::sync::oneshot;

#[derive(Serialize)]
#[serde(tag = "ask", rename_all = "snake_case")]
enum Request {
    SignIn,
    Submit { id: String, score: i64 },
    Top { id: String, count: u8 },
    Achieve { id: String, percent: u8 },
    Show { id: Option<String> },
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Response<T> {
    Ok(T),
    Error(ScoresError),
}
#[derive(Default)]
struct Waiting {
    last: u64,
    answers: Option<HashMap<u64, oneshot::Sender<String>>>,
}
static WAITING: Mutex<Waiting> = Mutex::new(Waiting {
    last: 0,
    answers: None,
});
fn waiting() -> MutexGuard<'static, Waiting> {
    WAITING.lock().unwrap_or_else(|e| e.into_inner())
}
fn failed(error: impl std::fmt::Display) -> ScoresError {
    ScoresError::Failed(error.to_string())
}

async fn ask<T: DeserializeOwned>(request: Request) -> Result<T, ScoresError> {
    let text = serde_json::to_string(&request).map_err(failed)?;
    let (reply, answer) = oneshot::channel();
    let number = {
        let mut waiting = waiting();
        waiting.last += 1;
        let number = waiting.last;
        waiting
            .answers
            .get_or_insert_default()
            .insert(number, reply);
        number
    };
    if !send(number, &text) {
        waiting().answers.get_or_insert_default().remove(&number);
        return Err(ScoresError::Unsupported);
    }
    read(&answer.await.map_err(failed)?)
}
fn read<T: DeserializeOwned>(text: &str) -> Result<T, ScoresError> {
    match serde_json::from_str(text).map_err(failed)? {
        Response::Ok(value) => Ok(value),
        Response::Error(error) => Err(error),
    }
}
/// Swift and Kotlin call this from any thread.
pub(crate) fn received(number: u64, text: String) {
    let reply = waiting()
        .answers
        .as_mut()
        .and_then(|all| all.remove(&number));
    if let Some(reply) = reply {
        let _ = reply.send(text);
    }
}

pub(crate) async fn sign_in() -> Result<Player, ScoresError> {
    ask(Request::SignIn).await
}
pub(crate) async fn submit(board: Id, score: i64) -> Result<(), ScoresError> {
    let id = board.here()?;
    ask(Request::Submit { id, score }).await
}
pub(crate) async fn top(board: Id, count: u8) -> Result<Vec<Entry>, ScoresError> {
    let id = board.here()?;
    ask(Request::Top { id, count }).await
}
pub(crate) async fn achieve(achievement: Id, percent: u8) -> Result<(), ScoresError> {
    let id = achievement.here()?;
    ask(Request::Achieve { id, percent }).await
}
pub(crate) async fn show(board: Option<Id>) -> Result<(), ScoresError> {
    let id = board.map(|board| board.here()).transpose()?;
    ask(Request::Show { id }).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_of_the_system_are_read() {
        let line = r#"{"ok":[{"rank":1,"name":"Ada","score":90,"text":"90","me":true}]}"#;
        let found: Vec<Entry> = read(line).unwrap();
        assert!(found[0].me && found[0].rank == 1 && found[0].score == 90);
        assert_eq!(read::<()>(r#"{"ok":null}"#), Ok(()));
        assert_eq!(
            read::<()>(r#"{"error":"signed_out"}"#),
            Err(ScoresError::SignedOut)
        );
        assert_eq!(
            read::<()>(r#"{"error":{"failed":"why"}}"#),
            Err(ScoresError::Failed("why".into()))
        );
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn a_request_gets_an_answer() {
        let (reply, mut answer) = oneshot::channel();
        waiting()
            .answers
            .get_or_insert_default()
            .insert(u64::MAX, reply);
        received(u64::MAX, "here".into());
        assert_eq!(answer.try_recv().unwrap(), "here");
        received(u64::MAX, "nobody waits".into());
    }
}
