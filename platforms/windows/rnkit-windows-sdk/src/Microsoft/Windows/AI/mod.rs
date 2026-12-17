#[cfg(feature = "Windows_AI_ContentSafety")]
pub mod ContentSafety;
#[cfg(feature = "Windows_AI_Foundation")]
pub mod Foundation;
#[cfg(feature = "Windows_AI_Imaging")]
pub mod Imaging;
#[cfg(feature = "Windows_AI_MachineLearning")]
pub mod MachineLearning;
#[cfg(feature = "Windows_AI_Text")]
pub mod Text;
pub struct AICapabilities;
impl AICapabilities {
    pub fn HasAICapability(category: AICapabilityCategory) -> windows_core::Result<bool> {
        Self::IAICapabilitiesStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HasAICapability)(
                windows_core::Interface::as_raw(this),
                category,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IAICapabilitiesStatics<R, F: FnOnce(&IAICapabilitiesStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<AICapabilities, IAICapabilitiesStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for AICapabilities {
    const NAME: &'static str = "Microsoft.Windows.AI.AICapabilities";
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AICapabilityCategory(pub i32);
impl AICapabilityCategory {
    pub const CopilotPlusPC: Self = Self(0);
}
impl windows_core::imp::TypeKind for AICapabilityCategory {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AICapabilityCategory {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.AICapabilityCategory;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.Windows.AI.AICapabilityCategory");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AIFeatureReadyResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AIFeatureReadyResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AIFeatureReadyResult {
    pub fn Error(&self) -> windows_core::Result<windows_core::HRESULT> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Error)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ErrorDisplayText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ErrorDisplayText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ExtendedError(&self) -> windows_core::Result<windows_core::HRESULT> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExtendedError)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Status(&self) -> windows_core::Result<AIFeatureReadyResultState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PackageInstallationFailed(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IAIFeatureReadyResult2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PackageInstallationFailed)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for AIFeatureReadyResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAIFeatureReadyResult>();
}
unsafe impl windows_core::Interface for AIFeatureReadyResult {
    type Vtable = <IAIFeatureReadyResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAIFeatureReadyResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AIFeatureReadyResult {
    const NAME: &'static str = "Microsoft.Windows.AI.AIFeatureReadyResult";
}
unsafe impl Send for AIFeatureReadyResult {}
unsafe impl Sync for AIFeatureReadyResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AIFeatureReadyResultState(pub i32);
impl AIFeatureReadyResultState {
    pub const InProgress: Self = Self(0);
    pub const Success: Self = Self(1);
    pub const Failure: Self = Self(2);
}
impl windows_core::imp::TypeKind for AIFeatureReadyResultState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AIFeatureReadyResultState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.AIFeatureReadyResultState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.AIFeatureReadyResultState",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AIFeatureReadyState(pub i32);
impl AIFeatureReadyState {
    pub const Ready: Self = Self(0);
    pub const NotReady: Self = Self(1);
    pub const NotSupportedOnCurrentSystem: Self = Self(2);
    pub const DisabledByUser: Self = Self(3);
}
impl windows_core::imp::TypeKind for AIFeatureReadyState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for AIFeatureReadyState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.AIFeatureReadyState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.Windows.AI.AIFeatureReadyState");
}
windows_core::imp::define_winrt_interface!(
    IAICapabilitiesStatics,
    IAICapabilitiesStatics_Vtbl,
    0x37968861_98ee_599c_aa38_aa79866d6ddc,
    b"Microsoft.Windows.AI.IAICapabilitiesStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAICapabilitiesStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HasAICapability: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        AICapabilityCategory,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAIFeatureReadyResult,
    IAIFeatureReadyResult_Vtbl,
    0x936a78a6_c242_5937_9814_e512d4193a6d,
    b"Microsoft.Windows.AI.IAIFeatureReadyResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAIFeatureReadyResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Error: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
    pub ErrorDisplayText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut AIFeatureReadyResultState,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAIFeatureReadyResult2,
    IAIFeatureReadyResult2_Vtbl,
    0xec5f1d67_43c1_5bdb_b9f4_a0c7110582cb,
    b"Microsoft.Windows.AI.IAIFeatureReadyResult2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAIFeatureReadyResult2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PackageInstallationFailed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
