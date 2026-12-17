#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CameraCaptureUI(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CameraCaptureUI,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CameraCaptureUI {
    pub fn PhotoSettings(&self) -> windows_core::Result<CameraCaptureUIPhotoCaptureSettings> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PhotoSettings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn VideoSettings(&self) -> windows_core::Result<CameraCaptureUIVideoCaptureSettings> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).VideoSettings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn CaptureFileAsync(
        &self,
        mode: CameraCaptureUIMode,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<super::super::super::super::Windows::Storage::StorageFile>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CaptureFileAsync)(
                windows_core::Interface::as_raw(self),
                mode,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "UI")]
    pub fn CreateInstance(
        windowid: super::super::super::UI::WindowId,
    ) -> windows_core::Result<Self> {
        Self::ICameraCaptureUIFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                windowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI")]
    fn ICameraCaptureUIFactory<
        R,
        F: FnOnce(&ICameraCaptureUIFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<CameraCaptureUI, ICameraCaptureUIFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CameraCaptureUI {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICameraCaptureUI>();
}
unsafe impl windows_core::Interface for CameraCaptureUI {
    type Vtable = <ICameraCaptureUI as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICameraCaptureUI as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CameraCaptureUI {
    const NAME: &'static str = "Microsoft.Windows.Media.Capture.CameraCaptureUI";
}
unsafe impl Send for CameraCaptureUI {}
unsafe impl Sync for CameraCaptureUI {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CameraCaptureUIMaxPhotoResolution(pub i32);
impl CameraCaptureUIMaxPhotoResolution {
    pub const HighestAvailable: Self = Self(0);
    pub const VerySmallQvga: Self = Self(1);
    pub const SmallVga: Self = Self(2);
    pub const MediumXga: Self = Self(3);
    pub const Large3M: Self = Self(4);
    pub const VeryLarge5M: Self = Self(5);
}
impl windows_core::imp::TypeKind for CameraCaptureUIMaxPhotoResolution {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CameraCaptureUIMaxPhotoResolution {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Media.Capture.CameraCaptureUIMaxPhotoResolution;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Media.Capture.CameraCaptureUIMaxPhotoResolution",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CameraCaptureUIMaxVideoResolution(pub i32);
impl CameraCaptureUIMaxVideoResolution {
    pub const HighestAvailable: Self = Self(0);
    pub const LowDefinition: Self = Self(1);
    pub const StandardDefinition: Self = Self(2);
    pub const HighDefinition: Self = Self(3);
}
impl windows_core::imp::TypeKind for CameraCaptureUIMaxVideoResolution {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CameraCaptureUIMaxVideoResolution {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Media.Capture.CameraCaptureUIMaxVideoResolution;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Media.Capture.CameraCaptureUIMaxVideoResolution",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CameraCaptureUIMode(pub i32);
impl CameraCaptureUIMode {
    pub const PhotoOrVideo: Self = Self(0);
    pub const Photo: Self = Self(1);
    pub const Video: Self = Self(2);
}
impl windows_core::imp::TypeKind for CameraCaptureUIMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CameraCaptureUIMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Media.Capture.CameraCaptureUIMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Media.Capture.CameraCaptureUIMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CameraCaptureUIPhotoCaptureSettings(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CameraCaptureUIPhotoCaptureSettings,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CameraCaptureUIPhotoCaptureSettings {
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
            CameraCaptureUIPhotoCaptureSettings,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn AllowCropping(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowCropping)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowCropping(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowCropping)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CroppedAspectRatio(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Size> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CroppedAspectRatio)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCroppedAspectRatio(
        &self,
        value: super::super::super::super::Windows::Foundation::Size,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCroppedAspectRatio)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CroppedSizeInPixels(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Size> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CroppedSizeInPixels)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCroppedSizeInPixels(
        &self,
        value: super::super::super::super::Windows::Foundation::Size,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCroppedSizeInPixels)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Format(&self) -> windows_core::Result<CameraCaptureUIPhotoFormat> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Format)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetFormat(&self, value: CameraCaptureUIPhotoFormat) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetFormat)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MaxResolution(&self) -> windows_core::Result<CameraCaptureUIMaxPhotoResolution> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxResolution)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMaxResolution(
        &self,
        value: CameraCaptureUIMaxPhotoResolution,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMaxResolution)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CameraCaptureUIPhotoCaptureSettings {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICameraCaptureUIPhotoCaptureSettings>();
}
unsafe impl windows_core::Interface for CameraCaptureUIPhotoCaptureSettings {
    type Vtable = <ICameraCaptureUIPhotoCaptureSettings as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICameraCaptureUIPhotoCaptureSettings as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CameraCaptureUIPhotoCaptureSettings {
    const NAME: &'static str =
        "Microsoft.Windows.Media.Capture.CameraCaptureUIPhotoCaptureSettings";
}
unsafe impl Send for CameraCaptureUIPhotoCaptureSettings {}
unsafe impl Sync for CameraCaptureUIPhotoCaptureSettings {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CameraCaptureUIPhotoFormat(pub i32);
impl CameraCaptureUIPhotoFormat {
    pub const Jpeg: Self = Self(0);
    pub const Png: Self = Self(1);
    pub const JpegXR: Self = Self(2);
}
impl windows_core::imp::TypeKind for CameraCaptureUIPhotoFormat {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CameraCaptureUIPhotoFormat {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Media.Capture.CameraCaptureUIPhotoFormat;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Media.Capture.CameraCaptureUIPhotoFormat",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CameraCaptureUIVideoCaptureSettings(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CameraCaptureUIVideoCaptureSettings,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CameraCaptureUIVideoCaptureSettings {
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
            CameraCaptureUIVideoCaptureSettings,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn AllowTrimming(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowTrimming)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowTrimming(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowTrimming)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Format(&self) -> windows_core::Result<CameraCaptureUIVideoFormat> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Format)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetFormat(&self, value: CameraCaptureUIVideoFormat) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetFormat)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MaxDurationInSeconds(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxDurationInSeconds)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMaxDurationInSeconds(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMaxDurationInSeconds)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MaxResolution(&self) -> windows_core::Result<CameraCaptureUIMaxVideoResolution> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxResolution)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMaxResolution(
        &self,
        value: CameraCaptureUIMaxVideoResolution,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMaxResolution)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CameraCaptureUIVideoCaptureSettings {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICameraCaptureUIVideoCaptureSettings>();
}
unsafe impl windows_core::Interface for CameraCaptureUIVideoCaptureSettings {
    type Vtable = <ICameraCaptureUIVideoCaptureSettings as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICameraCaptureUIVideoCaptureSettings as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CameraCaptureUIVideoCaptureSettings {
    const NAME: &'static str =
        "Microsoft.Windows.Media.Capture.CameraCaptureUIVideoCaptureSettings";
}
unsafe impl Send for CameraCaptureUIVideoCaptureSettings {}
unsafe impl Sync for CameraCaptureUIVideoCaptureSettings {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CameraCaptureUIVideoFormat(pub i32);
impl CameraCaptureUIVideoFormat {
    pub const Mp4: Self = Self(0);
    pub const Wmv: Self = Self(1);
}
impl windows_core::imp::TypeKind for CameraCaptureUIVideoFormat {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CameraCaptureUIVideoFormat {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Media.Capture.CameraCaptureUIVideoFormat;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Media.Capture.CameraCaptureUIVideoFormat",
    );
}
windows_core::imp::define_winrt_interface!(
    ICameraCaptureUI,
    ICameraCaptureUI_Vtbl,
    0xc001d024_c617_5742_9ae1_8fd31be07f6c,
    b"Microsoft.Windows.Media.Capture.ICameraCaptureUI"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICameraCaptureUI_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PhotoSettings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub VideoSettings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub CaptureFileAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CameraCaptureUIMode,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    CaptureFileAsync: usize,
}
windows_core::imp::define_winrt_interface!(
    ICameraCaptureUIFactory,
    ICameraCaptureUIFactory_Vtbl,
    0x2b49623d_5f22_5fee_991f_14f24592a3c2,
    b"Microsoft.Windows.Media.Capture.ICameraCaptureUIFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICameraCaptureUIFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI")]
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::UI::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    CreateInstance: usize,
}
windows_core::imp::define_winrt_interface!(
    ICameraCaptureUIPhotoCaptureSettings,
    ICameraCaptureUIPhotoCaptureSettings_Vtbl,
    0x19fe2155_d018_53fc_bbdc_5781a94687a0,
    b"Microsoft.Windows.Media.Capture.ICameraCaptureUIPhotoCaptureSettings"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICameraCaptureUIPhotoCaptureSettings_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AllowCropping:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowCropping:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub CroppedAspectRatio: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Size,
    ) -> windows_core::HRESULT,
    pub SetCroppedAspectRatio: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Size,
    ) -> windows_core::HRESULT,
    pub CroppedSizeInPixels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Size,
    ) -> windows_core::HRESULT,
    pub SetCroppedSizeInPixels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Size,
    ) -> windows_core::HRESULT,
    pub Format: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CameraCaptureUIPhotoFormat,
    ) -> windows_core::HRESULT,
    pub SetFormat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CameraCaptureUIPhotoFormat,
    ) -> windows_core::HRESULT,
    pub MaxResolution: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CameraCaptureUIMaxPhotoResolution,
    ) -> windows_core::HRESULT,
    pub SetMaxResolution: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CameraCaptureUIMaxPhotoResolution,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICameraCaptureUIVideoCaptureSettings,
    ICameraCaptureUIVideoCaptureSettings_Vtbl,
    0x47dd74f6_83b7_5123_bbdf_d757201d1ee8,
    b"Microsoft.Windows.Media.Capture.ICameraCaptureUIVideoCaptureSettings"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICameraCaptureUIVideoCaptureSettings_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AllowTrimming:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowTrimming:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Format: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CameraCaptureUIVideoFormat,
    ) -> windows_core::HRESULT,
    pub SetFormat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CameraCaptureUIVideoFormat,
    ) -> windows_core::HRESULT,
    pub MaxDurationInSeconds:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetMaxDurationInSeconds:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub MaxResolution: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CameraCaptureUIMaxVideoResolution,
    ) -> windows_core::HRESULT,
    pub SetMaxResolution: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CameraCaptureUIMaxVideoResolution,
    ) -> windows_core::HRESULT,
}
