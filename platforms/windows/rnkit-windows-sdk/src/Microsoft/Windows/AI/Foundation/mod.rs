#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmbeddingVector(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    EmbeddingVector,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl EmbeddingVector {
    pub fn GetValues(&self, values: &mut [f32]) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).GetValues)(
                windows_core::Interface::as_raw(self),
                values.len().try_into().unwrap(),
                values.as_mut_ptr(),
            )
            .ok()
        }
    }
    pub fn Size(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Size)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn VectorSpaceId(&self) -> windows_core::Result<windows_core::GUID> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).VectorSpaceId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CreateInstance(
        data: &[f32],
        vectorspaceid: windows_core::GUID,
    ) -> windows_core::Result<Self> {
        Self::IEmbeddingVectorFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                data.len().try_into().unwrap(),
                data.as_ptr(),
                vectorspaceid,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IEmbeddingVectorFactory<
        R,
        F: FnOnce(&IEmbeddingVectorFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<EmbeddingVector, IEmbeddingVectorFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for EmbeddingVector {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IEmbeddingVector>();
}
unsafe impl windows_core::Interface for EmbeddingVector {
    type Vtable = <IEmbeddingVector as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IEmbeddingVector as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for EmbeddingVector {
    const NAME: &'static str = "Microsoft.Windows.AI.Foundation.EmbeddingVector";
}
unsafe impl Send for EmbeddingVector {}
unsafe impl Sync for EmbeddingVector {}
windows_core::imp::define_winrt_interface!(
    IEmbeddingVector,
    IEmbeddingVector_Vtbl,
    0x07bdaa90_b3d2_5701_97d1_c390ec62799c,
    b"Microsoft.Windows.AI.Foundation.IEmbeddingVector"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEmbeddingVector_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetValues:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32, *mut f32) -> windows_core::HRESULT,
    pub Size: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub VectorSpaceId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::GUID,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IEmbeddingVectorFactory,
    IEmbeddingVectorFactory_Vtbl,
    0x16b72758_2b69_5e97_b865_6a6a71683dd0,
    b"Microsoft.Windows.AI.Foundation.IEmbeddingVectorFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IEmbeddingVectorFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const f32,
        windows_core::GUID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
