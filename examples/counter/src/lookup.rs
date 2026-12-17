//! A local catalog with deliberately out-of-order response times.
use rust_native::prelude::*;
use std::time::Duration;

async fn find_book(key: String) -> Result<&'static str, &'static str> {
    let delay = if key == "여름" { 420 } else { 45 };
    sleep(Duration::from_millis(delay)).await;
    match key.as_str() {
        "봄" => Ok("봄을 기다리며"),
        "여름" => Ok("여름 편지"),
        "가을" => Ok("가을의 문장"),
        "겨울" => Ok("겨울 산책"),
        _ => Err("다른 계절을 입력해 보세요"),
    }
}

#[screen]
pub fn lookup() -> impl View {
    let query = state(|| "봄".to_owned());
    let book = resource(move || query.with(|s| s.trim().to_owned()), find_book);
    let count = state(|| 0_u32);
    let save = async_action(move |title: &'static str| async move {
        sleep(Duration::from_millis(80)).await;
        count.inc();
        Ok::<_, &'static str>(title)
    });
    let title = derived(move || match book.get() {
        AsyncState::Ready(name) => Some(name),
        _ => None,
    });
    col! {
        text("계절 책장").heading(1).bold().font_size(21),
        text_field().value(query).width(228)
            .accessibility_label("계절 검색").test_id("lookup-query"),
        row!{
            button("봄").on_press(move||query.set("봄".into())),
            button("여름").on_press(move||query.set("여름".into())),
            button("가을").on_press(move||query.set("가을".into())),
        }.gap(10),
        text(move||book.with(|state| match state{
            AsyncState::Ready(name)=>*name,
            AsyncState::Failed(message)=>*message,
            AsyncState::Interrupted(_)=>"검색 실패",
            _=>"찾는 중",
        })).test_id("lookup-result"),
        button("목록에 담기")
            .enabled(move||title.get().is_some()&&!save.is_pending())
            .on_press(move||{if let Some(name)=title.get(){save.run(name);}})
            .min_height(42).min_width(126),
        text(move||save.with(|state|match state{
            AsyncState::Idle=>"저장한 책이 없어요".to_owned(),
            AsyncState::Pending=>"저장 중".to_owned(),
            AsyncState::Ready(name)=>format!("{name} · {}회",count.get()),
            _=>"다시 시도해 주세요".to_owned(),
        })).test_id("lookup-saved").font_size(14)
    }
    .padding(16)
    .gap(12)
}
