windows_core::imp::define_winrt_interface!(
    IPenDeviceInteropStatics,
    IPenDeviceInteropStatics_Vtbl,
    0xc2a59f2a_e077_5d30_a1bd_cf84dd09ee39,
    b"Microsoft.UI.Input.Interop.IPenDeviceInteropStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IPenDeviceInteropStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Devices_Input")]
    pub FromPointerPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Devices_Input"))]
    FromPointerPoint: usize,
}
pub struct PenDeviceInterop;
impl PenDeviceInterop {
    #[cfg(feature = "Devices_Input")]
    pub fn FromPointerPoint<P0>(
        pointerpoint: P0,
    ) -> windows_core::Result<super::super::super::super::Windows::Devices::Input::PenDevice>
    where
        P0: windows_core::Param<super::PointerPoint>,
    {
        Self::IPenDeviceInteropStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FromPointerPoint)(
                windows_core::Interface::as_raw(this),
                pointerpoint.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "Devices_Input")]
    fn IPenDeviceInteropStatics<
        R,
        F: FnOnce(&IPenDeviceInteropStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<PenDeviceInterop, IPenDeviceInteropStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for PenDeviceInterop {
    const NAME: &'static str = "Microsoft.UI.Input.Interop.PenDeviceInterop";
}
