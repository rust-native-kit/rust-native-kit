use rnkit_reactive::{State, transient_state, untracked};
use rnkit_task::{AsyncAction, AsyncState, async_action};
use std::{future::Future, rc::Rc};

/// The cursor after this page. None ends pagination, even for a full page.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct QueryPage<T, C> {
    pub items: Vec<T>,
    pub next: Option<C>,
}

/// Cursor pagination. Requests are explicit so hidden lists do not start work.
/// Call `reset` when the account or filters change, then `load_more`.
pub struct Pager<T, C, E> {
    rows: State<Rc<Vec<T>>>,
    cursor: State<Option<C>>,
    finished: State<bool>,
    action: AsyncAction<Option<C>, (), E>,
    epoch: State<u64>,
}
impl<T, C, E> Copy for Pager<T, C, E> {}
impl<T, C, E> Clone for Pager<T, C, E> {
    fn clone(&self) -> Self {
        *self
    }
}

/// The first load receives None. A failed page keeps previous rows and cursor.
pub fn pager<T, C, E, F>(load: impl Fn(Option<C>) -> F + 'static) -> Pager<T, C, E>
where
    T: Clone + 'static,
    C: PartialEq + Clone + 'static,
    E: 'static,
    F: Future<Output = Result<QueryPage<T, C>, E>> + 'static,
{
    let rows = transient_state(|| Rc::new(Vec::new()));
    let cursor = transient_state(|| None);
    let finished = transient_state(|| false);
    let epoch = transient_state(|| 0);
    let action = async_action(move |after: Option<C>| {
        let generation = epoch.get();
        let page = load(after.clone());
        async move {
            let page = page.await?;
            if epoch.is_alive() && generation == epoch.get() {
                finished.set(page.next.is_none() || page.next == after);
                cursor.set(page.next);
                rows.update(move |items| Rc::make_mut(items).extend(page.items));
            }
            Ok(())
        }
    });
    Pager {
        rows,
        cursor,
        finished,
        action,
        epoch,
    }
}
impl<T: 'static, C: Clone + 'static, E: 'static> Pager<T, C, E> {
    pub fn rows(self) -> Rc<Vec<T>> {
        self.rows.get()
    }
    pub fn status(self) -> AsyncState<(), E>
    where
        E: Clone,
    {
        self.action.get()
    }
    pub fn has_more(self) -> bool {
        !self.finished.get()
    }
    pub fn is_pending(self) -> bool {
        self.action.is_pending()
    }
    pub fn load_more(self) -> bool {
        untracked(|| {
            self.action.is_alive() && self.has_more() && self.action.run(self.cursor.get())
        })
    }
    pub fn reset(self) {
        if !self.action.is_alive() {
            return;
        }
        self.epoch.update(|n| *n = n.wrapping_add(1));
        self.action.reset();
        self.rows.set(Rc::new(Vec::new()));
        self.cursor.set(None);
        self.finished.set(false);
    }
}
