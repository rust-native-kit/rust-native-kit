windows_core::imp::define_winrt_interface!(
    IKnownResourceQualifierNameStatics,
    IKnownResourceQualifierNameStatics_Vtbl,
    0xdd6cdedc_559b_50c8_ac53_82fe21f915f3,
    b"Microsoft.Windows.ApplicationModel.Resources.IKnownResourceQualifierNameStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IKnownResourceQualifierNameStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Contrast: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Custom: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeviceFamily: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub HomeRegion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Language: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LayoutDirection: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Scale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TargetSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Theme: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceCandidate,
    IResourceCandidate_Vtbl,
    0x6c54bc0c_ef1e_57b8_b478_34fece737356,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceCandidate"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceCandidate_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ValueAsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ValueAsBytes: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut u8,
    ) -> windows_core::HRESULT,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ResourceCandidateKind,
    ) -> windows_core::HRESULT,
    pub QualifierValues: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceCandidateFactory,
    IResourceCandidateFactory_Vtbl,
    0xbb2b30f8_c19b_5f43_88d9_69ad728a32f4,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceCandidateFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceCandidateFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ResourceCandidateKind,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateInstance2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const u8,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceContext,
    IResourceContext_Vtbl,
    0x96fb48dc_f77d_55ff_af12_34861e3d4939,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceContext"
);
windows_core::imp::interface_hierarchy!(
    IResourceContext,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IResourceContext {
    pub fn QualifierValues(
        &self,
    ) -> windows_core::Result<windows_collections::IMap<windows_core::HSTRING, windows_core::HSTRING>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).QualifierValues)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IResourceContext {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.Resources.IResourceContext";
}
pub trait IResourceContext_Impl: windows_core::IUnknownImpl {
    fn QualifierValues(
        &self,
    ) -> windows_core::Result<windows_collections::IMap<windows_core::HSTRING, windows_core::HSTRING>>;
}
impl IResourceContext_Vtbl {
    pub const fn new<Identity: IResourceContext_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn QualifierValues<
            Identity: IResourceContext_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IResourceContext_Impl::QualifierValues(this) {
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
            QualifierValues: QualifierValues::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IResourceContext as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IResourceContext_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub QualifierValues: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceContext2,
    IResourceContext2_Vtbl,
    0x7a3b1158_798c_5949_969d_03510b9ce6ca,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceContext2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceContext2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IResourceLoader,
    IResourceLoader_Vtbl,
    0xbc3f76bf_da46_54cd_8715_8b8aaf16eaac,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceLoader"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceLoader_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetStringForUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceLoaderFactory,
    IResourceLoaderFactory_Vtbl,
    0x871f83aa_fb34_50d6_b9b9_2c35f3ffc004,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceLoaderFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceLoaderFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateInstance2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceLoaderStatics,
    IResourceLoaderStatics_Vtbl,
    0xec9c894a_1466_5f2f_8eee_a70cbd2b51bb,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceLoaderStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceLoaderStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetDefaultResourceFilePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceManager,
    IResourceManager_Vtbl,
    0xac2291ef_81be_5c99_a0ae_bcee0180b8a8,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceManager"
);
windows_core::imp::interface_hierarchy!(
    IResourceManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IResourceManager {
    pub fn MainResourceMap(&self) -> windows_core::Result<ResourceMap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MainResourceMap)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateResourceContext(&self) -> windows_core::Result<ResourceContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateResourceContext)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ResourceNotFound<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<ResourceManager>, windows_core::Ref<ResourceNotFoundEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            ResourceManager,
            ResourceNotFoundEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ResourceNotFound)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveResourceNotFound,
            ))
        }
    }
}
impl windows_core::RuntimeName for IResourceManager {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.Resources.IResourceManager";
}
pub trait IResourceManager_Impl: windows_core::IUnknownImpl {
    fn MainResourceMap(&self) -> windows_core::Result<ResourceMap>;
    fn CreateResourceContext(&self) -> windows_core::Result<ResourceContext>;
    fn ResourceNotFound(
        &self,
        handler: windows_core::Ref<
            super::super::super::super::Windows::Foundation::TypedEventHandler<
                ResourceManager,
                ResourceNotFoundEventArgs,
            >,
        >,
    ) -> windows_core::Result<i64>;
    fn RemoveResourceNotFound(&self, token: i64) -> windows_core::Result<()>;
}
impl IResourceManager_Vtbl {
    pub const fn new<Identity: IResourceManager_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn MainResourceMap<
            Identity: IResourceManager_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IResourceManager_Impl::MainResourceMap(this) {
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
        unsafe extern "system" fn CreateResourceContext<
            Identity: IResourceManager_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IResourceManager_Impl::CreateResourceContext(this) {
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
        unsafe extern "system" fn ResourceNotFound<
            Identity: IResourceManager_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IResourceManager_Impl::ResourceNotFound(
                    this,
                    core::mem::transmute_copy(&handler),
                ) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn RemoveResourceNotFound<
            Identity: IResourceManager_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IResourceManager_Impl::RemoveResourceNotFound(this, token).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            MainResourceMap: MainResourceMap::<Identity, OFFSET>,
            CreateResourceContext: CreateResourceContext::<Identity, OFFSET>,
            ResourceNotFound: ResourceNotFound::<Identity, OFFSET>,
            RemoveResourceNotFound: RemoveResourceNotFound::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IResourceManager as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct IResourceManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub MainResourceMap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateResourceContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResourceNotFound: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveResourceNotFound:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceManager2,
    IResourceManager2_Vtbl,
    0x7ec10160_a154_5c42_8268_30e306b1f585,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceManager2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceManager2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IResourceManagerFactory,
    IResourceManagerFactory_Vtbl,
    0xd6acf18f_458a_535b_a5c4_ac2dc4e49099,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceManagerFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceManagerFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceMap,
    IResourceMap_Vtbl,
    0x4abbd9bc_df4e_5c7b_812c_7e7bb0c22377,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceMap"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceMap_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ResourceCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub GetSubtree: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryGetSubtree: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetValue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetValueWithContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetValueByIndex: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetValueByIndexWithContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryGetValue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryGetValueWithContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IResourceNotFoundEventArgs,
    IResourceNotFoundEventArgs_Vtbl,
    0x64abb08b_e77d_5b26_830f_15941e0e8200,
    b"Microsoft.Windows.ApplicationModel.Resources.IResourceNotFoundEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct IResourceNotFoundEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Context: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetResolvedCandidate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
pub struct KnownResourceQualifierName;
impl KnownResourceQualifierName {
    pub fn Contrast() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Contrast)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn Custom() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Custom)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn DeviceFamily() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DeviceFamily)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn HomeRegion() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HomeRegion)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn Language() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Language)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn LayoutDirection() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).LayoutDirection)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn Scale() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Scale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn TargetSize() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TargetSize)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn Theme() -> windows_core::Result<windows_core::HSTRING> {
        Self::IKnownResourceQualifierNameStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Theme)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    fn IKnownResourceQualifierNameStatics<
        R,
        F: FnOnce(&IKnownResourceQualifierNameStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            KnownResourceQualifierName,
            IKnownResourceQualifierNameStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for KnownResourceQualifierName {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.Resources.KnownResourceQualifierName";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceCandidate(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ResourceCandidate,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ResourceCandidate {
    pub fn ValueAsString(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ValueAsString)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ValueAsBytes(&self) -> windows_core::Result<windows_core::Array<u8>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).ValueAsBytes)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<u8>::from_raw_parts(result__.cast(), result_size__))
        }
    }
    pub fn Kind(&self) -> windows_core::Result<ResourceCandidateKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn QualifierValues(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMapView<windows_core::HSTRING, windows_core::HSTRING>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).QualifierValues)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateInstance(
        kind: ResourceCandidateKind,
        data: &windows_core::HSTRING,
    ) -> windows_core::Result<Self> {
        Self::IResourceCandidateFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                kind,
                core::mem::transmute_copy(data),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateInstance2(data: &[u8]) -> windows_core::Result<Self> {
        Self::IResourceCandidateFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance2)(
                windows_core::Interface::as_raw(this),
                data.len().try_into().unwrap(),
                data.as_ptr(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IResourceCandidateFactory<
        R,
        F: FnOnce(&IResourceCandidateFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ResourceCandidate,
            IResourceCandidateFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ResourceCandidate {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IResourceCandidate>();
}
unsafe impl windows_core::Interface for ResourceCandidate {
    type Vtable = <IResourceCandidate as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IResourceCandidate as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ResourceCandidate {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.Resources.ResourceCandidate";
}
unsafe impl Send for ResourceCandidate {}
unsafe impl Sync for ResourceCandidate {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ResourceCandidateKind(pub i32);
impl ResourceCandidateKind {
    pub const Unknown: Self = Self(0);
    pub const String: Self = Self(1);
    pub const FilePath: Self = Self(2);
    pub const EmbeddedData: Self = Self(3);
}
impl windows_core::imp::TypeKind for ResourceCandidateKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ResourceCandidateKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.ApplicationModel.Resources.ResourceCandidateKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.ApplicationModel.Resources.ResourceCandidateKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceContext(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ResourceContext,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IResourceContext
);
impl ResourceContext {
    pub fn QualifierValues(
        &self,
    ) -> windows_core::Result<windows_collections::IMap<windows_core::HSTRING, windows_core::HSTRING>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).QualifierValues)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for ResourceContext {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IResourceContext>();
}
unsafe impl windows_core::Interface for ResourceContext {
    type Vtable = <IResourceContext as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IResourceContext as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ResourceContext {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.Resources.ResourceContext";
}
unsafe impl Send for ResourceContext {}
unsafe impl Sync for ResourceContext {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceLoader(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ResourceLoader,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ResourceLoader {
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
            ResourceLoader,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn GetString(
        &self,
        resourceid: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetString)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(resourceid),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn GetStringForUri<P0>(
        &self,
        resourceuri: P0,
    ) -> windows_core::Result<windows_core::HSTRING>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetStringForUri)(
                windows_core::Interface::as_raw(self),
                resourceuri.param().abi(),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn CreateInstance(filename: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::IResourceLoaderFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(filename),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateInstance2(
        filename: &windows_core::HSTRING,
        resourcemap: &windows_core::HSTRING,
    ) -> windows_core::Result<Self> {
        Self::IResourceLoaderFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(filename),
                core::mem::transmute_copy(resourcemap),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetDefaultResourceFilePath() -> windows_core::Result<windows_core::HSTRING> {
        Self::IResourceLoaderStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetDefaultResourceFilePath)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    fn IResourceLoaderFactory<R, F: FnOnce(&IResourceLoaderFactory) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ResourceLoader, IResourceLoaderFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IResourceLoaderStatics<R, F: FnOnce(&IResourceLoaderStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ResourceLoader, IResourceLoaderStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ResourceLoader {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IResourceLoader>();
}
unsafe impl windows_core::Interface for ResourceLoader {
    type Vtable = <IResourceLoader as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IResourceLoader as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ResourceLoader {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.Resources.ResourceLoader";
}
unsafe impl Send for ResourceLoader {}
unsafe impl Sync for ResourceLoader {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ResourceManager,
    windows_core::IUnknown,
    windows_core::IInspectable,
    IResourceManager
);
impl ResourceManager {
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
            ResourceManager,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn MainResourceMap(&self) -> windows_core::Result<ResourceMap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MainResourceMap)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateResourceContext(&self) -> windows_core::Result<ResourceContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateResourceContext)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ResourceNotFound<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<ResourceNotFoundEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            ResourceNotFoundEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ResourceNotFound)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveResourceNotFound,
            ))
        }
    }
    pub fn CreateInstance(filename: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::IResourceManagerFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(filename),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IResourceManagerFactory<
        R,
        F: FnOnce(&IResourceManagerFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ResourceManager, IResourceManagerFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ResourceManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IResourceManager>();
}
unsafe impl windows_core::Interface for ResourceManager {
    type Vtable = <IResourceManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IResourceManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ResourceManager {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.Resources.ResourceManager";
}
unsafe impl Send for ResourceManager {}
unsafe impl Sync for ResourceManager {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceMap(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ResourceMap,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ResourceMap {
    pub fn ResourceCount(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResourceCount)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetSubtree(&self, reference: &windows_core::HSTRING) -> windows_core::Result<Self> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetSubtree)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(reference),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn TryGetSubtree(&self, reference: &windows_core::HSTRING) -> windows_core::Result<Self> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryGetSubtree)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(reference),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetValue(
        &self,
        resource: &windows_core::HSTRING,
    ) -> windows_core::Result<ResourceCandidate> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetValue)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(resource),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetValueWithContext<P1>(
        &self,
        resource: &windows_core::HSTRING,
        context: P1,
    ) -> windows_core::Result<ResourceCandidate>
    where
        P1: windows_core::Param<ResourceContext>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetValueWithContext)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(resource),
                context.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetValueByIndex(
        &self,
        index: u32,
    ) -> windows_core::Result<
        windows_collections::IKeyValuePair<windows_core::HSTRING, ResourceCandidate>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetValueByIndex)(
                windows_core::Interface::as_raw(self),
                index,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetValueByIndexWithContext<P1>(
        &self,
        index: u32,
        context: P1,
    ) -> windows_core::Result<
        windows_collections::IKeyValuePair<windows_core::HSTRING, ResourceCandidate>,
    >
    where
        P1: windows_core::Param<ResourceContext>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetValueByIndexWithContext)(
                windows_core::Interface::as_raw(self),
                index,
                context.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn TryGetValue(
        &self,
        resource: &windows_core::HSTRING,
    ) -> windows_core::Result<ResourceCandidate> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryGetValue)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(resource),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn TryGetValueWithContext<P1>(
        &self,
        resource: &windows_core::HSTRING,
        context: P1,
    ) -> windows_core::Result<ResourceCandidate>
    where
        P1: windows_core::Param<ResourceContext>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryGetValueWithContext)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(resource),
                context.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for ResourceMap {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IResourceMap>();
}
unsafe impl windows_core::Interface for ResourceMap {
    type Vtable = <IResourceMap as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IResourceMap as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ResourceMap {
    const NAME: &'static str = "Microsoft.Windows.ApplicationModel.Resources.ResourceMap";
}
unsafe impl Send for ResourceMap {}
unsafe impl Sync for ResourceMap {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceNotFoundEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ResourceNotFoundEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ResourceNotFoundEventArgs {
    pub fn Context(&self) -> windows_core::Result<ResourceContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Context)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Name)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetResolvedCandidate<P0>(&self, candidate: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ResourceCandidate>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetResolvedCandidate)(
                windows_core::Interface::as_raw(self),
                candidate.param().abi(),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for ResourceNotFoundEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IResourceNotFoundEventArgs>();
}
unsafe impl windows_core::Interface for ResourceNotFoundEventArgs {
    type Vtable = <IResourceNotFoundEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IResourceNotFoundEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ResourceNotFoundEventArgs {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.Resources.ResourceNotFoundEventArgs";
}
unsafe impl Send for ResourceNotFoundEventArgs {}
unsafe impl Sync for ResourceNotFoundEventArgs {}
