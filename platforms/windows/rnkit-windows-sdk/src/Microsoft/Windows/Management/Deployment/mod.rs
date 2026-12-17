#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AddPackageOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AddPackageOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AddPackageOptions {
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
            AddPackageOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn TargetVolume(&self) -> windows_core::Result<PackageVolume> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TargetVolume)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetTargetVolume<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PackageVolume>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTargetVolume)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn DependencyPackageUris(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVector<super::super::super::super::Windows::Foundation::Uri>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DependencyPackageUris)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn OptionalPackageFamilyNames(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OptionalPackageFamilyNames)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn OptionalPackageUris(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVector<super::super::super::super::Windows::Foundation::Uri>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OptionalPackageUris)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RelatedPackageUris(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVector<super::super::super::super::Windows::Foundation::Uri>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RelatedPackageUris)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ExternalLocationUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExternalLocationUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetExternalLocationUri<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetExternalLocationUri)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn StubPackageOption(&self) -> windows_core::Result<StubPackageOption> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StubPackageOption)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetStubPackageOption(&self, value: StubPackageOption) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetStubPackageOption)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AllowUnsigned(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowUnsigned)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowUnsigned(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowUnsigned)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DeveloperMode(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeveloperMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDeveloperMode(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDeveloperMode)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ForceAppShutdown(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ForceAppShutdown)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForceAppShutdown(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetForceAppShutdown)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ForceTargetAppShutdown(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ForceTargetAppShutdown)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForceTargetAppShutdown(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetForceTargetAppShutdown)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ForceUpdateFromAnyVersion(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ForceUpdateFromAnyVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForceUpdateFromAnyVersion(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetForceUpdateFromAnyVersion)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InstallAllResources(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstallAllResources)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInstallAllResources(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInstallAllResources)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn RequiredContentGroupOnly(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RequiredContentGroupOnly)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRequiredContentGroupOnly(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRequiredContentGroupOnly)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn RetainFilesOnFailure(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RetainFilesOnFailure)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRetainFilesOnFailure(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRetainFilesOnFailure)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn StageInPlace(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StageInPlace)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetStageInPlace(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetStageInPlace)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DeferRegistrationWhenPackagesAreInUse(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeferRegistrationWhenPackagesAreInUse)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDeferRegistrationWhenPackagesAreInUse(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDeferRegistrationWhenPackagesAreInUse)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsExpectedDigestsSupported(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsExpectedDigestsSupported)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ExpectedDigests(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMap<
            super::super::super::super::Windows::Foundation::Uri,
            windows_core::HSTRING,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExpectedDigests)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsLimitToExistingPackagesSupported(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsLimitToExistingPackagesSupported)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LimitToExistingPackages(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LimitToExistingPackages)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetLimitToExistingPackages(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLimitToExistingPackages)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for AddPackageOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAddPackageOptions>();
}
unsafe impl windows_core::Interface for AddPackageOptions {
    type Vtable = <IAddPackageOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAddPackageOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AddPackageOptions {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.AddPackageOptions";
}
unsafe impl Send for AddPackageOptions {}
unsafe impl Sync for AddPackageOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnsureReadyOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    EnsureReadyOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl EnsureReadyOptions {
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
            EnsureReadyOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn AddPackageOptions(&self) -> windows_core::Result<AddPackageOptions> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AddPackageOptions)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RegisterNewerIfAvailable(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IEnsureReadyOptions2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RegisterNewerIfAvailable)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRegisterNewerIfAvailable(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IEnsureReadyOptions2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetRegisterNewerIfAvailable)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for EnsureReadyOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IEnsureReadyOptions>();
}
unsafe impl windows_core::Interface for EnsureReadyOptions {
    type Vtable = <IEnsureReadyOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IEnsureReadyOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for EnsureReadyOptions {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.EnsureReadyOptions";
}
unsafe impl Send for EnsureReadyOptions {}
unsafe impl Sync for EnsureReadyOptions {}
windows_core::imp::define_winrt_interface!(
    IAddPackageOptions,
    IAddPackageOptions_Vtbl,
    0xe3db7f39_f9d0_5884_bdef_6153b54574a3,
    b"Microsoft.Windows.Management.Deployment.IAddPackageOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAddPackageOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TargetVolume: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTargetVolume: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DependencyPackageUris: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OptionalPackageFamilyNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OptionalPackageUris: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RelatedPackageUris: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExternalLocationUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetExternalLocationUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StubPackageOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut StubPackageOption,
    ) -> windows_core::HRESULT,
    pub SetStubPackageOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        StubPackageOption,
    ) -> windows_core::HRESULT,
    pub AllowUnsigned:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowUnsigned:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub DeveloperMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetDeveloperMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ForceAppShutdown:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForceAppShutdown:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ForceTargetAppShutdown:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForceTargetAppShutdown:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ForceUpdateFromAnyVersion:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForceUpdateFromAnyVersion:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub InstallAllResources:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetInstallAllResources:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub RequiredContentGroupOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetRequiredContentGroupOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub RetainFilesOnFailure:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetRetainFilesOnFailure:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub StageInPlace:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetStageInPlace:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub DeferRegistrationWhenPackagesAreInUse:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetDeferRegistrationWhenPackagesAreInUse:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsExpectedDigestsSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ExpectedDigests: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsLimitToExistingPackagesSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub LimitToExistingPackages:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetLimitToExistingPackages:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IEnsureReadyOptions,
    IEnsureReadyOptions_Vtbl,
    0x20102d03_ec44_5c2b_8fd6_1104dc99755d,
    b"Microsoft.Windows.Management.Deployment.IEnsureReadyOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEnsureReadyOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AddPackageOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IEnsureReadyOptions2,
    IEnsureReadyOptions2_Vtbl,
    0xeefa9259_b13a_50a3_919e_ae116d83c0da,
    b"Microsoft.Windows.Management.Deployment.IEnsureReadyOptions2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEnsureReadyOptions2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RegisterNewerIfAvailable:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetRegisterNewerIfAvailable:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDeploymentManager,
    IPackageDeploymentManager_Vtbl,
    0xf41717d8_5ab2_57ac_83cd_d0c48cc784cd,
    b"Microsoft.Windows.Management.Deployment.IPackageDeploymentManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDeploymentManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPackageReady: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub IsPackageReadyByUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub IsPackageSetReady: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub EnsurePackageReadyAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub EnsurePackageReadyByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub EnsurePackageSetReadyAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AddPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AddPackageByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AddPackageSetAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StagePackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StagePackageByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StagePackageSetAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RegisterPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RegisterPackageByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RegisterPackageSetAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemovePackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemovePackageByFullNameAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemovePackageByFamilyNameAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemovePackageByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemovePackageSetAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResetPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResetPackageByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResetPackageSetAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RepairPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RepairPackageByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RepairPackageSetAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ProvisionPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ProvisionPackageByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ProvisionPackageSetAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeprovisionPackageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeprovisionPackageByUriAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeprovisionPackageSetAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsPackageRegistrationPending: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub IsPackageRegistrationPendingForUser: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDeploymentManager2,
    IPackageDeploymentManager2_Vtbl,
    0x6fc6d0f3_f9dd_5c14_9d3f_077165eddf98,
    b"Microsoft.Windows.Management.Deployment.IPackageDeploymentManager2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDeploymentManager2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPackageReadyOrNewerAvailable: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut PackageReadyOrNewerAvailableStatus,
    ) -> windows_core::HRESULT,
    pub IsPackageReadyOrNewerAvailableByUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut PackageReadyOrNewerAvailableStatus,
    )
        -> windows_core::HRESULT,
    pub IsPackageSetReadyOrNewerAvailable: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut PackageReadyOrNewerAvailableStatus,
    ) -> windows_core::HRESULT,
    pub IsPackageProvisioned: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub IsPackageProvisionedByUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub IsPackageSetProvisioned: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDeploymentManagerStatics,
    IPackageDeploymentManagerStatics_Vtbl,
    0xdbda4ac6_ca28_59b8_9fc6_dbfb5765f1c2,
    b"Microsoft.Windows.Management.Deployment.IPackageDeploymentManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDeploymentManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetDefault: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDeploymentManagerStatics2,
    IPackageDeploymentManagerStatics2_Vtbl,
    0x0ec31486_00b5_5937_8cd4_759260fdc4a2,
    b"Microsoft.Windows.Management.Deployment.IPackageDeploymentManagerStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDeploymentManagerStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPackageDeploymentFeatureSupported: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        PackageDeploymentFeature,
        *mut bool,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageDeploymentResult,
    IPackageDeploymentResult_Vtbl,
    0xd6b99601_18c2_599e_8bd1_40a9310ad263,
    b"Microsoft.Windows.Management.Deployment.IPackageDeploymentResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageDeploymentResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut PackageDeploymentStatus,
    ) -> windows_core::HRESULT,
    pub Error: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
    pub ErrorText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ActivityId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::GUID,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageRuntimeManager,
    IPackageRuntimeManager_Vtbl,
    0x6bf0fd29_6c2a_58d1_af0c_abd2eac45e29,
    b"Microsoft.Windows.Management.Deployment.IPackageRuntimeManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageRuntimeManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AddPackageSet: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Windows_ApplicationModel_DynamicDependency")]
    pub AddPackageSetWithOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_ApplicationModel_DynamicDependency"))]
    AddPackageSetWithOptions: usize,
    pub RemovePackageSet: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageRuntimeManagerStatics,
    IPackageRuntimeManagerStatics_Vtbl,
    0x790947de_01d4_5858_aa69_9c9390fb7d3e,
    b"Microsoft.Windows.Management.Deployment.IPackageRuntimeManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageRuntimeManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetDefault: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageSet,
    IPackageSet_Vtbl,
    0x229fdf93_8529_5f8d_988c_af8a39ad46f7,
    b"Microsoft.Windows.Management.Deployment.IPackageSet"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageSet_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPackageUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Items: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageSetItem,
    IPackageSetItem_Vtbl,
    0x8f254e15_c371_550f_b4e8_3f0bb1ae375f,
    b"Microsoft.Windows.Management.Deployment.IPackageSetItem"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageSetItem_Vtbl where { pub base__ : windows_core::IInspectable_Vtbl , pub Id : unsafe extern "system" fn (* mut core::ffi::c_void , * mut * mut core::ffi::c_void) -> windows_core::HRESULT , pub SetId : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void ,) -> windows_core::HRESULT , pub PackageFamilyName : unsafe extern "system" fn (* mut core::ffi::c_void , * mut * mut core::ffi::c_void) -> windows_core::HRESULT , pub SetPackageFamilyName : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void ,) -> windows_core::HRESULT , # [cfg (feature = "ApplicationModel")] pub MinVersion : unsafe extern "system" fn (* mut core::ffi::c_void , * mut super::super::super::super::Windows::ApplicationModel::PackageVersion) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel"))] MinVersion : usize , # [cfg (feature = "ApplicationModel")] pub SetMinVersion : unsafe extern "system" fn (* mut core::ffi::c_void , super::super::super::super::Windows::ApplicationModel::PackageVersion ,) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel"))] SetMinVersion : usize , # [cfg (feature = "Windows_ApplicationModel_DynamicDependency")] pub ProcessorArchitectureFilter : unsafe extern "system" fn (* mut core::ffi::c_void , * mut super::super::ApplicationModel::DynamicDependency::PackageDependencyProcessorArchitectures) -> windows_core::HRESULT , # [cfg (not (feature = "Windows_ApplicationModel_DynamicDependency"))] ProcessorArchitectureFilter : usize , # [cfg (feature = "Windows_ApplicationModel_DynamicDependency")] pub SetProcessorArchitectureFilter : unsafe extern "system" fn (* mut core::ffi::c_void , super::super::ApplicationModel::DynamicDependency::PackageDependencyProcessorArchitectures ,) -> windows_core::HRESULT , # [cfg (not (feature = "Windows_ApplicationModel_DynamicDependency"))] SetProcessorArchitectureFilter : usize , pub PackageUri : unsafe extern "system" fn (* mut core::ffi::c_void , * mut * mut core::ffi::c_void) -> windows_core::HRESULT , pub SetPackageUri : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void ,) -> windows_core::HRESULT , }
windows_core::imp::define_winrt_interface!(
    IPackageSetItemRuntimeDisposition,
    IPackageSetItemRuntimeDisposition_Vtbl,
    0x7a7f9f70_d416_5f83_a3cd_027bf3d2abfd,
    b"Microsoft.Windows.Management.Deployment.IPackageSetItemRuntimeDisposition"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageSetItemRuntimeDisposition_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PackageSetItemId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageFullName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageDependencyId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Windows_ApplicationModel_DynamicDependency")]
    pub PackageDependencyContextId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::ApplicationModel::DynamicDependency::PackageDependencyContextId,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_ApplicationModel_DynamicDependency"))]
    PackageDependencyContextId: usize,
}
windows_core::imp::define_winrt_interface!(
    IPackageSetRuntimeDisposition,
    IPackageSetRuntimeDisposition_Vtbl,
    0xc13f1088_ea36_5db3_bcdd_e6d59e6c9b71,
    b"Microsoft.Windows.Management.Deployment.IPackageSetRuntimeDisposition"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageSetRuntimeDisposition_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PackageSetId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPackageSetId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageSetItemRuntimeDispositions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageVolume,
    IPackageVolume_Vtbl,
    0x9c9710f4_795a_58b3_93f4_c991c4329c49,
    b"Microsoft.Windows.Management.Deployment.IPackageVolume"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageVolume_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSystemVolume:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub MountPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PackageStorePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SupportsHardLinks:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsFullTrustPackageSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsAppxInstallSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsRepairNeeded:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Repair: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPackageVolumeStatics,
    IPackageVolumeStatics_Vtbl,
    0x4c731835_8bc0_5313_9b56_8a4100eaea01,
    b"Microsoft.Windows.Management.Deployment.IPackageVolumeStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPackageVolumeStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FindPackageVolumes: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FindPackageVolumeByPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FindPackageVolumeByName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IProvisionPackageOptions,
    IProvisionPackageOptions_Vtbl,
    0x415e300f_d1e3_581e_a114_76d277b06136,
    b"Microsoft.Windows.Management.Deployment.IProvisionPackageOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IProvisionPackageOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsOptionalPackageFamilyNamesSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub OptionalPackageFamilyNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsProjectionOrderPackageFamilyNamesSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ProjectionOrderPackageFamilyNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRegisterPackageOptions,
    IRegisterPackageOptions_Vtbl,
    0x83068623_2046_505f_8425_55226c0f84cc,
    b"Microsoft.Windows.Management.Deployment.IRegisterPackageOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IRegisterPackageOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AppDataVolume: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAppDataVolume: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DependencyPackageFamilyNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DependencyPackageUris: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OptionalPackageFamilyNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExternalLocationUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetExternalLocationUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AllowUnsigned:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowUnsigned:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub DeveloperMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetDeveloperMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ForceAppShutdown:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForceAppShutdown:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ForceTargetAppShutdown:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForceTargetAppShutdown:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ForceUpdateFromAnyVersion:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForceUpdateFromAnyVersion:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub InstallAllResources:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetInstallAllResources:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub StageInPlace:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetStageInPlace:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub DeferRegistrationWhenPackagesAreInUse:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetDeferRegistrationWhenPackagesAreInUse:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsExpectedDigestsSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ExpectedDigests: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRemovePackageOptions,
    IRemovePackageOptions_Vtbl,
    0xe7c90595_9a44_5046_8ebf_41ed326b200e,
    b"Microsoft.Windows.Management.Deployment.IRemovePackageOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IRemovePackageOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FailIfNotFound:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetFailIfNotFound:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub PreserveApplicationData:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetPreserveApplicationData:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub PreserveRoamableApplicationData:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetPreserveRoamableApplicationData:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub RemoveForAllUsers:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetRemoveForAllUsers:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStagePackageOptions,
    IStagePackageOptions_Vtbl,
    0x9b6b3203_fd7c_5ead_a9d6_ab2e8566be5e,
    b"Microsoft.Windows.Management.Deployment.IStagePackageOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IStagePackageOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TargetVolume: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTargetVolume: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DependencyPackageUris: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OptionalPackageFamilyNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OptionalPackageUris: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RelatedPackageUris: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExternalLocationUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetExternalLocationUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StubPackageOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut StubPackageOption,
    ) -> windows_core::HRESULT,
    pub SetStubPackageOption: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        StubPackageOption,
    ) -> windows_core::HRESULT,
    pub DeveloperMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetDeveloperMode:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ForceUpdateFromAnyVersion:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetForceUpdateFromAnyVersion:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub InstallAllResources:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetInstallAllResources:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub RequiredContentGroupOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetRequiredContentGroupOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub StageInPlace:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetStageInPlace:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AllowUnsigned:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowUnsigned:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsExpectedDigestsSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ExpectedDigests: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageDeploymentFeature(pub i32);
impl PackageDeploymentFeature {
    pub const PackageUriScheme_ms_uup: Self = Self(1);
    pub const IsPackageReadyOrNewerAvailable: Self = Self(2);
    pub const RemovePackageByUri: Self = Self(3);
    pub const ResetPackage: Self = Self(4);
    pub const RepairPackage: Self = Self(5);
    pub const ProvisionPackage_Framework: Self = Self(6);
}
impl windows_core::imp::TypeKind for PackageDeploymentFeature {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDeploymentFeature {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Management.Deployment.PackageDeploymentFeature;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Management.Deployment.PackageDeploymentFeature",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageDeploymentManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageDeploymentManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageDeploymentManager {
    pub fn IsPackageReady(&self, package: &windows_core::HSTRING) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPackageReady)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageReadyByUri<P0>(&self, packageuri: P0) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPackageReadyByUri)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageSetReady<P0>(&self, packageset: P0) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<PackageSet>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPackageSetReady)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn EnsurePackageReadyAsync<P1>(
        &self,
        package: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P1: windows_core::Param<EnsureReadyOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnsurePackageReadyAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn EnsurePackageReadyByUriAsync<P0, P1>(
        &self,
        packageuri: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<EnsureReadyOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnsurePackageReadyByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn EnsurePackageSetReadyAsync<P0, P1>(
        &self,
        packageset: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
        P1: windows_core::Param<EnsureReadyOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnsurePackageSetReadyAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AddPackageAsync<P1>(
        &self,
        package: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P1: windows_core::Param<AddPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AddPackageAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AddPackageByUriAsync<P0, P1>(
        &self,
        packageuri: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<AddPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AddPackageByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AddPackageSetAsync<P0, P1>(
        &self,
        packageset: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
        P1: windows_core::Param<AddPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AddPackageSetAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn StagePackageAsync<P1>(
        &self,
        package: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P1: windows_core::Param<StagePackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StagePackageAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn StagePackageByUriAsync<P0, P1>(
        &self,
        packageuri: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<StagePackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StagePackageByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn StagePackageSetAsync<P0, P1>(
        &self,
        packageset: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
        P1: windows_core::Param<StagePackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StagePackageSetAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RegisterPackageAsync<P1>(
        &self,
        package: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P1: windows_core::Param<RegisterPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RegisterPackageAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RegisterPackageByUriAsync<P0, P1>(
        &self,
        packageuri: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<RegisterPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RegisterPackageByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RegisterPackageSetAsync<P0, P1>(
        &self,
        packageset: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
        P1: windows_core::Param<RegisterPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RegisterPackageSetAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemovePackageAsync<P1>(
        &self,
        package: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P1: windows_core::Param<RemovePackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemovePackageAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemovePackageByFullNameAsync<P1>(
        &self,
        packagefullname: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P1: windows_core::Param<RemovePackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemovePackageByFullNameAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(packagefullname),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemovePackageByFamilyNameAsync<P1>(
        &self,
        packagefamilyname: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P1: windows_core::Param<RemovePackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemovePackageByFamilyNameAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(packagefamilyname),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemovePackageByUriAsync<P0, P1>(
        &self,
        packageuri: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<RemovePackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemovePackageByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemovePackageSetAsync<P0, P1>(
        &self,
        packageset: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
        P1: windows_core::Param<RemovePackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemovePackageSetAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ResetPackageAsync(
        &self,
        package: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResetPackageAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ResetPackageByUriAsync<P0>(
        &self,
        packageuri: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResetPackageByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ResetPackageSetAsync<P0>(
        &self,
        packageset: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResetPackageSetAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RepairPackageAsync(
        &self,
        package: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RepairPackageAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RepairPackageByUriAsync<P0>(
        &self,
        packageuri: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RepairPackageByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RepairPackageSetAsync<P0>(
        &self,
        packageset: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RepairPackageSetAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ProvisionPackageAsync<P1>(
        &self,
        package: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P1: windows_core::Param<ProvisionPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProvisionPackageAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ProvisionPackageByUriAsync<P0, P1>(
        &self,
        packageuri: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<ProvisionPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProvisionPackageByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ProvisionPackageSetAsync<P0, P1>(
        &self,
        packageset: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
        P1: windows_core::Param<ProvisionPackageOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProvisionPackageSetAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DeprovisionPackageAsync(
        &self,
        package: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeprovisionPackageAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(package),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DeprovisionPackageByUriAsync<P0>(
        &self,
        packageuri: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeprovisionPackageByUriAsync)(
                windows_core::Interface::as_raw(self),
                packageuri.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DeprovisionPackageSetAsync<P0>(
        &self,
        packageset: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            PackageDeploymentResult,
            PackageDeploymentProgress,
        >,
    >
    where
        P0: windows_core::Param<PackageSet>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeprovisionPackageSetAsync)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsPackageRegistrationPending(
        &self,
        packagefamilyname: &windows_core::HSTRING,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPackageRegistrationPending)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(packagefamilyname),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageRegistrationPendingForUser(
        &self,
        usersecurityid: &windows_core::HSTRING,
        packagefamilyname: &windows_core::HSTRING,
    ) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPackageRegistrationPendingForUser)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(usersecurityid),
                core::mem::transmute_copy(packagefamilyname),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageReadyOrNewerAvailable(
        &self,
        package: &windows_core::HSTRING,
    ) -> windows_core::Result<PackageReadyOrNewerAvailableStatus> {
        let this = &windows_core::Interface::cast::<IPackageDeploymentManager2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPackageReadyOrNewerAvailable)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(package),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageReadyOrNewerAvailableByUri<P0>(
        &self,
        packageuri: P0,
    ) -> windows_core::Result<PackageReadyOrNewerAvailableStatus>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        let this = &windows_core::Interface::cast::<IPackageDeploymentManager2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPackageReadyOrNewerAvailableByUri)(
                windows_core::Interface::as_raw(this),
                packageuri.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageSetReadyOrNewerAvailable<P0>(
        &self,
        packageset: P0,
    ) -> windows_core::Result<PackageReadyOrNewerAvailableStatus>
    where
        P0: windows_core::Param<PackageSet>,
    {
        let this = &windows_core::Interface::cast::<IPackageDeploymentManager2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPackageSetReadyOrNewerAvailable)(
                windows_core::Interface::as_raw(this),
                packageset.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageProvisioned(
        &self,
        package: &windows_core::HSTRING,
    ) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPackageDeploymentManager2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPackageProvisioned)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(package),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageProvisionedByUri<P0>(&self, packageuri: P0) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        let this = &windows_core::Interface::cast::<IPackageDeploymentManager2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPackageProvisionedByUri)(
                windows_core::Interface::as_raw(this),
                packageuri.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPackageSetProvisioned<P0>(&self, packageset: P0) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<PackageSet>,
    {
        let this = &windows_core::Interface::cast::<IPackageDeploymentManager2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPackageSetProvisioned)(
                windows_core::Interface::as_raw(this),
                packageset.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetDefault() -> windows_core::Result<Self> {
        Self::IPackageDeploymentManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetDefault)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn IsPackageDeploymentFeatureSupported(
        feature: PackageDeploymentFeature,
    ) -> windows_core::Result<bool> {
        Self::IPackageDeploymentManagerStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPackageDeploymentFeatureSupported)(
                windows_core::Interface::as_raw(this),
                feature,
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IPackageDeploymentManagerStatics<
        R,
        F: FnOnce(&IPackageDeploymentManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageDeploymentManager,
            IPackageDeploymentManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IPackageDeploymentManagerStatics2<
        R,
        F: FnOnce(&IPackageDeploymentManagerStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageDeploymentManager,
            IPackageDeploymentManagerStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for PackageDeploymentManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageDeploymentManager>();
}
unsafe impl windows_core::Interface for PackageDeploymentManager {
    type Vtable = <IPackageDeploymentManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageDeploymentManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageDeploymentManager {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.PackageDeploymentManager";
}
unsafe impl Send for PackageDeploymentManager {}
unsafe impl Sync for PackageDeploymentManager {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PackageDeploymentProgress {
    pub Status: PackageDeploymentProgressStatus,
    pub Progress: f64,
}
impl windows_core::imp::TypeKind for PackageDeploymentProgress {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDeploymentProgress {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Windows.Management.Deployment.PackageDeploymentProgress;enum(Microsoft.Windows.Management.Deployment.PackageDeploymentProgressStatus;i4);f8)") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Management.Deployment.PackageDeploymentProgress",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageDeploymentProgressStatus(pub i32);
impl PackageDeploymentProgressStatus {
    pub const Queued: Self = Self(0);
    pub const InProgress: Self = Self(1);
    pub const CompletedSuccess: Self = Self(2);
    pub const CompletedFailure: Self = Self(3);
}
impl windows_core::imp::TypeKind for PackageDeploymentProgressStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDeploymentProgressStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Management.Deployment.PackageDeploymentProgressStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Management.Deployment.PackageDeploymentProgressStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageDeploymentResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageDeploymentResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageDeploymentResult {
    pub fn Status(&self) -> windows_core::Result<PackageDeploymentStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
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
    pub fn ErrorText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ErrorText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ActivityId(&self) -> windows_core::Result<windows_core::GUID> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ActivityId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for PackageDeploymentResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageDeploymentResult>();
}
unsafe impl windows_core::Interface for PackageDeploymentResult {
    type Vtable = <IPackageDeploymentResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageDeploymentResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageDeploymentResult {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.PackageDeploymentResult";
}
unsafe impl Send for PackageDeploymentResult {}
unsafe impl Sync for PackageDeploymentResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageDeploymentStatus(pub i32);
impl PackageDeploymentStatus {
    pub const InProgress: Self = Self(0);
    pub const CompletedSuccess: Self = Self(1);
    pub const CompletedFailure: Self = Self(2);
}
impl windows_core::imp::TypeKind for PackageDeploymentStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageDeploymentStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Management.Deployment.PackageDeploymentStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Management.Deployment.PackageDeploymentStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageReadyOrNewerAvailableStatus(pub i32);
impl PackageReadyOrNewerAvailableStatus {
    pub const NotReady: Self = Self(0);
    pub const Ready: Self = Self(1);
    pub const NewerAvailable: Self = Self(2);
}
impl windows_core::imp::TypeKind for PackageReadyOrNewerAvailableStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for PackageReadyOrNewerAvailableStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Management.Deployment.PackageReadyOrNewerAvailableStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Management.Deployment.PackageReadyOrNewerAvailableStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageRuntimeManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageRuntimeManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageRuntimeManager {
    pub fn AddPackageSet<P0>(
        &self,
        packageset: P0,
    ) -> windows_core::Result<PackageSetRuntimeDisposition>
    where
        P0: windows_core::Param<PackageSet>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AddPackageSet)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Windows_ApplicationModel_DynamicDependency")]
    pub fn AddPackageSetWithOptions<P0, P1, P2>(
        &self,
        packageset: P0,
        createoptions: P1,
        addoptions: P2,
    ) -> windows_core::Result<PackageSetRuntimeDisposition>
    where
        P0: windows_core::Param<PackageSet>,
        P1: windows_core::Param<
                super::super::ApplicationModel::DynamicDependency::CreatePackageDependencyOptions,
            >,
        P2: windows_core::Param<
                super::super::ApplicationModel::DynamicDependency::AddPackageDependencyOptions,
            >,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AddPackageSetWithOptions)(
                windows_core::Interface::as_raw(self),
                packageset.param().abi(),
                createoptions.param().abi(),
                addoptions.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemovePackageSet<P0>(&self, packagesetruntimedisposition: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PackageSetRuntimeDisposition>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).RemovePackageSet)(
                windows_core::Interface::as_raw(self),
                packagesetruntimedisposition.param().abi(),
            )
            .ok()
        }
    }
    pub fn GetDefault() -> windows_core::Result<Self> {
        Self::IPackageRuntimeManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetDefault)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IPackageRuntimeManagerStatics<
        R,
        F: FnOnce(&IPackageRuntimeManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            PackageRuntimeManager,
            IPackageRuntimeManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for PackageRuntimeManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageRuntimeManager>();
}
unsafe impl windows_core::Interface for PackageRuntimeManager {
    type Vtable = <IPackageRuntimeManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageRuntimeManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageRuntimeManager {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.PackageRuntimeManager";
}
unsafe impl Send for PackageRuntimeManager {}
unsafe impl Sync for PackageRuntimeManager {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageSet(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageSet,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageSet {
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
            PackageSet,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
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
    pub fn SetId(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetId)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn PackageUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetPackageUri<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPackageUri)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Items(&self) -> windows_core::Result<windows_collections::IVector<PackageSetItem>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Items)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for PackageSet {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageSet>();
}
unsafe impl windows_core::Interface for PackageSet {
    type Vtable = <IPackageSet as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageSet as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageSet {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.PackageSet";
}
unsafe impl Send for PackageSet {}
unsafe impl Sync for PackageSet {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageSetItem(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageSetItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageSetItem {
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
            PackageSetItem,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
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
    pub fn SetId(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetId)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn PackageFamilyName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageFamilyName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetPackageFamilyName(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPackageFamilyName)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    #[cfg(feature = "ApplicationModel")]
    pub fn MinVersion(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::ApplicationModel::PackageVersion>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MinVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "ApplicationModel")]
    pub fn SetMinVersion(
        &self,
        value: super::super::super::super::Windows::ApplicationModel::PackageVersion,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMinVersion)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    #[cfg(feature = "Windows_ApplicationModel_DynamicDependency")]
    pub fn ProcessorArchitectureFilter(
        &self,
    ) -> windows_core::Result<
        super::super::ApplicationModel::DynamicDependency::PackageDependencyProcessorArchitectures,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessorArchitectureFilter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Windows_ApplicationModel_DynamicDependency")]
    pub fn SetProcessorArchitectureFilter(
        &self,
        value : super::super::ApplicationModel::DynamicDependency::PackageDependencyProcessorArchitectures,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetProcessorArchitectureFilter)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PackageUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetPackageUri<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetPackageUri)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for PackageSetItem {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageSetItem>();
}
unsafe impl windows_core::Interface for PackageSetItem {
    type Vtable = <IPackageSetItem as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageSetItem as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageSetItem {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.PackageSetItem";
}
unsafe impl Send for PackageSetItem {}
unsafe impl Sync for PackageSetItem {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageSetItemRuntimeDisposition(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageSetItemRuntimeDisposition,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageSetItemRuntimeDisposition {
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
            PackageSetItemRuntimeDisposition,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn PackageSetItemId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageSetItemId)(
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
    #[cfg(feature = "Windows_ApplicationModel_DynamicDependency")]
    pub fn PackageDependencyContextId(
        &self,
    ) -> windows_core::Result<
        super::super::ApplicationModel::DynamicDependency::PackageDependencyContextId,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageDependencyContextId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for PackageSetItemRuntimeDisposition {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageSetItemRuntimeDisposition>();
}
unsafe impl windows_core::Interface for PackageSetItemRuntimeDisposition {
    type Vtable = <IPackageSetItemRuntimeDisposition as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <IPackageSetItemRuntimeDisposition as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageSetItemRuntimeDisposition {
    const NAME: &'static str =
        "Microsoft.Windows.Management.Deployment.PackageSetItemRuntimeDisposition";
}
unsafe impl Send for PackageSetItemRuntimeDisposition {}
unsafe impl Sync for PackageSetItemRuntimeDisposition {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageSetRuntimeDisposition(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageSetRuntimeDisposition,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageSetRuntimeDisposition {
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
            PackageSetRuntimeDisposition,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn PackageSetId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageSetId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetPackageSetId(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPackageSetId)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn PackageSetItemRuntimeDispositions(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<PackageSetItemRuntimeDisposition>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageSetItemRuntimeDispositions)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for PackageSetRuntimeDisposition {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageSetRuntimeDisposition>();
}
unsafe impl windows_core::Interface for PackageSetRuntimeDisposition {
    type Vtable = <IPackageSetRuntimeDisposition as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageSetRuntimeDisposition as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageSetRuntimeDisposition {
    const NAME: &'static str =
        "Microsoft.Windows.Management.Deployment.PackageSetRuntimeDisposition";
}
unsafe impl Send for PackageSetRuntimeDisposition {}
unsafe impl Sync for PackageSetRuntimeDisposition {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageVolume(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    PackageVolume,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl PackageVolume {
    pub fn IsSystemVolume(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSystemVolume)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MountPoint(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MountPoint)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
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
    pub fn PackageStorePath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PackageStorePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SupportsHardLinks(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SupportsHardLinks)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsFullTrustPackageSupported(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsFullTrustPackageSupported)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsAppxInstallSupported(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsAppxInstallSupported)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsRepairNeeded(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsRepairNeeded)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Repair(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Repair)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn FindPackageVolumes() -> windows_core::Result<windows_collections::IVector<Self>> {
        Self::IPackageVolumeStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FindPackageVolumes)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn FindPackageVolumeByPath(
        packagestorepath: &windows_core::HSTRING,
    ) -> windows_core::Result<Self> {
        Self::IPackageVolumeStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FindPackageVolumeByPath)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(packagestorepath),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn FindPackageVolumeByName(name: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::IPackageVolumeStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FindPackageVolumeByName)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IPackageVolumeStatics<R, F: FnOnce(&IPackageVolumeStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<PackageVolume, IPackageVolumeStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for PackageVolume {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IPackageVolume>();
}
unsafe impl windows_core::Interface for PackageVolume {
    type Vtable = <IPackageVolume as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IPackageVolume as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for PackageVolume {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.PackageVolume";
}
unsafe impl Send for PackageVolume {}
unsafe impl Sync for PackageVolume {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProvisionPackageOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ProvisionPackageOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ProvisionPackageOptions {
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
            ProvisionPackageOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn IsOptionalPackageFamilyNamesSupported(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsOptionalPackageFamilyNamesSupported)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn OptionalPackageFamilyNames(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OptionalPackageFamilyNames)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsProjectionOrderPackageFamilyNamesSupported(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsProjectionOrderPackageFamilyNamesSupported)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ProjectionOrderPackageFamilyNames(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProjectionOrderPackageFamilyNames)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for ProvisionPackageOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IProvisionPackageOptions>();
}
unsafe impl windows_core::Interface for ProvisionPackageOptions {
    type Vtable = <IProvisionPackageOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IProvisionPackageOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ProvisionPackageOptions {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.ProvisionPackageOptions";
}
unsafe impl Send for ProvisionPackageOptions {}
unsafe impl Sync for ProvisionPackageOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisterPackageOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RegisterPackageOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl RegisterPackageOptions {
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
            RegisterPackageOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn AppDataVolume(&self) -> windows_core::Result<PackageVolume> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AppDataVolume)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetAppDataVolume<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PackageVolume>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetAppDataVolume)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn DependencyPackageFamilyNames(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DependencyPackageFamilyNames)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DependencyPackageUris(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVector<super::super::super::super::Windows::Foundation::Uri>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DependencyPackageUris)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn OptionalPackageFamilyNames(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OptionalPackageFamilyNames)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ExternalLocationUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExternalLocationUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetExternalLocationUri<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetExternalLocationUri)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn AllowUnsigned(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowUnsigned)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowUnsigned(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowUnsigned)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DeveloperMode(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeveloperMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDeveloperMode(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDeveloperMode)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ForceAppShutdown(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ForceAppShutdown)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForceAppShutdown(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetForceAppShutdown)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ForceTargetAppShutdown(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ForceTargetAppShutdown)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForceTargetAppShutdown(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetForceTargetAppShutdown)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ForceUpdateFromAnyVersion(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ForceUpdateFromAnyVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForceUpdateFromAnyVersion(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetForceUpdateFromAnyVersion)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InstallAllResources(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstallAllResources)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInstallAllResources(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInstallAllResources)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn StageInPlace(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StageInPlace)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetStageInPlace(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetStageInPlace)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DeferRegistrationWhenPackagesAreInUse(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeferRegistrationWhenPackagesAreInUse)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDeferRegistrationWhenPackagesAreInUse(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDeferRegistrationWhenPackagesAreInUse)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsExpectedDigestsSupported(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsExpectedDigestsSupported)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ExpectedDigests(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMap<
            super::super::super::super::Windows::Foundation::Uri,
            windows_core::HSTRING,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExpectedDigests)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for RegisterPackageOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRegisterPackageOptions>();
}
unsafe impl windows_core::Interface for RegisterPackageOptions {
    type Vtable = <IRegisterPackageOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRegisterPackageOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RegisterPackageOptions {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.RegisterPackageOptions";
}
unsafe impl Send for RegisterPackageOptions {}
unsafe impl Sync for RegisterPackageOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovePackageOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RemovePackageOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl RemovePackageOptions {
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
            RemovePackageOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn FailIfNotFound(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FailIfNotFound)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetFailIfNotFound(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetFailIfNotFound)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PreserveApplicationData(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PreserveApplicationData)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPreserveApplicationData(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPreserveApplicationData)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PreserveRoamableApplicationData(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PreserveRoamableApplicationData)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPreserveRoamableApplicationData(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPreserveRoamableApplicationData)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn RemoveForAllUsers(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveForAllUsers)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRemoveForAllUsers(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRemoveForAllUsers)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for RemovePackageOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRemovePackageOptions>();
}
unsafe impl windows_core::Interface for RemovePackageOptions {
    type Vtable = <IRemovePackageOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRemovePackageOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RemovePackageOptions {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.RemovePackageOptions";
}
unsafe impl Send for RemovePackageOptions {}
unsafe impl Sync for RemovePackageOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StagePackageOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    StagePackageOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl StagePackageOptions {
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
            StagePackageOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn TargetVolume(&self) -> windows_core::Result<PackageVolume> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TargetVolume)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetTargetVolume<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<PackageVolume>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetTargetVolume)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn DependencyPackageUris(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVector<super::super::super::super::Windows::Foundation::Uri>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DependencyPackageUris)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn OptionalPackageFamilyNames(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OptionalPackageFamilyNames)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn OptionalPackageUris(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVector<super::super::super::super::Windows::Foundation::Uri>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OptionalPackageUris)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RelatedPackageUris(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVector<super::super::super::super::Windows::Foundation::Uri>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RelatedPackageUris)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ExternalLocationUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExternalLocationUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetExternalLocationUri<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetExternalLocationUri)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn StubPackageOption(&self) -> windows_core::Result<StubPackageOption> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StubPackageOption)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetStubPackageOption(&self, value: StubPackageOption) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetStubPackageOption)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DeveloperMode(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DeveloperMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDeveloperMode(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDeveloperMode)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ForceUpdateFromAnyVersion(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ForceUpdateFromAnyVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetForceUpdateFromAnyVersion(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetForceUpdateFromAnyVersion)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InstallAllResources(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InstallAllResources)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInstallAllResources(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInstallAllResources)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn RequiredContentGroupOnly(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RequiredContentGroupOnly)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRequiredContentGroupOnly(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRequiredContentGroupOnly)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn StageInPlace(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StageInPlace)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetStageInPlace(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetStageInPlace)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AllowUnsigned(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowUnsigned)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowUnsigned(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowUnsigned)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsExpectedDigestsSupported(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsExpectedDigestsSupported)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ExpectedDigests(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMap<
            super::super::super::super::Windows::Foundation::Uri,
            windows_core::HSTRING,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExpectedDigests)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for StagePackageOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IStagePackageOptions>();
}
unsafe impl windows_core::Interface for StagePackageOptions {
    type Vtable = <IStagePackageOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IStagePackageOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for StagePackageOptions {
    const NAME: &'static str = "Microsoft.Windows.Management.Deployment.StagePackageOptions";
}
unsafe impl Send for StagePackageOptions {}
unsafe impl Sync for StagePackageOptions {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StubPackageOption(pub i32);
impl StubPackageOption {
    pub const Default: Self = Self(0);
    pub const InstallFull: Self = Self(1);
    pub const InstallStub: Self = Self(2);
    pub const UsePreference: Self = Self(3);
}
impl windows_core::imp::TypeKind for StubPackageOption {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for StubPackageOption {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.Management.Deployment.StubPackageOption;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Management.Deployment.StubPackageOption",
    );
}
