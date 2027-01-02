use crate::{Achievement, Compare, Item, Offer, Product, Quest, Step, Story, StoryError, Test};
use std::collections::BTreeMap;

struct Line<'a> {
    number: usize,
    depth: usize,
    text: &'a str,
}
type Result<T, E = StoryError> = std::result::Result<T, E>;

fn fail<T>(line: usize, message: impl Into<String>) -> Result<T> {
    Err(StoryError {
        file: String::new(),
        line,
        message: message.into(),
    })
}
fn is_name(word: &str) -> bool {
    (1..=64).contains(&word.len()) && word.chars().all(|c| c.is_alphanumeric() || c == '_')
}
impl Line<'_> {
    fn name(&self, word: &str) -> Result<String> {
        if is_name(word) {
            return Ok(word.into());
        }
        fail(
            self.number,
            format!("{word:?} is not a name. Use letters, digits and _"),
        )
    }
    fn number(&self, word: &str) -> Result<i64> {
        word.parse()
            .or_else(|_| fail(self.number, format!("write a whole number, not {word:?}")))
    }
    /// `name` or `name number`.
    fn amount(&self, rest: &str) -> Result<(String, i64)> {
        let (name, amount) = rest.split_once(char::is_whitespace).unwrap_or((rest, "1"));
        let amount = self.number(amount.trim())?;
        if amount < 1 {
            return fail(self.number, "use 1 or more");
        }
        Ok((self.name(name)?, amount))
    }
    /// `name "Title"`.
    fn heading(&self, rest: &str) -> Result<(String, String)> {
        let (name, title) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        let name = self.name(name)?;
        let title = match title.trim() {
            "" => name.clone(),
            text => self.quoted(text)?,
        };
        Ok((name, title))
    }
    fn quoted(&self, text: &str) -> Result<String> {
        match text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
            Some(text) => Ok(text.into()),
            None => fail(self.number, "put the text in \"quotes\""),
        }
    }
    fn test(&self, text: &str) -> Result<Test> {
        // Longer signs first.
        for (sign, compare) in [
            ("<=", Compare::AtMost),
            (">=", Compare::AtLeast),
            ("!=", Compare::Not),
            ("<", Compare::Less),
            (">", Compare::More),
            ("=", Compare::Equal),
        ] {
            if let Some((name, than)) = text.split_once(sign) {
                return Ok(Test {
                    name: self.value(name.trim())?,
                    compare,
                    than: self.number(than.trim())?,
                });
            }
        }
        let (name, compare) = match text.trim().strip_prefix("not ") {
            Some(name) => (name.trim(), Compare::Less),
            None => (text.trim(), Compare::AtLeast),
        };
        Ok(Test {
            name: self.value(name)?,
            compare,
            than: 1,
        })
    }
    /// A number of the game or the state of a quest, such as `herbs.ready`.
    fn value(&self, word: &str) -> Result<String> {
        if let Some((quest, state)) = word.split_once('.') {
            if !matches!(state, "active" | "ready" | "done") {
                return fail(self.number, "a quest is .active, .ready or .done");
            }
            self.name(quest)?;
            return Ok(word.into());
        }
        self.name(word)
    }
    fn tests(&self, text: &str) -> Result<Vec<Test>> {
        text.split(',').map(|part| self.test(part)).collect()
    }
}

fn lines(text: &str) -> Result<Vec<Line<'_>>> {
    let mut all = Vec::<Line>::new();
    for (i, raw) in text.lines().enumerate() {
        let number = i + 1;
        let text = raw.trim();
        // A color such as [#ff0000] inside of a sentence is not a comment.
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let space = &raw[..raw.len() - raw.trim_start().len()];
        let spaces: usize = space.chars().map(|c| if c == '\t' { 2 } else { 1 }).sum();
        if !spaces.is_multiple_of(2) {
            return fail(number, "indent with two spaces per level");
        }
        let depth = spaces / 2;
        if depth > all.last().map_or(0, |line| line.depth + 1) {
            return fail(number, "this line is indented too far");
        }
        if depth > 32 {
            return fail(number, "use at most 32 levels");
        }
        all.push(Line {
            number,
            depth,
            text,
        });
    }
    Ok(all)
}
/// The lines below the first one.
fn below<'a, 'b>(lines: &'b [Line<'a>]) -> &'b [Line<'a>] {
    let depth = lines[0].depth;
    let rest = &lines[1..];
    let end = rest.iter().position(|line| line.depth <= depth);
    &rest[..end.unwrap_or(rest.len())]
}

/// Names that were used, to look for after everything is known.
#[derive(Default)]
struct Used {
    file: String,
    quests: Vec<(String, usize, String)>,
    talks: Vec<(String, usize, String)>,
}
impl Used {
    fn tests(&mut self, line: usize, tests: &[Test]) {
        for test in tests {
            if let Some((quest, _)) = test.name.split_once('.') {
                self.quests.push((self.file.clone(), line, quest.into()));
            }
        }
    }
}

impl Story {
    pub fn parse(text: &str) -> Result<Self> {
        Self::parse_files([("", text)])
    }
    /// Several files as one story, each with its name. One file can use the
    /// quests, items and talks of another.
    pub fn parse_files<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<Self> {
        let mut story = Self::default();
        let mut used = Used::default();
        for (file, text) in files {
            used.file = file.into();
            story.file(text, &mut used).map_err(|error| StoryError {
                file: file.into(),
                ..error
            })?;
        }
        let missing = |file, line, message| StoryError {
            file,
            line,
            message,
        };
        for (file, line, quest) in used.quests {
            if !story.quests.contains_key(&quest) {
                return Err(missing(file, line, format!("there is no quest {quest}")));
            }
        }
        for (file, line, talk) in used.talks {
            if !story.talks.contains_key(&talk) {
                return Err(missing(file, line, format!("there is no talk {talk}")));
            }
        }
        for name in story.items.keys() {
            if story.quests.contains_key(name) {
                return fail(1, format!("{name} is both an item and a quest"));
            }
        }
        Ok(story)
    }
    fn file(&mut self, text: &str, used: &mut Used) -> Result<()> {
        if text.len() > Self::BYTES {
            return fail(1, "the file is larger than 4 MB");
        }
        let lines = lines(text)?;
        let mut rest = &lines[..];
        while let Some(line) = rest.first() {
            let inner = below(rest);
            self.part(line, inner, used)?;
            rest = &rest[1 + inner.len()..];
        }
        Ok(())
    }
    fn part(&mut self, line: &Line, inner: &[Line], used: &mut Used) -> Result<()> {
        let (word, rest) = split(line.text);
        let (name, title) = match word {
            "item" | "quest" | "talk" | "achievement" => line.heading(rest)?,
            // Stores use IDs such as com.example.game.gems_100.
            "product" => {
                let (id, title) = split(rest);
                let fine = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
                if id.is_empty() || id.len() > 148 || !id.chars().all(fine) {
                    return fail(line.number, format!("{id:?} is not the ID of a product"));
                }
                let title = if title.is_empty() {
                    id.into()
                } else {
                    line.quoted(title)?
                };
                (id.to_owned(), title)
            }
            _ => {
                return fail(
                    line.number,
                    "start with item, quest, talk, achievement or product",
                );
            }
        };
        let twice = match word {
            "item" => self
                .items
                .insert(name.clone(), item(title, inner)?)
                .is_some(),
            "product" => {
                let found = product(title, inner)?;
                self.products.insert(name.clone(), found).is_some()
            }
            "achievement" => {
                let found = achievement(title, inner)?;
                used.tests(line.number, &found.needs);
                self.achievements.insert(name.clone(), found).is_some()
            }
            "quest" => {
                let quest = quest(title, inner)?;
                used.tests(line.number, &quest.needs);
                self.quests.insert(name.clone(), quest).is_some()
            }
            _ => {
                let mut steps = Vec::new();
                block(inner, &mut steps, used)?;
                steps.push(Step::End);
                self.talks.insert(name.clone(), steps).is_some()
            }
        };
        if twice {
            return fail(line.number, format!("{word} {name} is there twice"));
        }
        Ok(())
    }
}
fn split(text: &str) -> (&str, &str) {
    let (word, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    (word, rest.trim())
}
fn item(title: String, lines: &[Line]) -> Result<Item> {
    let mut item = Item {
        title,
        about: String::new(),
        icon: String::new(),
        stack: 99,
        values: BTreeMap::new(),
    };
    for line in lines {
        let (word, rest) = split(line.text);
        match word {
            "about" => item.about = line.quoted(rest)?,
            "icon" => item.icon = rest.into(),
            "stack" => match u32::try_from(line.number(rest)?) {
                Ok(n @ 1..=1_000_000) => item.stack = n,
                _ => return fail(line.number, "use a stack of 1 to 1000000"),
            },
            "value" => {
                let (name, number) = split(rest);
                item.values.insert(line.name(name)?, line.number(number)?);
            }
            _ => return fail(line.number, "an item has about, icon, stack and value"),
        }
    }
    Ok(item)
}
fn need(line: &Line, rest: &str) -> Result<Test> {
    match line.amount(rest) {
        Ok((name, than)) => Ok(Test {
            name,
            compare: Compare::AtLeast,
            than,
        }),
        Err(_) => line.test(rest),
    }
}
fn product(title: String, lines: &[Line]) -> Result<Product> {
    let mut found = Product {
        title,
        gives: Vec::new(),
        keep: false,
    };
    for line in lines {
        let (word, rest) = split(line.text);
        match word {
            "give" => found.gives.push(line.amount(rest)?),
            "keep" if rest.is_empty() => found.keep = true,
            _ => return fail(line.number, "a product has give and keep"),
        }
    }
    Ok(found)
}
fn achievement(title: String, lines: &[Line]) -> Result<Achievement> {
    let mut found = Achievement {
        title,
        about: String::new(),
        icon: String::new(),
        needs: Vec::new(),
        secret: false,
    };
    for line in lines {
        let (word, rest) = split(line.text);
        match word {
            "about" => found.about = line.quoted(rest)?,
            "icon" => found.icon = rest.into(),
            "need" => found.needs.push(need(line, rest)?),
            "secret" if rest.is_empty() => found.secret = true,
            _ => {
                return fail(
                    line.number,
                    "an achievement has about, icon, need and secret",
                );
            }
        }
    }
    Ok(found)
}
fn quest(title: String, lines: &[Line]) -> Result<Quest> {
    let mut quest = Quest {
        title,
        about: String::new(),
        needs: Vec::new(),
        gives: Vec::new(),
        takes: true,
    };
    for line in lines {
        let (word, rest) = split(line.text);
        match word {
            "about" => quest.about = line.quoted(rest)?,
            "need" => quest.needs.push(need(line, rest)?),
            "give" => quest.gives.push(line.amount(rest)?),
            "keep" if rest.is_empty() => quest.takes = false,
            _ => return fail(line.number, "a quest has about, need, give and keep"),
        }
    }
    Ok(quest)
}
/// Steps of one level. Everything ends up in one list with jumps, so that the
/// place in a conversation is a single number.
fn block(mut lines: &[Line], steps: &mut Vec<Step>, used: &mut Used) -> Result<()> {
    while let Some(line) = lines.first() {
        let inner = below(lines);
        if line.text.starts_with('>') {
            lines = choices(lines, steps, used)?;
            continue;
        }
        let (word, rest) = split(line.text);
        lines = &lines[1 + inner.len()..];
        if word == "if" {
            let tests = line.tests(rest)?;
            used.tests(line.number, &tests);
            let at = steps.len();
            steps.push(Step::Unless(tests, 0));
            block(inner, steps, used)?;
            let other = lines.first().filter(|line| line.text == "else");
            if other.is_some() {
                let inner = below(lines);
                lines = &lines[1 + inner.len()..];
                let skip = steps.len();
                steps.push(Step::Jump(0));
                land(steps, at);
                block(inner, steps, used)?;
                land(steps, skip);
            } else {
                land(steps, at);
            }
            continue;
        }
        if line.text == "else" {
            return fail(line.number, "there is no if before this else");
        }
        if let Some(inner) = inner.first() {
            return fail(inner.number, "only if, else and > have lines below them");
        }
        let amount = || line.amount(rest);
        steps.push(match word {
            "set" => {
                let (name, number) = split(rest);
                Step::Set(line.name(name)?, line.number(number)?)
            }
            "give" => amount().map(|(name, n)| Step::Add(name, n))?,
            "take" => amount().map(|(name, n)| Step::Add(name, -n))?,
            "start" | "finish" => {
                let quest = line.name(rest)?;
                used.quests
                    .push((used.file.clone(), line.number, quest.clone()));
                if word == "start" {
                    Step::Start(quest)
                } else {
                    Step::Finish(quest)
                }
            }
            "tell" if !rest.is_empty() => Step::Tell(rest.into()),
            "talk" => {
                let talk = line.name(rest)?;
                used.talks
                    .push((used.file.clone(), line.number, talk.clone()));
                Step::Talk(talk)
            }
            "end" if rest.is_empty() => Step::End,
            _ => match line.text.split_once(':') {
                // `: text` is told by nobody.
                Some((speaker, text)) if !text.trim().is_empty() => Step::Say {
                    speaker: speaker.trim().into(),
                    text: text.trim().into(),
                },
                _ => {
                    return fail(
                        line.number,
                        "write Name: text, > choice, if, else, set, give, take, start, finish, tell, talk or end",
                    );
                }
            },
        });
    }
    Ok(())
}
fn land(steps: &mut [Step], from: usize) {
    let here = steps.len();
    if let Step::Unless(_, to) | Step::Jump(to) = &mut steps[from] {
        *to = here;
    }
}
fn choices<'a, 'b>(
    mut lines: &'b [Line<'a>],
    steps: &mut Vec<Step>,
    used: &mut Used,
) -> Result<&'b [Line<'a>]> {
    let at = steps.len();
    steps.push(Step::End);
    let (mut offers, mut ends) = (Vec::new(), Vec::new());
    while let Some(line) = lines.first().filter(|line| line.text.starts_with('>')) {
        let mut text = line.text[1..].trim();
        let mut tests = Vec::new();
        // A color begins with [# and belongs to the text.
        if let Some(rest) = text.strip_prefix('[').filter(|rest| !rest.starts_with('#')) {
            let Some((inside, after)) = rest.split_once(']') else {
                return fail(line.number, "close the ] of the condition");
            };
            tests = line.tests(inside)?;
            used.tests(line.number, &tests);
            text = after.trim();
        }
        if text.is_empty() {
            return fail(line.number, "write what the player can choose after >");
        }
        offers.push(Offer {
            text: text.into(),
            tests,
            to: steps.len(),
        });
        let inner = below(lines);
        block(inner, steps, used)?;
        ends.push(steps.len());
        steps.push(Step::Jump(0));
        lines = &lines[1 + inner.len()..];
    }
    for end in ends {
        land(steps, end);
    }
    steps[at] = Step::Choose(offers);
    Ok(lines)
}
