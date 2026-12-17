windows_core::imp::define_winrt_interface!(
    IThemeSettings,
    IThemeSettings_Vtbl,
    0x2228ee7e_6d15_563c_8f3c_e8783ba13846,
    b"Microsoft.UI.System.IThemeSettings"
);
#[repr(C)]
#[doc(hidden)]
pub struct IThemeSettings_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Changed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub HighContrast:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub HighContrastScheme: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IThemeSettingsStatics,
    IThemeSettingsStatics_Vtbl,
    0x1586907d_30db_5f97_8fa1_8940c75dccc0,
    b"Microsoft.UI.System.IThemeSettingsStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IThemeSettingsStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateForWindowId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::WindowId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ThemeSettings(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ThemeSettings,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ThemeSettings {
    pub fn Changed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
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
            let token__ = (windows_core::Interface::vtable(self).Changed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveChanged,
            ))
        }
    }
    pub fn HighContrast(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HighContrast)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn HighContrastScheme(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HighContrastScheme)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn CreateForWindowId(windowid: super::WindowId) -> windows_core::Result<Self> {
        Self::IThemeSettingsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForWindowId)(
                windows_core::Interface::as_raw(this),
                windowid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IThemeSettingsStatics<R, F: FnOnce(&IThemeSettingsStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ThemeSettings, IThemeSettingsStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ThemeSettings {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IThemeSettings>();
}
unsafe impl windows_core::Interface for ThemeSettings {
    type Vtable = <IThemeSettings as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IThemeSettings as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ThemeSettings {
    const NAME: &'static str = "Microsoft.UI.System.ThemeSettings";
}
unsafe impl Send for ThemeSettings {}
unsafe impl Sync for ThemeSettings {}
