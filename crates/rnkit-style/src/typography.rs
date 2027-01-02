//! Opt-in system typography. Line limits and alignment are logical values.
//! The host still measures text, shapes clusters, and performs truncation.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum FontWeight {
    Thin = 100,
    ExtraLight = 200,
    Light = 300,
    #[default]
    Regular = 400,
    Medium = 500,
    Semibold = 600,
    Bold = 700,
    ExtraBold = 800,
    Black = 900,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub enum TextAlign {
    Start = 1,
    #[default]
    Center = 2,
    End = 3,
}

/// A complete label style. The default uses 17 logical units, the system
/// font at normal weight, centered on one line with clipping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct TextStyle {
    pub size: u16,
    pub weight: FontWeight,
    pub limit: u16,
    pub alignment: TextAlign,
    /// Placement of the line block within a taller label.
    pub vertical: rnkit_layout::Position,
    pub truncate: bool,
}

/// The face of a text and the space in it, apart from its size and weight.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "vm-wire", derive(serde::Serialize, serde::Deserialize))]
pub struct Font {
    /// The family of a font that the app or a package brings, or of one
    /// that the system has. Without one the text is in the system font.
    pub family: Option<String>,
    /// Points from one baseline to the next. Zero leaves it to the font.
    pub line_height: u16,
    /// Hundredths of a point between two letters.
    pub letter_spacing: i16,
    /// A line under the letters.
    pub underline: bool,
    /// A line through the letters, as for words that were taken out.
    pub strikethrough: bool,
}

impl Font {
    /// Family, line height and letter spacing in the order that a host
    /// reads them: `family`, a unit separator and two numbers. The lines
    /// follow as a third number if there are any.
    #[doc(hidden)]
    pub fn wire(&self) -> String {
        let mut wire = format!(
            "{}\u{1f}{}\u{1f}{}",
            self.family.as_deref().unwrap_or_default(),
            self.line_height,
            self.letter_spacing
        );
        if self.lines() != 0 {
            wire.push('\u{1f}');
            wire.push_str(&self.lines().to_string());
        }
        wire
    }
    /// One for a line under the letters, and two for one through them.
    #[doc(hidden)]
    pub fn lines(&self) -> u8 {
        u8::from(self.underline) | (u8::from(self.strikethrough) << 1)
    }
}

impl Default for TextStyle {
    fn default() -> Self {
        Self::new()
    }
}

impl TextStyle {
    pub const fn new() -> Self {
        Self {
            size: 17,
            weight: FontWeight::Regular,
            limit: 0,
            alignment: TextAlign::Center,
            vertical: rnkit_layout::Position::Center,
            truncate: false,
        }
    }
    /// Logical font size before applying the platform text scale.
    pub const fn font_size(mut self, size: u16) -> Self {
        self.size = if size == 0 { 1 } else { size };
        self
    }
    pub const fn font_weight(mut self, weight: FontWeight) -> Self {
        self.weight = weight;
        self
    }
    pub const fn bold(self) -> Self {
        self.font_weight(FontWeight::Bold)
    }
    /// Maximum visible lines. Zero, which is the default, wraps as often as it
    /// takes.
    pub const fn lines(mut self, limit: u16) -> Self {
        // Zero is what a new style has. Asked for, it also goes before dots.
        self.limit = if limit == 0 { u16::MAX } else { limit };
        self
    }
    /// End with three dots where the lines are used up. That is one line, unless
    /// `lines` says more.
    pub const fn ellipsis(mut self) -> Self {
        self.truncate = true;
        // Words that wrap as they like have no end to put the dots at.
        if self.limit == 0 {
            self.limit = 1;
        }
        self
    }
    pub const fn text_align(mut self, alignment: TextAlign) -> Self {
        self.alignment = alignment;
        self
    }

    /// Place the text at the top, center or bottom of the label.
    pub const fn vertical_align(mut self, alignment: rnkit_layout::Position) -> Self {
        self.vertical = alignment;
        self
    }

    /// The line limit for a host. Zero is none.
    #[doc(hidden)]
    pub const fn most_lines(self) -> u16 {
        if self.limit == u16::MAX {
            0
        } else {
            self.limit
        }
    }

    /// Little-endian logical size, numeric weight, line limit and flags.
    #[doc(hidden)]
    pub fn wire(self) -> u64 {
        // Preserve the original wire word for the default position.
        let vertical = match self.vertical {
            rnkit_layout::Position::Center => 0,
            other => other as u64,
        };
        u64::from(self.size.max(1))
            | ((self.weight as u64) << 16)
            | (u64::from(self.most_lines()) << 32)
            | ((self.alignment as u64) << 48)
            | (u64::from(self.truncate && self.most_lines() != 0) << 50)
            | (vertical << 51)
    }
}
