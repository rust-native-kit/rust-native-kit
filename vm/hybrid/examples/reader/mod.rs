//! Run the same UI changes in diagnostic builds and in uninstrumented timings.
use rnkit_platform::Edit;
use rnkit_renderer::{Kind, commands::Command};
use rnkit_vm_bridge::{Input, Op, decode};
use rnkit_vm_engine::{Limits, Module, screen::Screen};

#[path = "../../../embedded/src/clock.rs"]
mod clock;

pub fn start(module: &Module) -> Screen<'_> {
    let hosts = module
        .imports()
        .filter_map(|(from, name)| clock::resolve(from, name))
        .collect();
    Screen::resume_linked(module, Limits::default(), &[], |_| true, |_| {}, hosts).unwrap()
}

pub struct Event {
    pub bytes: Vec<u8>,
    expected: &'static str,
}

impl Event {
    fn new(input: Input, expected: &'static str) -> Self {
        Self {
            bytes: input.bytes(),
            expected,
        }
    }
    pub fn check(&self, commands: &[u8]) {
        assert!(
            decode(commands).unwrap().iter().any(|op| {
                matches!(op, Op::Standard(Command::Text(_, value)) if &**value == self.expected)
            }),
            "missing update for {:?}",
            self.expected
        );
    }
}

pub fn events(screen: &Screen<'_>, name: &str) -> Vec<Event> {
    let commands = decode(screen.commands().unwrap()).unwrap();
    let find = |test: &dyn Fn(&Command) -> bool| {
        commands
            .iter()
            .find_map(|op| match op {
                Op::Standard(c) if test(c) => Some(c.id()),
                _ => None,
            })
            .unwrap()
    };
    match name {
        "rich" => {
            let field = find(&|c| matches!(c, Command::Create(_, _, Kind::TextField(_), _)));
            let edit = |s: &str| Input::Edit(field, Edit::Commit(s.into()));
            vec![
                Event::new(edit("안녕하세요"), "안녕하세요 false 5 false"),
                Event::new(edit("한글과 English 📚"), "한글과 English 📚 false 5 false"),
            ]
        }
        "collection" => {
            let list = find(&|c| matches!(c, Command::Create(_, _, Kind::Scroll(_), _)));
            // 80 rows of 40, in a viewport of 160.
            vec![
                Event::new(Input::Scroll(list, 3040, 3040), "Row 79"),
                Event::new(Input::Scroll(list, 0, 3040), "Row 0"),
            ]
        }
        _ => {
            let press =
                |label| Input::Press(find(&|c| matches!(c, Command::Text(_, s) if &**s == label)));
            let next = press("Next page");
            let prev = || press("Previous page");
            if name == "added" {
                vec![
                    Event::new(next, "3 / 12"),
                    Event::new(prev(), "2 / 12"),
                    Event::new(prev(), "1 / 12"),
                ]
            } else {
                vec![Event::new(next, "2 / 12"), Event::new(prev(), "1 / 12")]
            }
        }
    }
}
