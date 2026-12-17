//! Reads the declarations out of Rust source that a generator wrote: which
//! types a module has, and which functions, constants and fields each of them
//! carries, with the features that every one of them needs.
use crate::rust::{Token, lex};
use std::collections::BTreeMap;

/// The declarations of one module file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Module {
    /// Structs, type aliases, traits and interfaces by name, each with the
    /// features its declaration needs. An empty text needs none.
    pub types: BTreeMap<String, String>,
    /// Public functions, constants and fields by the type that owns them.
    pub members: BTreeMap<String, BTreeMap<String, String>>,
    /// Interface selected by windows-bindgen for a method, or `self` on
    /// the default vtable. A derived class may expose an inherited name too.
    pub origins: BTreeMap<String, BTreeMap<String, String>>,
}

impl Module {
    pub fn read(source: &str) -> Self {
        let tokens = lex(source);
        let mut module = Self::default();
        Reader {
            tokens: &tokens,
            at: 0,
        }
        .items(&mut module);
        module
    }

    /// The names a type's own block gives to `base`: the name itself, then
    /// `base2`, `base3` and so on, which is how overloads are told apart.
    pub fn group<'a>(&'a self, owner: &str, base: &str) -> Vec<&'a str> {
        let Some(members) = self.members.get(owner) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        if let Some((name, _)) = members.get_key_value(base) {
            found.push(name.as_str());
        }
        for number in 2.. {
            match members.get_key_value(&format!("{base}{number}")) {
                Some((name, _)) => found.push(name.as_str()),
                None => break,
            }
        }
        found
    }
}

struct Reader<'a> {
    tokens: &'a [Token],
    at: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.at)
    }

    fn is_punct(&self, offset: usize, punct: char) -> bool {
        self.tokens.get(self.at + offset) == Some(&Token::Punct(punct))
    }

    fn ident(&self, offset: usize) -> Option<&'a str> {
        match self.tokens.get(self.at + offset) {
            Some(Token::Ident(name)) => Some(name),
            _ => None,
        }
    }

    /// Steps over one group that opens here, such as `( ... )`, to the token
    /// after its closing mark.
    fn skip_group(&mut self) {
        let Some(Token::Punct(open)) = self.peek() else {
            return;
        };
        let open = *open;
        let close = match open {
            '(' => ')',
            '[' => ']',
            '{' => '}',
            _ => return,
        };
        let mut depth = 0usize;
        while let Some(token) = self.peek() {
            if *token == Token::Punct(open) {
                depth += 1;
            } else if *token == Token::Punct(close) {
                depth -= 1;
                if depth == 0 {
                    self.at += 1;
                    return;
                }
            }
            self.at += 1;
        }
    }

    /// Steps over `< ... >` that opens here. `->` inside does not close it.
    fn skip_angles(&mut self) {
        let mut depth = 0usize;
        while let Some(token) = self.peek() {
            match token {
                Token::Punct('<') => depth += 1,
                Token::Punct('>')
                    if self.at > 0 && self.tokens[self.at - 1] != Token::Punct('-') =>
                {
                    depth -= 1;
                    if depth == 0 {
                        self.at += 1;
                        return;
                    }
                }
                Token::Punct('(' | '[' | '{') => {
                    self.skip_group();
                    continue;
                }
                _ => {}
            }
            self.at += 1;
        }
    }

    /// Reads the attributes that start here. Returns the features of the
    /// `cfg` ones, joined as one condition.
    fn attributes(&mut self) -> String {
        let mut conditions = Vec::new();
        while self.is_punct(0, '#')
            && (self.is_punct(1, '[') || (self.is_punct(1, '!') && self.is_punct(2, '[')))
        {
            self.at += if self.is_punct(1, '!') { 2 } else { 1 };
            let start = self.at + 1;
            self.skip_group();
            let inside = &self.tokens[start..self.at - 1];
            if inside.first() == Some(&Token::Ident("cfg".into())) {
                let mut at = 2;
                conditions.push(condition(inside, &mut at, false));
            }
        }
        conditions.retain(|condition| !condition.is_empty());
        conditions.join("+")
    }

    /// Steps over the rest of an item: to the token after its `;` or after
    /// its body.
    fn skip_item(&mut self) {
        while let Some(token) = self.peek() {
            match token {
                Token::Punct(';') => {
                    self.at += 1;
                    return;
                }
                Token::Punct('{') => {
                    self.skip_group();
                    return;
                }
                Token::Punct('(' | '[') => self.skip_group(),
                _ => self.at += 1,
            }
        }
    }

    fn items(&mut self, module: &mut Module) {
        while self.peek().is_some() {
            let features = self.attributes();
            let public = self.ident(0) == Some("pub");
            if public {
                self.at += 1;
                if self.is_punct(0, '(') {
                    self.skip_group();
                }
            }
            if self.ident(0) == Some("unsafe") {
                self.at += 1;
            }
            match self.ident(0) {
                Some("struct") if public => {
                    let name = self.ident(1).unwrap_or_default().to_owned();
                    self.at += 2;
                    module.types.insert(name.clone(), features);
                    self.fields(module, &name);
                }
                Some("type" | "trait" | "const" | "static" | "fn" | "union" | "enum") if public => {
                    let name = self.ident(1).unwrap_or_default().to_owned();
                    module.types.insert(name, features);
                    self.skip_item();
                }
                Some("impl") => self.implementation(module, &features),
                Some(_) => {
                    // A macro call declares an interface: `define_interface!(Name, ...)`.
                    let start = self.at;
                    while self.ident(0).is_some() || self.is_punct(0, ':') {
                        self.at += 1;
                    }
                    let declares = self.at > start
                        && self.is_punct(0, '!')
                        && matches!(&self.tokens[self.at - 1], Token::Ident(name) if name.starts_with("define_"));
                    if declares
                        && self.is_punct(1, '(')
                        && let Some(name) = self.ident(2)
                    {
                        module.types.insert(name.to_owned(), features);
                    }
                    self.skip_item();
                }
                None => self.skip_item(),
            }
        }
    }

    /// The fields of the struct whose name was just read.
    fn fields(&mut self, module: &mut Module, owner: &str) {
        loop {
            match self.peek() {
                Some(Token::Punct('<')) => self.skip_angles(),
                Some(Token::Punct('(')) => self.skip_group(),
                Some(Token::Punct(';')) | None => {
                    self.at += 1;
                    return;
                }
                Some(Token::Punct('{')) => break,
                Some(_) => self.at += 1,
            }
        }
        self.at += 1;
        let members = module.members.entry(owner.to_owned()).or_default();
        while self.peek().is_some() && !self.is_punct(0, '}') {
            let features = self.attributes();
            if self.ident(0) == Some("pub")
                && self.is_punct(2, ':')
                && let Some(name) = self.ident(1)
            {
                members.insert(name.to_owned(), features);
            }
            // To the token after the comma that ends this field.
            while let Some(token) = self.peek() {
                match token {
                    Token::Punct(',') => {
                        self.at += 1;
                        break;
                    }
                    Token::Punct('}') => break,
                    Token::Punct('<') => self.skip_angles(),
                    Token::Punct('(' | '[' | '{') => self.skip_group(),
                    _ => self.at += 1,
                }
            }
        }
        self.at += 1;
    }

    /// An `impl` block. Only a block for the type itself, without a trait,
    /// adds members.
    fn implementation(&mut self, module: &mut Module, outer: &str) {
        self.at += 1;
        if self.is_punct(0, '<') {
            self.skip_angles();
        }
        let owner = self.ident(0).map(str::to_owned);
        // A path such as `windows_core::RuntimeName` is a trait.
        let mut for_trait = self.is_punct(1, ':');
        let mut bounds = false;
        while let Some(token) = self.peek() {
            match token {
                Token::Punct('{') => break,
                Token::Ident(word) if word == "where" => bounds = true,
                Token::Ident(word) if word == "for" && !bounds => for_trait = true,
                Token::Punct('<') => {
                    self.skip_angles();
                    continue;
                }
                Token::Punct('(' | '[') => {
                    self.skip_group();
                    continue;
                }
                _ => {}
            }
            self.at += 1;
        }
        let Some(owner) = owner.filter(|_| !for_trait) else {
            self.skip_group();
            return;
        };
        self.at += 1;
        let origins = module.origins.entry(owner.clone()).or_default();
        let members = module.members.entry(owner).or_default();
        while self.peek().is_some() && !self.is_punct(0, '}') {
            let own = self.attributes();
            let public = self.ident(0) == Some("pub") && !self.is_punct(1, '(');
            if self.ident(0) == Some("pub") {
                self.at += 1;
                if self.is_punct(0, '(') {
                    self.skip_group();
                }
            }
            let mut constant = false;
            while let Some(word @ ("const" | "unsafe" | "extern" | "async")) = self.ident(0) {
                constant = word == "const";
                self.at += 1;
                if matches!(self.peek(), Some(Token::Text(_))) {
                    self.at += 1;
                }
            }
            let name = match self.ident(0) {
                Some("fn") => self.ident(1),
                Some(name) if constant && self.is_punct(1, ':') => Some(name),
                _ => None,
            };
            if public && let Some(name) = name {
                let features = [outer, own.as_str()]
                    .into_iter()
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join("+");
                members.insert(name.to_owned(), features);
                let start = self.at;
                self.skip_item();
                if let Some(origin) = method_origin(&self.tokens[start..self.at]) {
                    origins.insert(name.to_owned(), origin.to_owned());
                }
                continue;
            }
            self.skip_item();
        }
        self.at += 1;
    }
}

fn method_origin(tokens: &[Token]) -> Option<&str> {
    use Token::{Ident, Punct};
    for (i, t) in tokens.iter().enumerate() {
        let Ident(word) = t else { continue };
        let rest = &tokens[i + 1..];
        match (word.as_str(), rest) {
            ("cast", [Punct(':'), Punct(':'), Punct('<'), tail @ ..]) => {
                let end = tail.iter().position(|t| *t == Punct('>'))?;
                if let Some(Ident(interface)) = tail[..end].last() {
                    return Some(interface);
                }
            }
            (
                "Self",
                [
                    Punct(':'),
                    Punct(':'),
                    Ident(factory),
                    Punct('('),
                    Punct('|'),
                    ..,
                ],
            ) => return Some(factory),
            ("vtable", [Punct('('), Ident(this), Punct(')'), ..]) if this == "self" => {
                return Some("self");
            }
            _ => {}
        }
    }
    None
}

/// One condition of a `cfg` as text: `A` for a feature, `A+B` when all are
/// needed, `A|B` when any is enough and `!A` when it must be off.
fn condition(tokens: &[Token], at: &mut usize, nested: bool) -> String {
    let word = match tokens.get(*at) {
        Some(Token::Ident(word)) => word.as_str(),
        _ => return String::new(),
    };
    *at += 1;
    match word {
        "feature" => {
            *at += 1;
            let name = match tokens.get(*at) {
                Some(Token::Text(name)) => name.clone(),
                _ => String::new(),
            };
            *at += 1;
            name
        }
        "all" | "any" | "not" => {
            *at += 1;
            let mut parts = Vec::new();
            while *at < tokens.len() && tokens[*at] != Token::Punct(')') {
                if tokens[*at] == Token::Punct(',') {
                    *at += 1;
                    continue;
                }
                parts.push(condition(tokens, at, word != "all" || nested));
            }
            *at += 1;
            parts.retain(|part| !part.is_empty());
            match word {
                "not" => format!("!{}", parts.join("+")),
                "any" if parts.len() > 1 => format!("({})", parts.join("|")),
                "all" if nested && parts.len() > 1 => format!("({})", parts.join("+")),
                _ => parts.join("+"),
            }
        }
        // A condition that is not about features, such as `windows`.
        other => {
            if tokens.get(*at) == Some(&Token::Punct('(')) {
                let mut depth = 0usize;
                while *at < tokens.len() {
                    match tokens[*at] {
                        Token::Punct('(') => depth += 1,
                        Token::Punct(')') => {
                            depth -= 1;
                            if depth == 0 {
                                *at += 1;
                                break;
                            }
                        }
                        _ => {}
                    }
                    *at += 1;
                }
            } else if tokens.get(*at) == Some(&Token::Punct('=')) {
                *at += 2;
            }
            format!("cfg:{other}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r##"
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Button(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(Button, windows_core::IUnknown, windows_core::IInspectable);
impl Button {
    pub fn Flyout(&self) -> windows_core::Result<Primitives::FlyoutBase> {
        unsafe { let text = b"struct({a;b})"; todo!() }
    }
    #[cfg(feature = "UI_Xaml_Media")]
    pub fn SetBackground<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::Media::Brush>,
    {
        todo!()
    }
    pub fn new() -> windows_core::Result<Self> { todo!() }
    pub fn compose<T>(compose: T) -> windows_core::Result<Self> where T: windows_core::Compose { todo!() }
    fn IButtonFactory<R, F: FnOnce(&IButtonFactory) -> windows_core::Result<R>>(callback: F) -> windows_core::Result<R> { todo!() }
    pub const fn fixed() -> u8 { b'}' }
}
impl windows_core::RuntimeName for Button {
    const NAME: &'static str = "Microsoft.UI.Xaml.Controls.Button";
}
unsafe impl Send for Button {}
windows_core::imp::define_winrt_interface!(
    IButton,
    IButton_Vtbl,
    0x216c183d_d07a_5aa5_b8a4_0300a2683e87,
    b"Microsoft.UI.Xaml.Controls.IButton"
);
#[repr(C)]
#[doc(hidden)]
pub struct IButton_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Flyout: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> windows_core::HRESULT,
}
#[cfg(feature = "Storage_Search")]
#[repr(transparent)]
pub struct StorageFolder(windows_core::IUnknown);
#[cfg(all(feature = "UI", feature = "Storage_Streams"))]
impl StorageFolder {
    #[cfg(any(feature = "Graphics", all(feature = "Media", feature = "Web")))]
    pub fn Open(&self) {}
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Orientation(pub i32);
impl Orientation {
    pub const Vertical: Self = Self(0);
    pub const Horizontal: Self = Self(1);
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Thickness {
    pub Left: f64,
    pub Top: f64,
}
pub struct EventHandler<T>(windows_core::IUnknown, core::marker::PhantomData<T>)
where
    T: windows_core::RuntimeType + 'static;
impl<T: windows_core::RuntimeType + 'static> EventHandler<T> {
    pub fn new<F: Fn(windows_core::Ref<T>) -> windows_core::Result<()> + Send + 'static>(invoke: F) -> Self { todo!() }
    pub fn Invoke(&self) {}
}
pub trait IButtonOverrides_Impl: windows_core::IUnknownImpl {
    fn OnPress(&self) -> windows_core::Result<()>;
}
pub type Operation = windows_future::IAsyncOperation<Button>;
#[cfg(feature = "UI_Xaml_Interop")]
pub mod Interop;
"##;

    #[test]
    fn types_members_and_their_features_are_read() {
        let module = Module::read(SOURCE);
        let types: Vec<(&str, &str)> = module
            .types
            .iter()
            .map(|(name, features)| (name.as_str(), features.as_str()))
            .collect();
        assert_eq!(
            types,
            [
                ("Button", ""),
                ("EventHandler", ""),
                ("IButton", ""),
                ("IButtonOverrides_Impl", ""),
                ("IButton_Vtbl", ""),
                ("Operation", ""),
                ("Orientation", ""),
                ("StorageFolder", "Storage_Search"),
                ("Thickness", ""),
            ]
        );
        let members = |owner: &str| -> Vec<(&str, &str)> {
            module.members[owner]
                .iter()
                .map(|(name, features)| (name.as_str(), features.as_str()))
                .collect()
        };
        // A private function and a trait's block add nothing.
        assert_eq!(
            members("Button"),
            [
                ("Flyout", ""),
                ("SetBackground", "UI_Xaml_Media"),
                ("compose", ""),
                ("fixed", ""),
                ("new", "")
            ]
        );
        assert_eq!(
            members("StorageFolder"),
            [("Open", "UI+Storage_Streams+(Graphics|(Media+Web))")]
        );
        assert_eq!(
            members("Orientation"),
            [("Horizontal", ""), ("Vertical", "")]
        );
        assert_eq!(members("Thickness"), [("Left", ""), ("Top", "")]);
        assert_eq!(members("EventHandler"), [("Invoke", ""), ("new", "")]);
        assert_eq!(members("IButton_Vtbl"), [("Flyout", ""), ("base__", "")]);
    }

    #[test]
    fn overloads_are_one_group() {
        let module = Module::read(
            "pub struct A(u8); impl A { pub fn Load(&self) {} pub fn Load2(&self) {} pub fn Load3(&self) {} pub fn Loaded(&self) {} }",
        );
        assert_eq!(module.group("A", "Load"), ["Load", "Load2", "Load3"]);
        assert_eq!(module.group("A", "Loaded"), ["Loaded"]);
        assert!(module.group("A", "Save").is_empty());
        assert!(module.group("B", "Load").is_empty());
    }
}
