//! Reads a type of C or Objective-C the way clang prints it, as in
//! `NSArray<NSString *> * _Nonnull` or `void (^ _Nullable)(BOOL)`. A printed
//! type has no names of parameters in it, so it is the abstract declarator of
//! the C grammar: the words of the type first, then what is made from it.

/// What a header says about null for a pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Null {
    Nonnull,
    Nullable,
    /// The header does not say.
    Unspecified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Struct,
    Union,
    Enum,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ty {
    pub kind: Kind,
    /// `const` at this level. For what a pointer leads to, the pointer may
    /// not write through.
    pub constant: bool,
    /// Only a pointer, or a name that stands for one, carries it.
    pub null: Null,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A type of the language, with its words in one order: `unsigned long`.
    Builtin(&'static str),
    /// The name of a typedef, of a class or of a type parameter, with what
    /// stands between `<` and `>` after it.
    Name {
        name: String,
        arguments: Vec<Ty>,
        /// The protocols of `id<A, B>` and `Class<A>`.
        protocols: Vec<String>,
        kindof: bool,
    },
    /// `struct X`. The name is empty when the header gave none.
    Tag {
        tag: Tag,
        name: String,
    },
    Pointer(Box<Ty>),
    /// A pointer to a block. What it leads to is a function.
    Block(Box<Ty>),
    Function {
        returns: Box<Ty>,
        parameters: Vec<Ty>,
        variadic: bool,
    },
    Array {
        of: Box<Ty>,
        len: Option<u64>,
    },
}

impl Ty {
    fn of(kind: Kind) -> Self {
        Self {
            kind,
            constant: false,
            null: Null::Unspecified,
        }
    }

    /// The name of a typedef, class or type parameter that the type is,
    /// when it is one.
    pub fn name(&self) -> Option<&str> {
        match &self.kind {
            Kind::Name { name, .. } => Some(name),
            _ => None,
        }
    }
}

/// Reads one printed type. The error says what was not understood.
pub fn read(text: &str) -> Result<Ty, String> {
    let mut reader = Reader {
        tokens: tokens(text)?,
        at: 0,
    };
    let ty = reader.ty()?;
    match reader.tokens.get(reader.at) {
        None => Ok(ty),
        Some(token) => Err(format!("`{text}`: `{token:?}` after the type")),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token<'a> {
    Word(&'a str),
    Number(u64),
    Punct(char),
    Ellipsis,
    /// `(unnamed struct at file.h:1:2)`, in place of the name of a tag.
    Unnamed,
}

fn tokens(text: &str) -> Result<Vec<Token<'_>>, String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        if byte.is_ascii_whitespace() {
            at += 1;
        } else if byte.is_ascii_alphabetic() || byte == b'_' || byte == b'$' {
            let start = at;
            while at < bytes.len()
                && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_' || bytes[at] == b'$')
            {
                at += 1;
            }
            // A struct without a name that is declared inside another one
            // is printed with the name of that one in front:
            // `struct Outer::(anonymous at file.h:1:2)`.
            let inside = &text[at..];
            if inside.starts_with("::(unnamed") || inside.starts_with("::(anonymous") {
                let Some(end) = inside.find(')') else {
                    return Err(format!("`{text}`: a tag without a name that does not end"));
                };
                found.push(Token::Unnamed);
                at += end + 1;
            } else {
                found.push(Token::Word(&text[start..at]));
            }
        } else if byte.is_ascii_digit() {
            let start = at;
            while at < bytes.len() && bytes[at].is_ascii_alphanumeric() {
                at += 1;
            }
            let number = text[start..at]
                .parse()
                .map_err(|_| format!("`{text}`: the number `{}`", &text[start..at]))?;
            found.push(Token::Number(number));
        } else if text[at..].starts_with("...") {
            found.push(Token::Ellipsis);
            at += 3;
        } else if text[at..].starts_with("(unnamed") || text[at..].starts_with("(anonymous") {
            // The place of the declaration follows, up to the closing mark.
            let Some(end) = text[at..].find(')') else {
                return Err(format!("`{text}`: a tag without a name that does not end"));
            };
            found.push(Token::Unnamed);
            at += end + 1;
        } else if b"*^()[]<>,".contains(&byte) {
            found.push(Token::Punct(byte as char));
            at += 1;
        } else {
            return Err(format!("`{text}`: the mark `{}`", byte as char));
        }
    }
    Ok(found)
}

/// What a declarator makes of the type before it, in the order in which the
/// steps apply.
enum Step {
    Pointer {
        block: bool,
        constant: bool,
        null: Null,
    },
    Array(Option<u64>),
    Function {
        parameters: Vec<Ty>,
        variadic: bool,
    },
}

struct Reader<'a> {
    tokens: Vec<Token<'a>>,
    at: usize,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<&Token<'a>> {
        self.tokens.get(self.at)
    }

    fn is(&self, punct: char) -> bool {
        self.peek() == Some(&Token::Punct(punct))
    }

    fn take(&mut self, punct: char) -> bool {
        let found = self.is(punct);
        self.at += usize::from(found);
        found
    }

    fn expect(&mut self, punct: char) -> Result<(), String> {
        if self.take(punct) {
            Ok(())
        } else {
            Err(format!("`{punct}` is missing before {:?}", self.peek()))
        }
    }

    fn ty(&mut self) -> Result<Ty, String> {
        let mut ty = self.words()?;
        for step in self.declarator()? {
            ty = match step {
                Step::Pointer {
                    block,
                    constant,
                    null,
                } => Ty {
                    kind: if block {
                        Kind::Block(Box::new(ty))
                    } else {
                        Kind::Pointer(Box::new(ty))
                    },
                    constant,
                    null,
                },
                Step::Array(len) => Ty::of(Kind::Array {
                    of: Box::new(ty),
                    len,
                }),
                Step::Function {
                    parameters,
                    variadic,
                } => Ty::of(Kind::Function {
                    returns: Box::new(ty),
                    parameters,
                    variadic,
                }),
            };
        }
        Ok(ty)
    }

    /// What `(` and `)` hold, whatever it is.
    fn skip_group(&mut self) -> Result<(), String> {
        self.expect('(')?;
        let mut depth = 1;
        while depth > 0 {
            match self.peek() {
                Some(Token::Punct('(')) => depth += 1,
                Some(Token::Punct(')')) => depth -= 1,
                Some(_) => {}
                None => return Err("a `(` that does not close".to_owned()),
            }
            self.at += 1;
        }
        Ok(())
    }

    /// A word that says something about the type next to it, and not what
    /// the type is. Returns whether one was read.
    fn qualifier(&mut self, constant: &mut bool, null: &mut Null) -> Result<bool, String> {
        let Some(Token::Word(word)) = self.peek() else {
            return Ok(false);
        };
        match *word {
            "const" => *constant = true,
            "_Nonnull" => *null = Null::Nonnull,
            "_Nullable" | "_Nullable_result" => *null = Null::Nullable,
            "_Null_unspecified" => *null = Null::Unspecified,
            "volatile"
            | "restrict"
            | "__restrict"
            | "__strong"
            | "__weak"
            | "__autoreleasing"
            | "__unsafe_unretained"
            | "__unaligned" => {}
            "__attribute__" => {
                let start = self.at;
                self.at += 1;
                self.skip_group()?;
                let vector = self.tokens[start..self.at]
                    .iter()
                    .any(|token| matches!(token, Token::Word(word) if word.contains("vector")));
                if vector {
                    return Err("a vector of the processor".to_owned());
                }
                return Ok(true);
            }
            _ => return Ok(false),
        }
        self.at += 1;
        Ok(true)
    }

    /// The words before the declarator: `const unsigned long`, `struct X`,
    /// `NSArray<NSString *>`, `id<NSCopying> _Nullable`.
    fn words(&mut self) -> Result<Ty, String> {
        let (mut constant, mut null) = (false, Null::Unspecified);
        let mut kindof = false;
        let mut builtin: Vec<&str> = Vec::new();
        let mut kind = None;
        loop {
            if self.qualifier(&mut constant, &mut null)? {
                continue;
            }
            let Some(Token::Word(word)) = self.peek() else {
                break;
            };
            let word = *word;
            // A name with another type right after it is no type: it is the
            // macro that an attribute of the type came from, which clang
            // prints in front, as in `CF_RETURNS_RETAINED CFStringRef`.
            let macro_before = matches!(
                &kind,
                Some(Kind::Name { arguments, protocols, .. })
                    if arguments.is_empty() && protocols.is_empty()
            );
            match word {
                "__kindof" => kindof = true,
                "void" | "char" | "short" | "int" | "long" | "float" | "double" | "signed"
                | "unsigned" | "_Bool" | "bool" | "__int128" => {
                    if macro_before {
                        kind = None;
                    }
                    if kind.is_some() {
                        break;
                    }
                    // `bool` is how clang prints `_Bool` where the header
                    // has the macro for it.
                    builtin.push(if word == "bool" { "_Bool" } else { word });
                }
                "_Complex" | "__fp16" | "__bf16" | "__mfp8" | "_Float16" | "_BitInt" => {
                    return Err(format!("`{word}`, which Rust has no type for"));
                }
                "typeof" | "__typeof__" | "__typeof" | "typeof_unqual" => {
                    return Err("the type of an expression".to_owned());
                }
                "_Atomic" => {
                    self.at += 1;
                    self.expect('(')?;
                    let inner = self.ty()?;
                    self.expect(')')?;
                    constant |= inner.constant;
                    kind = Some(inner.kind);
                    continue;
                }
                "struct" | "union" | "enum" => {
                    let tag = match word {
                        "struct" => Tag::Struct,
                        "union" => Tag::Union,
                        _ => Tag::Enum,
                    };
                    self.at += 1;
                    let name = match self.peek() {
                        Some(Token::Word(name)) => (*name).to_owned(),
                        Some(Token::Unnamed) => String::new(),
                        other => return Err(format!("{other:?} after `{word}`")),
                    };
                    kind = Some(Kind::Tag { tag, name });
                }
                name => {
                    if macro_before && builtin.is_empty() {
                        kind = None;
                    }
                    if kind.is_some() || !builtin.is_empty() {
                        break;
                    }
                    self.at += 1;
                    let mut arguments = Vec::new();
                    while self.take('<') {
                        loop {
                            arguments.push(self.ty()?);
                            if !self.take(',') {
                                break;
                            }
                        }
                        self.expect('>')?;
                    }
                    // `id` and `Class` are not classes with parameters: what
                    // they hold are protocols.
                    let mut protocols = Vec::new();
                    if matches!(name, "id" | "Class") {
                        for argument in std::mem::take(&mut arguments) {
                            match argument.kind {
                                Kind::Name { name, .. } => protocols.push(name),
                                other => return Err(format!("{other:?} as a protocol")),
                            }
                        }
                    }
                    kind = Some(Kind::Name {
                        name: name.to_owned(),
                        arguments,
                        protocols,
                        kindof: false,
                    });
                    continue;
                }
            }
            self.at += 1;
        }
        let kind = match (kind, builtin.is_empty()) {
            (Some(kind), true) => kind,
            (None, false) => Kind::Builtin(builtin_name(&builtin)?),
            (None, true) => return Err(format!("a type is missing before {:?}", self.peek())),
            (Some(_), false) => return Err("a name next to the words of a type".to_owned()),
        };
        let kind = match kind {
            Kind::Name {
                name,
                arguments,
                protocols,
                ..
            } => Kind::Name {
                name,
                arguments,
                protocols,
                kindof,
            },
            other => other,
        };
        Ok(Ty {
            kind,
            constant,
            null,
        })
    }

    /// The pointers, arrays and parameters after the words. The steps come
    /// back in the order in which they apply to the type before them.
    fn declarator(&mut self) -> Result<Vec<Step>, String> {
        let mut steps = Vec::new();
        while self.is('*') || self.is('^') {
            let block = self.is('^');
            self.at += 1;
            let (mut constant, mut null) = (false, Null::Unspecified);
            while self.qualifier(&mut constant, &mut null)? {}
            steps.push(Step::Pointer {
                block,
                constant,
                null,
            });
        }
        // `(` opens a declarator inside this one when a pointer follows it,
        // and the parameters of a function otherwise.
        let nested = self.is('(')
            && matches!(
                self.tokens.get(self.at + 1),
                Some(Token::Punct('*' | '^' | '('))
            );
        let inner = if nested {
            self.at += 1;
            let inner = self.declarator()?;
            self.expect(')')?;
            inner
        } else {
            Vec::new()
        };
        let mut after = Vec::new();
        loop {
            if self.take('[') {
                let len = match self.peek() {
                    Some(Token::Number(len)) => {
                        let len = *len;
                        self.at += 1;
                        Some(len)
                    }
                    _ => None,
                };
                self.expect(']')?;
                after.push(Step::Array(len));
            } else if self.take('(') {
                let mut parameters = Vec::new();
                let mut variadic = false;
                let nothing = matches!(self.peek(), Some(Token::Word("void")))
                    && self.tokens.get(self.at + 1) == Some(&Token::Punct(')'));
                if nothing {
                    self.at += 1;
                } else if !self.is(')') {
                    loop {
                        if self.peek() == Some(&Token::Ellipsis) {
                            self.at += 1;
                            variadic = true;
                            break;
                        }
                        parameters.push(self.ty()?);
                        if !self.take(',') {
                            break;
                        }
                    }
                }
                self.expect(')')?;
                after.push(Step::Function {
                    parameters,
                    variadic,
                });
                // What is said of the function itself, as that it never
                // blocks, comes after its parameters.
                let (mut constant, mut null) = (false, Null::Unspecified);
                while matches!(self.peek(), Some(Token::Word("__attribute__")))
                    && self.qualifier(&mut constant, &mut null)?
                {}
            } else {
                break;
            }
        }
        // `int[2][3]` is two arrays of three: the last one is the nearest
        // to the type.
        steps.extend(after.into_iter().rev());
        steps.extend(inner);
        Ok(steps)
    }
}

/// One name for each type of the language, however its words are ordered.
fn builtin_name(words: &[&str]) -> Result<&'static str, String> {
    let count = |word: &str| words.iter().filter(|found| **found == word).count();
    let unsigned = count("unsigned") > 0;
    let signed = count("signed") > 0;
    let longs = count("long");
    let has = |word: &str| count(word) > 0;
    let name = if has("void") {
        "void"
    } else if has("_Bool") {
        "_Bool"
    } else if has("char") {
        match (unsigned, signed) {
            (true, _) => "unsigned char",
            (false, true) => "signed char",
            (false, false) => "char",
        }
    } else if has("short") {
        if unsigned { "unsigned short" } else { "short" }
    } else if has("__int128") {
        if unsigned {
            "unsigned __int128"
        } else {
            "__int128"
        }
    } else if has("float") {
        "float"
    } else if has("double") {
        if longs > 0 { "long double" } else { "double" }
    } else {
        match (longs, unsigned) {
            (0, false) => "int",
            (0, true) => "unsigned int",
            (1, false) => "long",
            (1, true) => "unsigned long",
            (_, false) => "long long",
            (_, true) => "unsigned long long",
        }
    };
    if words.len() > 4 {
        return Err(format!("the words `{}`", words.join(" ")));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The type again, in one line that shows how it was read.
    fn shown(ty: &Ty) -> String {
        let mut text = match &ty.kind {
            Kind::Builtin(name) => (*name).to_owned(),
            Kind::Name {
                name,
                arguments,
                protocols,
                kindof,
            } => {
                let mut text = String::new();
                if *kindof {
                    text.push_str("kindof ");
                }
                text.push_str(name);
                if !arguments.is_empty() {
                    let inner: Vec<String> = arguments.iter().map(shown).collect();
                    text.push_str(&format!("<{}>", inner.join(", ")));
                }
                if !protocols.is_empty() {
                    text.push_str(&format!("<protocols {}>", protocols.join(", ")));
                }
                text
            }
            Kind::Tag { tag, name } => format!("{tag:?} {name}").to_lowercase(),
            Kind::Pointer(to) => format!("pointer({})", shown(to)),
            Kind::Block(to) => format!("block({})", shown(to)),
            Kind::Function {
                returns,
                parameters,
                variadic,
            } => {
                let mut inner: Vec<String> = parameters.iter().map(shown).collect();
                if *variadic {
                    inner.push("...".to_owned());
                }
                format!("fn({}) -> {}", inner.join(", "), shown(returns))
            }
            Kind::Array { of, len } => match len {
                Some(len) => format!("[{}; {len}]", shown(of)),
                None => format!("[{}]", shown(of)),
            },
        };
        if ty.constant {
            text = format!("const {text}");
        }
        match ty.null {
            Null::Nonnull => text.push('!'),
            Null::Nullable => text.push('?'),
            Null::Unspecified => {}
        }
        text
    }

    fn reads(text: &str) -> String {
        match read(text) {
            Ok(ty) => shown(&ty),
            Err(error) => format!("error: {error}"),
        }
    }

    #[test]
    fn the_words_of_a_type_are_one_name() {
        assert_eq!(reads("int"), "int");
        assert_eq!(reads("unsigned"), "unsigned int");
        assert_eq!(reads("long unsigned int"), "unsigned long");
        assert_eq!(reads("unsigned long long"), "unsigned long long");
        assert_eq!(reads("const signed char"), "const signed char");
        assert_eq!(reads("long double"), "long double");
        assert_eq!(reads("struct CGRect"), "struct cgrect");
        assert_eq!(
            reads("struct (unnamed struct at /sdk/A b.framework/Headers/C.h:12:3)"),
            "struct "
        );
        assert_eq!(
            reads("enum NSStringCompareOptions"),
            "enum nsstringcompareoptions"
        );
        assert_eq!(
            reads("struct _GLKMatrix4::(anonymous at /sdk/GLKit.framework/Headers/T.h:5:3)[2]"),
            "[struct ; 2]"
        );
        assert_eq!(reads("CGFloat"), "CGFloat");
        assert_eq!(reads("_Atomic(int)"), "int");
    }

    #[test]
    fn a_macro_in_front_of_a_type_is_passed_over() {
        assert_eq!(reads("bool"), "_Bool");
        assert_eq!(
            reads("CM_RETURNS_RETAINED CMClockRef (void)"),
            "fn() -> CMClockRef"
        );
        assert_eq!(
            reads("NW_RETURNS_RETAINED nw_protocol_options_t  _Nonnull (void)"),
            "fn() -> nw_protocol_options_t!"
        );
        assert_eq!(
            reads("API_AVAILABLE const char *const"),
            "const pointer(const char)"
        );
        assert_eq!(
            reads("API_UNAVAILABLE NSArray<NSNumber *> *"),
            "pointer(NSArray<pointer(NSNumber)>)"
        );
        assert_eq!(
            reads("OSErr (SpeechChannel, CF_RETURNS_RETAINED CFStringRef *)"),
            "fn(SpeechChannel, pointer(CFStringRef)) -> OSErr"
        );
        assert_eq!(
            reads("API_DEPRECATED struct stat *"),
            "pointer(struct stat)"
        );
        assert_eq!(
            reads("OSStatus (^)(SInt64, UInt8) __attribute__((nonblocking))"),
            "block(fn(SInt64, UInt8) -> OSStatus)"
        );
        // Two names that are both types have nothing between them to tell
        // them apart from this, and no printed type has that.
        assert_eq!(
            reads("NSArray<NSString *> NSString"),
            "error: `NSArray<NSString *> NSString`: `Word(\"NSString\")` after the type"
        );
    }

    #[test]
    fn pointers_carry_what_the_header_says_about_null() {
        assert_eq!(reads("NSString * _Nonnull"), "pointer(NSString)!");
        assert_eq!(reads("const char *"), "pointer(const char)");
        assert_eq!(reads("char *const"), "const pointer(char)");
        assert_eq!(
            reads("NSError * _Nullable * _Nullable"),
            "pointer(pointer(NSError)?)?"
        );
        assert_eq!(
            reads("NSError * _Nullable __autoreleasing * _Null_unspecified"),
            "pointer(pointer(NSError)?)"
        );
        assert_eq!(
            reads("const NSErrorUserInfoKey _Nonnull"),
            "const NSErrorUserInfoKey!"
        );
        assert_eq!(reads("id _Nullable"), "id?");
        assert_eq!(reads("void * _Nullable_result"), "pointer(void)?");
    }

    #[test]
    fn what_stands_in_angles_is_kept() {
        assert_eq!(
            reads("NSDictionary<NSString *,id> * _Nonnull"),
            "pointer(NSDictionary<pointer(NSString), id>)!"
        );
        assert_eq!(
            reads("NSArray<__kindof NSView *> *"),
            "pointer(NSArray<pointer(kindof NSView)>)"
        );
        assert_eq!(
            reads("id<NSCopying, NSCoding> _Nonnull"),
            "id<protocols NSCopying, NSCoding>!"
        );
        assert_eq!(reads("Class<NSObject>"), "Class<protocols NSObject>");
        assert_eq!(
            reads("NSObject<NSCopying> *"),
            "pointer(NSObject<NSCopying>)"
        );
        assert_eq!(
            reads("__kindof NSView * _Nullable"),
            "pointer(kindof NSView)?"
        );
    }

    #[test]
    fn blocks_and_functions_are_read_from_the_inside() {
        assert_eq!(reads("void (^)(void)"), "block(fn() -> void)");
        assert_eq!(
            reads("void (^ _Nullable)(BOOL, NSError * _Nullable)"),
            "block(fn(BOOL, pointer(NSError)?) -> void)?"
        );
        assert_eq!(
            reads("int (*)(void *, int)"),
            "pointer(fn(pointer(void), int) -> int)"
        );
        assert_eq!(
            reads("NSString * _Nonnull (NSRange)"),
            "fn(NSRange) -> pointer(NSString)!"
        );
        assert_eq!(
            reads("void (^ _Nonnull)(void (^ _Nonnull)(BOOL))"),
            "block(fn(block(fn(BOOL) -> void)!) -> void)!"
        );
        assert_eq!(
            reads("void (^ _Nonnull (^ _Nonnull)(int))(void)"),
            "block(fn(int) -> block(fn() -> void)!)!"
        );
        assert_eq!(
            reads("NSInteger (NSString *, ...)"),
            "fn(pointer(NSString), ...) -> NSInteger"
        );
        assert_eq!(reads("void ()"), "fn() -> void");
        assert_eq!(
            reads("void * _Nullable (* _Nullable)(void * _Nullable)"),
            "pointer(fn(pointer(void)?) -> pointer(void)?)?"
        );
    }

    #[test]
    fn arrays_are_read_with_the_nearest_one_last() {
        assert_eq!(reads("char[4]"), "[char; 4]");
        assert_eq!(reads("unsigned short[]"), "[unsigned short]");
        assert_eq!(reads("int[2][3]"), "[[int; 3]; 2]");
        assert_eq!(reads("float (*)[4]"), "pointer([float; 4])");
        assert_eq!(reads("void *[4]"), "[pointer(void); 4]");
    }

    #[test]
    fn what_rust_has_no_type_for_is_an_error() {
        assert!(reads("__attribute__((neon_vector_type(4))) float").starts_with("error: a vector"));
        assert!(reads("float _Complex").starts_with("error: "));
        assert!(reads("typeof(x)").starts_with("error: "));
        assert!(reads("int int2 int3").starts_with("error: "));
    }
}
