//! JVM type descriptors.
use crate::{Result, err};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum JavaType {
    Void,
    Boolean,
    Byte,
    Char,
    Short,
    Int,
    Long,
    Float,
    Double,
    /// Internal name, such as `java/lang/String`.
    Object(String),
    Array(Box<JavaType>),
}

impl JavaType {
    /// Local variable slots the type occupies.
    pub fn slots(&self) -> u16 {
        match self {
            Self::Long | Self::Double => 2,
            _ => 1,
        }
    }

    /// The class at the bottom of nested arrays, if the type names one.
    pub fn class(&self) -> Option<&str> {
        match self {
            Self::Object(name) => Some(name),
            Self::Array(element) => element.class(),
            _ => None,
        }
    }

    /// The type as Java source writes it, with simple class names.
    pub fn java(&self) -> String {
        match self {
            Self::Void => "void".into(),
            Self::Boolean => "boolean".into(),
            Self::Byte => "byte".into(),
            Self::Char => "char".into(),
            Self::Short => "short".into(),
            Self::Int => "int".into(),
            Self::Long => "long".into(),
            Self::Float => "float".into(),
            Self::Double => "double".into(),
            Self::Object(name) => simple_name(name).replace('$', "."),
            Self::Array(element) => format!("{}[]", element.java()),
        }
    }
}

/// `android/view/View$OnClickListener` gives `View$OnClickListener`.
pub fn simple_name(internal: &str) -> &str {
    internal.rsplit_once('/').map_or(internal, |(_, name)| name)
}

/// `android/view/View$OnClickListener` gives `android/view`.
pub fn package(internal: &str) -> &str {
    internal.rsplit_once('/').map_or("", |(package, _)| package)
}

fn one(text: &str) -> Result<(JavaType, &str)> {
    let Some(first) = text.chars().next() else {
        return err("empty descriptor");
    };
    let rest = &text[1..];
    Ok(match first {
        'V' => (JavaType::Void, rest),
        'Z' => (JavaType::Boolean, rest),
        'B' => (JavaType::Byte, rest),
        'C' => (JavaType::Char, rest),
        'S' => (JavaType::Short, rest),
        'I' => (JavaType::Int, rest),
        'J' => (JavaType::Long, rest),
        'F' => (JavaType::Float, rest),
        'D' => (JavaType::Double, rest),
        'L' => {
            let Some(end) = rest.find(';') else {
                return err(format!("unterminated class in descriptor {text}"));
            };
            (JavaType::Object(rest[..end].to_owned()), &rest[end + 1..])
        }
        '[' => {
            let (element, rest) = one(rest)?;
            (JavaType::Array(Box::new(element)), rest)
        }
        other => return err(format!("unknown descriptor character {other}")),
    })
}

/// Parses a field descriptor, such as `[I`.
pub fn field(descriptor: &str) -> Result<JavaType> {
    match one(descriptor)? {
        (parsed, "") => Ok(parsed),
        _ => err(format!("trailing text in descriptor {descriptor}")),
    }
}

/// Parses a method descriptor into its parameters and its result.
pub fn method(descriptor: &str) -> Result<(Vec<JavaType>, JavaType)> {
    let Some(mut rest) = descriptor.strip_prefix('(') else {
        return err(format!("not a method descriptor: {descriptor}"));
    };
    let mut parameters = Vec::new();
    while !rest.starts_with(')') {
        let (parsed, after) = one(rest)?;
        parameters.push(parsed);
        rest = after;
    }
    Ok((parameters, field(&rest[1..])?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_arrays_and_wide_types() {
        let (parameters, result) =
            method("([[Ljava/lang/String;JD[I)Landroid/view/View$OnClickListener;").unwrap();
        assert_eq!(parameters.len(), 4);
        assert_eq!(parameters[0].java(), "String[][]");
        assert_eq!(parameters.iter().map(JavaType::slots).sum::<u16>(), 6);
        assert_eq!(result.java(), "View.OnClickListener");
        assert_eq!(result.class(), Some("android/view/View$OnClickListener"));
        assert!(method("(L)V").is_err());
    }
}
