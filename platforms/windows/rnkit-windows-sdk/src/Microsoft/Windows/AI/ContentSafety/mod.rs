#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContentFilterOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ContentFilterOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ContentFilterOptions {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ContentFilterOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn PromptMaxAllowedSeverityLevel(&self) -> windows_core::Result<TextContentFilterSeverity> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PromptMaxAllowedSeverityLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetPromptMaxAllowedSeverityLevel<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<TextContentFilterSeverity>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPromptMaxAllowedSeverityLevel)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn ResponseMaxAllowedSeverityLevel(
        &self,
    ) -> windows_core::Result<TextContentFilterSeverity> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResponseMaxAllowedSeverityLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetResponseMaxAllowedSeverityLevel<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<TextContentFilterSeverity>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetResponseMaxAllowedSeverityLevel)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn ImageMaxAllowedSeverityLevel(&self) -> windows_core::Result<ImageContentFilterSeverity> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ImageMaxAllowedSeverityLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetImageMaxAllowedSeverityLevel<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ImageContentFilterSeverity>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetImageMaxAllowedSeverityLevel)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for ContentFilterOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IContentFilterOptions>();
}
unsafe impl windows_core::Interface for ContentFilterOptions {
    type Vtable = <IContentFilterOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IContentFilterOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ContentFilterOptions {
    const NAME: &'static str = "Microsoft.Windows.AI.ContentSafety.ContentFilterOptions";
}
unsafe impl Send for ContentFilterOptions {}
unsafe impl Sync for ContentFilterOptions {}
windows_core::imp::define_winrt_interface!(
    IContentFilterOptions,
    IContentFilterOptions_Vtbl,
    0x6808be9f_80d2_5136_8a8a_1f5c52c824ad,
    b"Microsoft.Windows.AI.ContentSafety.IContentFilterOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IContentFilterOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PromptMaxAllowedSeverityLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPromptMaxAllowedSeverityLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResponseMaxAllowedSeverityLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetResponseMaxAllowedSeverityLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ImageMaxAllowedSeverityLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetImageMaxAllowedSeverityLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IImageContentFilterSeverity,
    IImageContentFilterSeverity_Vtbl,
    0xf1563582_c66a_5861_9995_1440b05191ac,
    b"Microsoft.Windows.AI.ContentSafety.IImageContentFilterSeverity"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageContentFilterSeverity_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AdultContentLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut SeverityLevel,
    ) -> windows_core::HRESULT,
    pub SetAdultContentLevel:
        unsafe extern "system" fn(*mut core::ffi::c_void, SeverityLevel) -> windows_core::HRESULT,
    pub RacyContentLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut SeverityLevel,
    ) -> windows_core::HRESULT,
    pub SetRacyContentLevel:
        unsafe extern "system" fn(*mut core::ffi::c_void, SeverityLevel) -> windows_core::HRESULT,
    pub GoryContentLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut SeverityLevel,
    ) -> windows_core::HRESULT,
    pub SetGoryContentLevel:
        unsafe extern "system" fn(*mut core::ffi::c_void, SeverityLevel) -> windows_core::HRESULT,
    pub ViolentContentLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut SeverityLevel,
    ) -> windows_core::HRESULT,
    pub SetViolentContentLevel:
        unsafe extern "system" fn(*mut core::ffi::c_void, SeverityLevel) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IImageContentFilterSeverityFactory,
    IImageContentFilterSeverityFactory_Vtbl,
    0xead11457_81b1_5b81_9ca3_c5b04b4df043,
    b"Microsoft.Windows.AI.ContentSafety.IImageContentFilterSeverityFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageContentFilterSeverityFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        SeverityLevel,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextContentFilterSeverity,
    ITextContentFilterSeverity_Vtbl,
    0x68c1ee47_c35c_5f4c_a647_b0c0f64aa0d5,
    b"Microsoft.Windows.AI.ContentSafety.ITextContentFilterSeverity"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextContentFilterSeverity_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Hate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut SeverityLevel,
    ) -> windows_core::HRESULT,
    pub SetHate:
        unsafe extern "system" fn(*mut core::ffi::c_void, SeverityLevel) -> windows_core::HRESULT,
    pub Sexual: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut SeverityLevel,
    ) -> windows_core::HRESULT,
    pub SetSexual:
        unsafe extern "system" fn(*mut core::ffi::c_void, SeverityLevel) -> windows_core::HRESULT,
    pub Violent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut SeverityLevel,
    ) -> windows_core::HRESULT,
    pub SetViolent:
        unsafe extern "system" fn(*mut core::ffi::c_void, SeverityLevel) -> windows_core::HRESULT,
    pub SelfHarm: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut SeverityLevel,
    ) -> windows_core::HRESULT,
    pub SetSelfHarm:
        unsafe extern "system" fn(*mut core::ffi::c_void, SeverityLevel) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextContentFilterSeverityFactory,
    ITextContentFilterSeverityFactory_Vtbl,
    0xe0ca501e_4004_501e_8984_442d091607d4,
    b"Microsoft.Windows.AI.ContentSafety.ITextContentFilterSeverityFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextContentFilterSeverityFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        SeverityLevel,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageContentFilterSeverity(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ImageContentFilterSeverity,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ImageContentFilterSeverity {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ImageContentFilterSeverity,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn AdultContentLevel(&self) -> windows_core::Result<SeverityLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdultContentLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAdultContentLevel(&self, value: SeverityLevel) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAdultContentLevel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn RacyContentLevel(&self) -> windows_core::Result<SeverityLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RacyContentLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRacyContentLevel(&self, value: SeverityLevel) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRacyContentLevel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GoryContentLevel(&self) -> windows_core::Result<SeverityLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GoryContentLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetGoryContentLevel(&self, value: SeverityLevel) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetGoryContentLevel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ViolentContentLevel(&self) -> windows_core::Result<SeverityLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ViolentContentLevel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetViolentContentLevel(&self, value: SeverityLevel) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetViolentContentLevel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CreateInstance(severityforallcategories: SeverityLevel) -> windows_core::Result<Self> {
        Self::IImageContentFilterSeverityFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                severityforallcategories,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IImageContentFilterSeverityFactory<
        R,
        F: FnOnce(&IImageContentFilterSeverityFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ImageContentFilterSeverity,
            IImageContentFilterSeverityFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ImageContentFilterSeverity {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IImageContentFilterSeverity>();
}
unsafe impl windows_core::Interface for ImageContentFilterSeverity {
    type Vtable = <IImageContentFilterSeverity as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IImageContentFilterSeverity as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ImageContentFilterSeverity {
    const NAME: &'static str = "Microsoft.Windows.AI.ContentSafety.ImageContentFilterSeverity";
}
unsafe impl Send for ImageContentFilterSeverity {}
unsafe impl Sync for ImageContentFilterSeverity {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SeverityLevel(pub i32);
impl SeverityLevel {
    pub const Minimum: Self = Self(10);
    pub const Low: Self = Self(11);
    pub const Medium: Self = Self(12);
    pub const High: Self = Self(13);
}
impl windows_core::imp::TypeKind for SeverityLevel {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for SeverityLevel {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.ContentSafety.SeverityLevel;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.ContentSafety.SeverityLevel",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextContentFilterSeverity(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TextContentFilterSeverity,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TextContentFilterSeverity {
    pub fn new() -> windows_core::Result<Self> {
        Self::IActivationFactory(|f| f.ActivateInstance::<Self>())
    }
    fn IActivationFactory<
        R,
        F: FnOnce(&windows_core::imp::IGenericFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            TextContentFilterSeverity,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Hate(&self) -> windows_core::Result<SeverityLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Hate)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHate(&self, value: SeverityLevel) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHate)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Sexual(&self) -> windows_core::Result<SeverityLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Sexual)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSexual(&self, value: SeverityLevel) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSexual)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Violent(&self) -> windows_core::Result<SeverityLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Violent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetViolent(&self, value: SeverityLevel) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetViolent)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn SelfHarm(&self) -> windows_core::Result<SeverityLevel> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SelfHarm)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSelfHarm(&self, value: SeverityLevel) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSelfHarm)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CreateInstance(severityforallcategories: SeverityLevel) -> windows_core::Result<Self> {
        Self::ITextContentFilterSeverityFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                severityforallcategories,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ITextContentFilterSeverityFactory<
        R,
        F: FnOnce(&ITextContentFilterSeverityFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            TextContentFilterSeverity,
            ITextContentFilterSeverityFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for TextContentFilterSeverity {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITextContentFilterSeverity>();
}
unsafe impl windows_core::Interface for TextContentFilterSeverity {
    type Vtable = <ITextContentFilterSeverity as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITextContentFilterSeverity as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TextContentFilterSeverity {
    const NAME: &'static str = "Microsoft.Windows.AI.ContentSafety.TextContentFilterSeverity";
}
unsafe impl Send for TextContentFilterSeverity {}
unsafe impl Sync for TextContentFilterSeverity {}
