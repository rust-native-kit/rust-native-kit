#[repr(C)]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AppContainerNameAndAccess {
    pub appContainerName: windows_core::HSTRING,
    pub accessMask: u32,
}
impl windows_core::imp::TypeKind for AppContainerNameAndAccess {
    type TypeKind = windows_core::imp::CloneType;
}
impl windows_core::RuntimeType for AppContainerNameAndAccess {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"struct(Microsoft.Windows.Security.AccessControl.AppContainerNameAndAccess;string;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.Security.AccessControl.AppContainerNameAndAccess",
    );
}
windows_core::imp::define_winrt_interface!(
    ISecurityDescriptorHelpersStatics,
    ISecurityDescriptorHelpersStatics_Vtbl,
    0x14fa9e8d_59f0_5017_852f_3ae24fd5ebb1,
    b"Microsoft.Windows.Security.AccessControl.ISecurityDescriptorHelpersStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct ISecurityDescriptorHelpersStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetSddlForAppContainerNames: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const AppContainerNameAndAccess,
        *mut core::ffi::c_void,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetSecurityDescriptorBytesFromAppContainerNames:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            u32,
            *const AppContainerNameAndAccess,
            *mut core::ffi::c_void,
            u32,
            *mut u32,
            *mut *mut u8,
        ) -> windows_core::HRESULT,
}
pub struct SecurityDescriptorHelpers;
impl SecurityDescriptorHelpers {
    pub fn GetSddlForAppContainerNames(
        accessrequests: &[AppContainerNameAndAccess],
        principalstringsid: &windows_core::HSTRING,
        principalaccessmask: u32,
    ) -> windows_core::Result<windows_core::HSTRING> {
        Self::ISecurityDescriptorHelpersStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetSddlForAppContainerNames)(
                windows_core::Interface::as_raw(this),
                accessrequests.len().try_into().unwrap(),
                accessrequests.as_ptr().cast(),
                core::mem::transmute_copy(principalstringsid),
                principalaccessmask,
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn GetSecurityDescriptorBytesFromAppContainerNames(
        accessrequests: &[AppContainerNameAndAccess],
        principalstringsid: &windows_core::HSTRING,
        principalaccessmask: u32,
    ) -> windows_core::Result<windows_core::Array<u8>> {
        Self::ISecurityDescriptorHelpersStatics(|this| unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).GetSecurityDescriptorBytesFromAppContainerNames)(
                windows_core::Interface::as_raw(this),
                accessrequests.len().try_into().unwrap(),
                accessrequests.as_ptr().cast(),
                core::mem::transmute_copy(principalstringsid),
                principalaccessmask,
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<u8>::from_raw_parts(result__.cast(), result_size__))
        })
    }
    fn ISecurityDescriptorHelpersStatics<
        R,
        F: FnOnce(&ISecurityDescriptorHelpersStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            SecurityDescriptorHelpers,
            ISecurityDescriptorHelpersStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for SecurityDescriptorHelpers {
    const NAME: &'static str = "Microsoft.Windows.Security.AccessControl.SecurityDescriptorHelpers";
}
