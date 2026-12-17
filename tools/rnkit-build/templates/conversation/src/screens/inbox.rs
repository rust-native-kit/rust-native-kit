//! A single mounted conversation exercises paging, image reuse, IME,
//! typed navigation and tab retention. The host selects the photo source.
use rust_native::prelude::*;
use std::{rc::Rc, time::Duration};

const FIRST: u64 = 1_000_000;
const LAST: u64 = FIRST + 100_000;
const PAGE: u64 = 100;
const ACCENT: ColorToken = Token::new(Color::rgb(38, 72, 176), Color::rgb(172, 197, 255));
const MUTED: ColorToken = Token::new(Color::rgb(83, 94, 117), Color::rgb(176, 185, 204));
const PAPER: ColorToken = Token::new(Color::rgb(240, 244, 252), Color::rgb(38, 44, 58));
const INK: ColorToken = Token::new(Color::rgb(25, 35, 58), Color::rgb(236, 241, 252));

const OVER: ColorToken = Token::new(Color::rgb(223, 231, 252), Color::rgb(47, 60, 84));
const DOWN: ColorToken = Token::new(Color::rgb(204, 217, 249), Color::rgb(59, 75, 108));

fn toolbar(title: &'static str, width: u16, theme: Theme) -> Button {
    button(title).style(|s| {
        s.width(width)
            .height(44)
            .radius(14)
            .background(theme.bind(PAPER))
            .foreground(theme.bind(ACCENT))
            .hovered(|s| s.background(theme.bind(OVER)))
            .pressed(|s| s.background(theme.bind(DOWN)))
            .disabled(|s| s.foreground(theme.bind(MUTED)))
    })
}

fn count(n: u64) -> String {
    if n < 1000 {
        format!("{n} messages")
    } else if n < 1_000_000 {
        format!("{},{:03} messages", n / 1000, n % 1000)
    } else {
        format!("{},{:03},{:03} messages", n / 1_000_000, n / 1000 % 1000, n % 1000)
    }
}

#[derive(Clone)]
struct Message {
    id: u64,
    body: Option<Rc<str>>,
}
impl Message {
    fn old(id: u64) -> Self {
        Self { id, body: None }
    }
    fn line(&self) -> String {
        let lines = [
            "I took this by the river",
            "The evening clouds are lovely",
            "Walk with me next time",
            "I rested on a bench",
        ];
        self.body.as_ref().map_or_else(
            || lines[(self.id % 4) as usize].to_owned(),
            ToString::to_string,
        )
    }
}

#[screen(result = Message)]
fn detail(message: Message) -> impl View {
    let save = navigation();
    let cancel = save.clone();
    col! {
        text("Walk notes").heading(1).bold().font_size(19),
        text(message.line()).width(246).lines(4).ellipsis(),
        row!{
            button("Go back").min_height(44).on_press(move||cancel.back()),
            button("Save").min_height(44).on_press(move||save.finish(message.clone()))
        }.gap(16),
    }
    .gap(14)
    .padding(12)
}

#[screen]
fn archive(saved: State<Option<Message>>) -> impl View {
    col!{
        text("Last saved message").heading(1).bold(),
        text(move||saved.with(|v|v.as_ref().map_or_else(||"No saved message yet".into(),Message::line)))
            .width(268).lines(4).ellipsis().test_id("archive-line"),
    }.gap(14).dimensions(300,320)
}

#[screen]
fn thread(saved: State<Option<Message>>) -> impl View {
    let nav = navigation();
    let theme = Theme::system();
    let draft = state(String::new);
    let first = state(|| FIRST);
    let next = state(|| LAST);
    let photos: Rc<[String]> = crate::photo_urls().into();
    let messages=list((FIRST..LAST).map(Message::old))
        .key(|m|m.id)
        .row_height(72)
        .render(move |m|{
            let message=m.clone();
            let nav=nav.clone();
            let id=m.id;
            let mine=m.body.is_some();
            let author=if mine{"Me"}else{"Sky"};
            let minutes=(id + 24*60-(FIRST % (24*60)) + 17*60 + 20)%(24*60);
            let time=format!("{:02}:{:02}",minutes/60,minutes%60);
            let line=m.line();
            let label=format!("{author}, {time}, {line}");
            let photos=photos.clone();
            let thumb=image(move||{
                // The first photo is replaced as history arrives. Any
                // outstanding decode for the older asset must be ignored.
                let i=if id==FIRST && first.get()!=FIRST{3}else{(id%16) as usize};
                photos[i].clone()
            }).dimensions(54,48).alt("Photo from the walk");
            let card=row!{
                thumb,
                col!{
                    text(format!("{author}   {time}"))
                        .width(198).text_align(TextAlign::Start).font_size(12).foreground(theme.bind(MUTED)),
                    text(line).width(198).text_align(TextAlign::Start).font_size(15).lines(1)
                        .ellipsis().foreground(theme.bind(INK))
                }.gap(4)
            }.gap(12);
            button(card).label(label).test_id(format!("message-{id}"))
                .dimensions(288,64).radius(14).background(theme.bind(PAPER))
                .on_press(move||nav.push(detail(message.clone())).title("Message")
                    .on_result(move|result|{if let Some(line)=result{saved.set(Some(line))}}))
        })
        .min_height(216).preserve_scroll_position(true).follow_end(Follow::WhenAtEnd);
    let older = messages.handle();
    let append = messages.handle();
    let end = messages.handle();
    let load = async_action(move |cursor: u64| {
        let older = older.clone();
        async move {
            sleep(Duration::from_millis(360)).await;
            let start = cursor.saturating_sub(PAGE);
            older.prepend((start..cursor).map(Message::old))?;
            first.set(start);
            Ok::<_, ListError>(())
        }
    });
    let send = move || {
        let Some(line) =
            draft.with(|text| (!text.trim().is_empty()).then(|| Rc::<str>::from(text.as_str())))
        else {
            return;
        };
        let id = next.get();
        if append
            .append_with_follow(
                [Message {
                    id,
                    body: Some(line),
                }],
                Follow::Always,
            )
            .is_ok()
        {
            next.set(id + 1);
            draft.set(String::new());
        }
    };
    let submit = send.clone();
    col!{
        row!{
            toolbar("Earlier",98,theme)
                .enabled(move|| !load.is_pending() && first.get()!=0)
                .on_press(move||{load.run(first.get());}),
            text(move||load.with(|s|match s {
                AsyncState::Pending=>"Loading".to_owned(),
                AsyncState::Failed(_)|AsyncState::Interrupted(_)=>"Retry".to_owned(),
                _=>count(next.get()-first.get()),
            })).width(94).font_size(14).foreground(theme.bind(MUTED)).test_id("inbox-count"),
            toolbar("Latest",80,theme).on_press(move||end.scroll_to_end())
        }.gap(8),
        messages,
        row!{
            text_field().placeholder("Write a message").value(draft).width(206).min_height(44)
                .background(theme.bind(PAPER)).radius(14)
                .web(|w|w.css("padding-inline","14px").css("border","none").css("box-sizing","border-box"))
                .on_submit(move |_|submit())
                .test_id("inbox-draft"),
            button("Send").style(|s|s.width(72).height(44).radius(14)
                    .foreground(theme.bind(PAPER)).background(theme.bind(ACCENT))
                    .disabled(|s|s.foreground(theme.bind(MUTED)).background(theme.bind(PAPER))))
                .enabled(move||draft.with(|v|!v.trim().is_empty()))
                .on_press(send)
        }.gap(10)
    }.gap(8)
}

#[screen]
pub fn inbox() -> impl View {
    let saved = state(|| None);
    let theme = Theme::system();
    let sections = tabs().tab(0, thread(saved)).tab(1, archive(saved));
    let tabs = sections.handle();
    let tab = move |key, title: &'static str| {
        button(title)
            .style(|s| {
                s.height(44)
                    .width(76)
                    .radius(14)
                    .foreground(theme.bind(MUTED))
                    .background(theme.bind(PAPER))
                    .disabled(|s| {
                        s.background(theme.bind(ACCENT))
                            .foreground(theme.bind(PAPER))
                    })
            })
            .enabled(move || !tabs.is_selected(key))
            .on_press(move || tabs.select(key))
    };
    col!{
        row!{
            text("Sunday walk").heading(1).bold().font_size(19).width(120).text_align(TextAlign::Start)
                .foreground(theme.bind(INK)),
            tab(0,"Chat"),
            tab(1,"Saved")
        }.gap(8),
        sections
    }.gap(10)
}
