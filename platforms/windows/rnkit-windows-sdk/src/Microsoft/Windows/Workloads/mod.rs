#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WorkloadPriority(pub i32);
impl WorkloadPriority {
    pub const Undefined: Self = Self(0);
    pub const Background: Self = Self(1);
    pub const Foreground: Self = Self(9);
}
impl windows_core::imp::TypeKind for WorkloadPriority {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for WorkloadPriority {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Workloads.WorkloadPriority;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.Windows.Workloads.WorkloadPriority");
}
