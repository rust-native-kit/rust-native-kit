#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TextPatternRangeEndpoint(pub i32);
impl TextPatternRangeEndpoint {
    pub const Start: Self = Self(0);
    pub const End: Self = Self(1);
}
impl windows_core::imp::TypeKind for TextPatternRangeEndpoint {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for TextPatternRangeEndpoint {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Xaml.Automation.Text.TextPatternRangeEndpoint;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.UI.Xaml.Automation.Text.TextPatternRangeEndpoint",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TextUnit(pub i32);
impl TextUnit {
    pub const Character: Self = Self(0);
    pub const Format: Self = Self(1);
    pub const Word: Self = Self(2);
    pub const Line: Self = Self(3);
    pub const Paragraph: Self = Self(4);
    pub const Page: Self = Self(5);
    pub const Document: Self = Self(6);
}
impl windows_core::imp::TypeKind for TextUnit {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for TextUnit {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.UI.Xaml.Automation.Text.TextUnit;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.UI.Xaml.Automation.Text.TextUnit");
}
