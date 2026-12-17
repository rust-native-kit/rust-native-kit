#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustomXamlResourceLoader(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CustomXamlResourceLoader,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CustomXamlResourceLoader {
    pub fn new() -> windows_core::Result<Self> {
        Self::ICustomXamlResourceLoaderFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::ptr::null_mut(),
                &mut None::<windows_core::IInspectable> as *mut _ as _,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn compose<T>(compose: T) -> windows_core::Result<Self>
    where
        T: windows_core::Compose,
    {
        Self::ICustomXamlResourceLoaderFactory(|this| unsafe {
            let (derived__, base__) = windows_core::Compose::compose(compose);
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(&derived__),
                base__ as *mut _ as _,
                &mut result__,
            )
            .ok()?;
            let _ = &derived__;
            windows_core::imp::from_abi(result__)
        })
    }
    pub fn GetResource(
        &self,
        resourceid: &windows_core::HSTRING,
        objecttype: &windows_core::HSTRING,
        propertyname: &windows_core::HSTRING,
        propertytype: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_core::IInspectable> {
        let this = &windows_core::Interface::cast::<ICustomXamlResourceLoaderOverrides>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetResource)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(resourceid),
                core::mem::transmute_copy(objecttype),
                core::mem::transmute_copy(propertyname),
                core::mem::transmute_copy(propertytype),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Current() -> windows_core::Result<Self> {
        Self::ICustomXamlResourceLoaderStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Current)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn SetCurrent<P0>(value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<Self>,
    {
        Self::ICustomXamlResourceLoaderStatics(|this| unsafe {
            (windows_core::Interface::vtable(this).SetCurrent)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        })
    }
    fn ICustomXamlResourceLoaderFactory<
        R,
        F: FnOnce(&ICustomXamlResourceLoaderFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CustomXamlResourceLoader,
            ICustomXamlResourceLoaderFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICustomXamlResourceLoaderStatics<
        R,
        F: FnOnce(&ICustomXamlResourceLoaderStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CustomXamlResourceLoader,
            ICustomXamlResourceLoaderStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CustomXamlResourceLoader {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICustomXamlResourceLoader>();
}
unsafe impl windows_core::Interface for CustomXamlResourceLoader {
    type Vtable = <ICustomXamlResourceLoader as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICustomXamlResourceLoader as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CustomXamlResourceLoader {
    const NAME: &'static str = "Microsoft.UI.Xaml.Resources.CustomXamlResourceLoader";
}
unsafe impl Send for CustomXamlResourceLoader {}
unsafe impl Sync for CustomXamlResourceLoader {}
windows_core::imp::define_winrt_interface!(
    ICustomXamlResourceLoader,
    ICustomXamlResourceLoader_Vtbl,
    0x2832c2e5_2ace_5993_a173_3c9c3b992b2e,
    b"Microsoft.UI.Xaml.Resources.ICustomXamlResourceLoader"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICustomXamlResourceLoader_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICustomXamlResourceLoaderFactory,
    ICustomXamlResourceLoaderFactory_Vtbl,
    0x174d49a6_e1e2_5f7b_a618_a8a953d1b5a0,
    b"Microsoft.UI.Xaml.Resources.ICustomXamlResourceLoaderFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICustomXamlResourceLoaderFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICustomXamlResourceLoaderOverrides,
    ICustomXamlResourceLoaderOverrides_Vtbl,
    0x84bb504c_6730_586a_bd04_9198264b2dc7,
    b"Microsoft.UI.Xaml.Resources.ICustomXamlResourceLoaderOverrides"
);
impl windows_core::RuntimeName for ICustomXamlResourceLoaderOverrides {
    const NAME: &'static str = "Microsoft.UI.Xaml.Resources.ICustomXamlResourceLoaderOverrides";
}
pub trait ICustomXamlResourceLoaderOverrides_Impl: windows_core::IUnknownImpl {
    fn GetResource(
        &self,
        resourceId: &windows_core::HSTRING,
        objectType: &windows_core::HSTRING,
        propertyName: &windows_core::HSTRING,
        propertyType: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_core::IInspectable>;
}
impl ICustomXamlResourceLoaderOverrides_Vtbl {
    pub const fn new<Identity: ICustomXamlResourceLoaderOverrides_Impl, const OFFSET: isize>()
    -> Self {
        unsafe extern "system" fn GetResource<
            Identity: ICustomXamlResourceLoaderOverrides_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            resourceid: *mut core::ffi::c_void,
            objecttype: *mut core::ffi::c_void,
            propertyname: *mut core::ffi::c_void,
            propertytype: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICustomXamlResourceLoaderOverrides_Impl::GetResource(
                    this,
                    &*(&raw const resourceid).cast(),
                    &*(&raw const objecttype).cast(),
                    &*(&raw const propertyname).cast(),
                    &*(&raw const propertytype).cast(),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            GetResource: GetResource::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICustomXamlResourceLoaderOverrides as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct ICustomXamlResourceLoaderOverrides_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetResource: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICustomXamlResourceLoaderStatics,
    ICustomXamlResourceLoaderStatics_Vtbl,
    0xe08a5a92_b1a2_539a_9d4a_7994e4468cd7,
    b"Microsoft.UI.Xaml.Resources.ICustomXamlResourceLoaderStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICustomXamlResourceLoaderStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Current: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCurrent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
