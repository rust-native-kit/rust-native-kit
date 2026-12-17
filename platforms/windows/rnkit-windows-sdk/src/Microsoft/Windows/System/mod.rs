#[cfg(feature = "Windows_System_Power")]
pub mod Power;
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnvironmentManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    EnvironmentManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl EnvironmentManager {
    pub fn GetEnvironmentVariables(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMapView<windows_core::HSTRING, windows_core::HSTRING>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetEnvironmentVariables)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetEnvironmentVariable(
        &self,
        name: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetEnvironmentVariable)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetEnvironmentVariable(
        &self,
        name: &windows_core::HSTRING,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetEnvironmentVariable)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AppendToPath(&self, path: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).AppendToPath)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(path),
            )
            .ok()
        }
    }
    pub fn RemoveFromPath(&self, path: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveFromPath)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(path),
            )
            .ok()
        }
    }
    pub fn AddExecutableFileExtension(
        &self,
        pathext: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).AddExecutableFileExtension)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(pathext),
            )
            .ok()
        }
    }
    pub fn RemoveExecutableFileExtension(
        &self,
        pathext: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveExecutableFileExtension)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(pathext),
            )
            .ok()
        }
    }
    pub fn AreChangesTracked(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IEnvironmentManager2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AreChangesTracked)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetForProcess() -> windows_core::Result<Self> {
        Self::IEnvironmentManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForProcess)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetForUser() -> windows_core::Result<Self> {
        Self::IEnvironmentManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForUser)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetForMachine() -> windows_core::Result<Self> {
        Self::IEnvironmentManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetForMachine)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn IsSupported() -> windows_core::Result<bool> {
        Self::IEnvironmentManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsSupported)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    fn IEnvironmentManagerStatics<
        R,
        F: FnOnce(&IEnvironmentManagerStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            EnvironmentManager,
            IEnvironmentManagerStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for EnvironmentManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IEnvironmentManager>();
}
unsafe impl windows_core::Interface for EnvironmentManager {
    type Vtable = <IEnvironmentManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IEnvironmentManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for EnvironmentManager {
    const NAME: &'static str = "Microsoft.Windows.System.EnvironmentManager";
}
unsafe impl Send for EnvironmentManager {}
unsafe impl Sync for EnvironmentManager {}
windows_core::imp::define_winrt_interface!(
    IEnvironmentManager,
    IEnvironmentManager_Vtbl,
    0xd1b239bb_7013_5176_b02a_63477410d986,
    b"Microsoft.Windows.System.IEnvironmentManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEnvironmentManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetEnvironmentVariables: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetEnvironmentVariable: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetEnvironmentVariable: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AppendToPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveFromPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AddExecutableFileExtension: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveExecutableFileExtension: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IEnvironmentManager2,
    IEnvironmentManager2_Vtbl,
    0xcfc0ad51_02b7_57ff_8ca7_e015251737cb,
    b"Microsoft.Windows.System.IEnvironmentManager2"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEnvironmentManager2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AreChangesTracked:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IEnvironmentManagerStatics,
    IEnvironmentManagerStatics_Vtbl,
    0x407b1522_6156_5398_93fd_d6411c35e7b1,
    b"Microsoft.Windows.System.IEnvironmentManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEnvironmentManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetForProcess: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetForUser: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetForMachine: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsSupported:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
