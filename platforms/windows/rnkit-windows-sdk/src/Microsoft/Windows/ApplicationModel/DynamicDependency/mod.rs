#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddPackageDependencyOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AddPackageDependencyOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AddPackageDependencyOptions {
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
            AddPackageDependencyOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Rank(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Rank)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRank(&self, value: i32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRank)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PrependIfRankCollision(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PrependIfRankCollision)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPrependIfRankCollision(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPrependIfRankCollision)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for AddPackageDependencyOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAddPackageDependencyOptions>();
}
unsafe impl windows_core::Interface for AddPackageDependencyOptions {
    type Vtable = <IAddPackageDependencyOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAddPackageDependencyOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AddPackageDependencyOptions {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.DynamicDependency.AddPackageDependencyOptions";
}
unsafe impl Send for AddPackageDependencyOptions {}
unsafe impl Sync for AddPackageDependencyOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreatePackageDependencyOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CreatePackageDependencyOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CreatePackageDependencyOptions {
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
            CreatePackageDependencyOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Architectures(&self) -> windows_core::Result<PackageDependencyProcessorArchitectures> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Architectures)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetArchitectures(
        &self,
        value: PackageDependencyProcessorArchitectures,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetArchitectures)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn VerifyDependencyResolution(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).VerifyDependencyResolution)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetVerifyDependencyResolution(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetVerifyDependencyResolution)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn LifetimeArtifactKind(
        &self,
    ) -> windows_core::Result<PackageDependencyLifetimeArtifactKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LifetimeArtifactKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetLifetimeArtifactKind(
        &self,
        value: PackageDependencyLifetimeArtifactKind,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLifetimeArtifactKind)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn LifetimeArtifact(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LifetimeArtifact)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetLifetimeArtifact(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLifetimeArtifact)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CreatePackageDependencyOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICreatePackageDependencyOptions>();
}
unsafe impl windows_core::Interface for CreatePackageDependencyOptions {
    type Vtable = <ICreatePackageDependencyOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICreatePackageDependencyOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CreatePackageDependencyOptions {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.DynamicDependency.CreatePackageDependencyOptions";
}
unsafe impl Send for CreatePackageDependencyOptions {}
unsafe impl Sync for CreatePackageDependencyOptions {}
windows_core::imp::define_winrt_interface!(
    IAddPackageDependencyOptions,
    IAddPackageDependencyOptions_Vtbl,
    0x01b801fd_24e3_5e6b_9f1c_805ab410b604,
    b"Microsoft.Windows.ApplicationModel.DynamicDependency.IAddPackageDependencyOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAddPackageDependencyOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Rank: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetRank: unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub PrependIfRankCollision:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetPrependIfRankCollision:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICreatePackageDependencyOptions,
    ICreatePackageDependencyOptions_Vtbl,
    0xcdbb820f_3c69_55dc_a017_b4132574c5d6,
    b"Microsoft.Windows.ApplicationModel.DynamicDependency.ICreatePackageDependencyOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICreatePackageDependencyOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Architectures: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageDependencyProcessorArchitectures,
    ) -> windows_core::HRESULT,
    pub SetArchitectures: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageDependencyProcessorArchitectures,
    ) -> windows_core::HRESULT,
    pub VerifyDependencyResolution:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetVerifyDependencyResolution:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub LifetimeArtifactKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageDependencyLifetimeArtifactKind,
    ) -> windows_core::HRESULT,
    pub SetLifetimeArtifactKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageDependencyLifetimeArtifactKind,
    ) -> windows_core::HRESULT,
    pub LifetimeArtifact: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetLifetimeArtifact: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDependency,
    IPackageDependency_Vtbl,
    0x32ae7b95_e358_5a48_9669_c97d85ad6556,
    b"Microsoft.Windows.ApplicationModel.DynamicDependency.IPackageDependency"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDependency_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Delete: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Add: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Add2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDependencyContext,
    IPackageDependencyContext_Vtbl,
    0x9902c35a_a3f5_5645_af0f_cdf9fca00d5e,
    b"Microsoft.Windows.ApplicationModel.DynamicDependency.IPackageDependencyContext"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDependencyContext_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ContextId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageDependencyContextId,
    ) -> windows_core::HRESULT,
    pub PackageDependencyId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageFullName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Remove: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDependencyContextFactory,
    IPackageDependencyContextFactory_Vtbl,
    0x9914f24f_bebf_516b_adab_5c3e8bf323f8,
    b"Microsoft.Windows.ApplicationModel.DynamicDependency.IPackageDependencyContextFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDependencyContextFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageDependencyContextId,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDependencyRankStatics,
    IPackageDependencyRankStatics_Vtbl,
    0x260583bd_a4ab_53fd_a190_c446bfdb5384,
    b"Microsoft.Windows.ApplicationModel.DynamicDependency.IPackageDependencyRankStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDependencyRankStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Default:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDependencyStatics,
    IPackageDependencyStatics_Vtbl,
    0x17b656e1_1a58_5f3c_84a8_4430f6e749c2,
    b"Microsoft.Windows.ApplicationModel.DynamicDependency.IPackageDependencyStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDependencyStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetFromId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFromIdForSystem: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "ApplicationModel")]
    pub Create: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        super::super::super::super::Windows::ApplicationModel::PackageVersion,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel"))]
    Create: usize,
    #[cfg(feature = "ApplicationModel")]
    pub Create2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        super::super::super::super::Windows::ApplicationModel::PackageVersion,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel"))]
    Create2: usize,
    #[cfg(feature = "ApplicationModel")]
    pub CreateForSystem: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        super::super::super::super::Windows::ApplicationModel::PackageVersion,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "ApplicationModel"))]
    CreateForSystem: usize,
    pub GenerationId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDependencyStatics2,
    IPackageDependencyStatics2_Vtbl,
    0xc7c6e4f3_c0ca_5fdb_bef2_57e6020ffe4e,
    b"Microsoft.Windows.ApplicationModel.DynamicDependency.IPackageDependencyStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDependencyStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PackageGraphRevisionId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageDependency(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageDependency,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageDependency {
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Delete(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Delete)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Add(&self) -> windows_core::Result<PackageDependencyContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Add)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Add2<P0>(&self, options: P0) -> windows_core::Result<PackageDependencyContext>
    where
        P0: windows_core::Param<AddPackageDependencyOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Add2)(
                windows_core::Interface::as_raw(self),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetFromId(id: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::IPackageDependencyStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetFromId)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(id),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetFromIdForSystem(id: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::IPackageDependencyStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetFromIdForSystem)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(id),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "ApplicationModel")]
    pub fn Create(
        packagefamilyname: &windows_core::HSTRING,
        minversion: super::super::super::super::Windows::ApplicationModel::PackageVersion,
    ) -> windows_core::Result<Self> {
        Self::IPackageDependencyStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(packagefamilyname),
                minversion,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "ApplicationModel")]
    pub fn Create2<P2>(
        packagefamilyname: &windows_core::HSTRING,
        minversion: super::super::super::super::Windows::ApplicationModel::PackageVersion,
        options: P2,
    ) -> windows_core::Result<Self>
    where
        P2: windows_core::Param<CreatePackageDependencyOptions>,
    {
        Self::IPackageDependencyStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Create2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(packagefamilyname),
                minversion,
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "ApplicationModel")]
    pub fn CreateForSystem<P2>(
        packagefamilyname: &windows_core::HSTRING,
        minversion: super::super::super::super::Windows::ApplicationModel::PackageVersion,
        options: P2,
    ) -> windows_core::Result<Self>
    where
        P2: windows_core::Param<CreatePackageDependencyOptions>,
    {
        Self::IPackageDependencyStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForSystem)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(packagefamilyname),
                minversion,
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GenerationId() -> windows_core::Result<u32> {
        Self::IPackageDependencyStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerationId)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn PackageGraphRevisionId() -> windows_core::Result<u32> {
        Self::IPackageDependencyStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PackageGraphRevisionId)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IPackageDependencyStatics<
        R,
        F: FnOnce(&IPackageDependencyStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageDependency,
            IPackageDependencyStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IPackageDependencyStatics2<
        R,
        F: FnOnce(&IPackageDependencyStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageDependency,
            IPackageDependencyStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for PackageDependency {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageDependency>();
}
unsafe impl windows_core::Interface for PackageDependency {
    type Vtable = <IPackageDependency as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageDependency as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageDependency {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependency";
}
unsafe impl Send for PackageDependency {}
unsafe impl Sync for PackageDependency {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageDependencyContext(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageDependencyContext,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageDependencyContext {
    pub fn ContextId(&self) -> windows_core::Result<PackageDependencyContextId> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContextId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PackageDependencyId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageDependencyId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PackageFullName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageFullName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Remove(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Remove)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn CreateInstance(contextid: PackageDependencyContextId) -> windows_core::Result<Self> {
        Self::IPackageDependencyContextFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                contextid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IPackageDependencyContextFactory<
        R,
        F: FnOnce(&IPackageDependencyContextFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageDependencyContext,
            IPackageDependencyContextFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for PackageDependencyContext {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageDependencyContext>();
}
unsafe impl windows_core::Interface for PackageDependencyContext {
    type Vtable = <IPackageDependencyContext as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageDependencyContext as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageDependencyContext {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependencyContext";
}
unsafe impl Send for PackageDependencyContext {}
unsafe impl Sync for PackageDependencyContext {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageDependencyContextId {
    pub Id: u64,
}
impl windows_core::imp::TypeKind for PackageDependencyContextId {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDependencyContextId {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependencyContextId;u8)") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependencyContextId",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageDependencyLifetimeArtifactKind(pub i32);
impl PackageDependencyLifetimeArtifactKind {
    pub const Process: Self = Self(0);
    pub const FilePath: Self = Self(1);
    pub const RegistryKey: Self = Self(2);
}
impl windows_core::imp::TypeKind for PackageDependencyLifetimeArtifactKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDependencyLifetimeArtifactKind {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"enum(Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependencyLifetimeArtifactKind;i4)") ;
    const NAME : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependencyLifetimeArtifactKind") ;
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageDependencyProcessorArchitectures(pub u32);
impl PackageDependencyProcessorArchitectures {
    pub const None: Self = Self(0);
    pub const Neutral: Self = Self(1);
    pub const X86: Self = Self(2);
    pub const X64: Self = Self(4);
    pub const Arm: Self = Self(8);
    pub const Arm64: Self = Self(16);
    pub const X86OnArm64: Self = Self(32);
}
impl windows_core::imp::TypeKind for PackageDependencyProcessorArchitectures {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDependencyProcessorArchitectures {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"enum(Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependencyProcessorArchitectures;u4)") ;
    const NAME : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependencyProcessorArchitectures") ;
}
impl PackageDependencyProcessorArchitectures {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for PackageDependencyProcessorArchitectures {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for PackageDependencyProcessorArchitectures {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for PackageDependencyProcessorArchitectures {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for PackageDependencyProcessorArchitectures {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for PackageDependencyProcessorArchitectures {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
pub struct PackageDependencyRank;
impl PackageDependencyRank {
    pub fn Default() -> windows_core::Result<i32> {
        Self::IPackageDependencyRankStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Default)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IPackageDependencyRankStatics<
        R,
        F: FnOnce(&IPackageDependencyRankStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageDependencyRank,
            IPackageDependencyRankStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for PackageDependencyRank {
    const NAME: &'static str =
        "Microsoft.Windows.ApplicationModel.DynamicDependency.PackageDependencyRank";
}
