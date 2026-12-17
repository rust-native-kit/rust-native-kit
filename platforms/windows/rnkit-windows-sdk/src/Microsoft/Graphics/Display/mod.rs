#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisplayAdvancedColorInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DisplayAdvancedColorInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl DisplayAdvancedColorInfo {
    pub fn CurrentAdvancedColorKind(&self) -> windows_core::Result<DisplayAdvancedColorKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CurrentAdvancedColorKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RedPrimary(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RedPrimary)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GreenPrimary(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GreenPrimary)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn BluePrimary(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BluePrimary)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn WhitePoint(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WhitePoint)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MaxLuminanceInNits(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxLuminanceInNits)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MinLuminanceInNits(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MinLuminanceInNits)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MaxAverageFullFrameLuminanceInNits(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxAverageFullFrameLuminanceInNits)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SdrWhiteLevelInNits(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SdrWhiteLevelInNits)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsHdrMetadataFormatCurrentlySupported(
        &self,
        format: DisplayHdrMetadataFormat,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsHdrMetadataFormatCurrentlySupported)(
                windows_core::Interface::as_raw(self),
                format,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsAdvancedColorKindAvailable(
        &self,
        kind: DisplayAdvancedColorKind,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsAdvancedColorKindAvailable)(
                windows_core::Interface::as_raw(self),
                kind,
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for DisplayAdvancedColorInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDisplayAdvancedColorInfo>();
}
unsafe impl windows_core::Interface for DisplayAdvancedColorInfo {
    type Vtable = <IDisplayAdvancedColorInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDisplayAdvancedColorInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DisplayAdvancedColorInfo {
    const NAME: &'static str = "Microsoft.Graphics.Display.DisplayAdvancedColorInfo";
}
unsafe impl Send for DisplayAdvancedColorInfo {}
unsafe impl Sync for DisplayAdvancedColorInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DisplayAdvancedColorKind(pub i32);
impl DisplayAdvancedColorKind {
    pub const StandardDynamicRange: Self = Self(0);
    pub const WideColorGamut: Self = Self(1);
    pub const HighDynamicRange: Self = Self(2);
}
impl windows_core::imp::TypeKind for DisplayAdvancedColorKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DisplayAdvancedColorKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Graphics.Display.DisplayAdvancedColorKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Graphics.Display.DisplayAdvancedColorKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DisplayHdrMetadataFormat(pub i32);
impl DisplayHdrMetadataFormat {
    pub const Hdr10: Self = Self(0);
    pub const Hdr10Plus: Self = Self(1);
}
impl windows_core::imp::TypeKind for DisplayHdrMetadataFormat {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for DisplayHdrMetadataFormat {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Graphics.Display.DisplayHdrMetadataFormat;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Graphics.Display.DisplayHdrMetadataFormat",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisplayInformation(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    DisplayInformation,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    DisplayInformation,
    super::super::super::Windows::Foundation::IClosable
);
impl DisplayInformation {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "UI_Dispatching")]
    pub fn DispatcherQueue(
        &self,
    ) -> windows_core::Result<super::super::UI::Dispatching::DispatcherQueue> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DispatcherQueue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsStereoEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsStereoEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsStereoEnabledChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).IsStereoEnabledChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveIsStereoEnabledChanged,
            ))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn GetColorProfileAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<
            super::super::super::Windows::Storage::Streams::IRandomAccessStream,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetColorProfileAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn GetColorProfile(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Storage::Streams::IRandomAccessStream>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetColorProfile)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ColorProfileChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ColorProfileChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveColorProfileChanged,
            ))
        }
    }
    pub fn GetAdvancedColorInfo(&self) -> windows_core::Result<DisplayAdvancedColorInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetAdvancedColorInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AdvancedColorInfoChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).AdvancedColorInfoChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveAdvancedColorInfoChanged,
            ))
        }
    }
    pub fn Destroyed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Destroyed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDestroyed,
            ))
        }
    }
    #[cfg(feature = "UI")]
    pub fn CreateForWindowId(windowid: super::super::UI::WindowId) -> windows_core::Result<Self> {
        Self::IDisplayInformationStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForWindowId)(
                windows_core::Interface::as_raw(this),
                windowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI")]
    pub fn CreateForDisplayId(
        displayid: super::super::UI::DisplayId,
    ) -> windows_core::Result<Self> {
        Self::IDisplayInformationStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForDisplayId)(
                windows_core::Interface::as_raw(this),
                displayid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI")]
    fn IDisplayInformationStatics<
        R,
        F: FnOnce(&IDisplayInformationStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            DisplayInformation,
            IDisplayInformationStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for DisplayInformation {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IDisplayInformation>();
}
unsafe impl windows_core::Interface for DisplayInformation {
    type Vtable = <IDisplayInformation as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IDisplayInformation as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for DisplayInformation {
    const NAME: &'static str = "Microsoft.Graphics.Display.DisplayInformation";
}
unsafe impl Send for DisplayInformation {}
unsafe impl Sync for DisplayInformation {}
windows_core::imp::define_winrt_interface!(
    IDisplayAdvancedColorInfo,
    IDisplayAdvancedColorInfo_Vtbl,
    0xb44f0f47_7065_5175_ba3e_714489c85a3e,
    b"Microsoft.Graphics.Display.IDisplayAdvancedColorInfo"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDisplayAdvancedColorInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CurrentAdvancedColorKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut DisplayAdvancedColorKind,
    ) -> windows_core::HRESULT,
    pub RedPrimary: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub GreenPrimary: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub BluePrimary: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub WhitePoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub MaxLuminanceInNits:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub MinLuminanceInNits:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub MaxAverageFullFrameLuminanceInNits:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SdrWhiteLevelInNits:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub IsHdrMetadataFormatCurrentlySupported: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DisplayHdrMetadataFormat,
        *mut bool,
    )
        -> windows_core::HRESULT,
    pub IsAdvancedColorKindAvailable: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        DisplayAdvancedColorKind,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDisplayInformation,
    IDisplayInformation_Vtbl,
    0xf0d58d4f_84ce_5b27_b222_4f8f7dc0aaeb,
    b"Microsoft.Graphics.Display.IDisplayInformation"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDisplayInformation_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI_Dispatching")]
    pub DispatcherQueue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Dispatching"))]
    DispatcherQueue: usize,
    pub IsStereoEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsStereoEnabledChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveIsStereoEnabledChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub GetColorProfileAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    GetColorProfileAsync: usize,
    #[cfg(feature = "Storage_Streams")]
    pub GetColorProfile: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    GetColorProfile: usize,
    pub ColorProfileChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveColorProfileChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GetAdvancedColorInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AdvancedColorInfoChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveAdvancedColorInfoChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Destroyed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDestroyed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDisplayInformationStatics,
    IDisplayInformationStatics_Vtbl,
    0x2de85048_37fa_56c0_ac30_47e2044d7ea8,
    b"Microsoft.Graphics.Display.IDisplayInformationStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IDisplayInformationStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI")]
    pub CreateForWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::UI::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    CreateForWindowId: usize,
    #[cfg(feature = "UI")]
    pub CreateForDisplayId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::UI::DisplayId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    CreateForDisplayId: usize,
}
