windows_core::imp::define_winrt_interface!(
    IImageBuffer,
    IImageBuffer_Vtbl,
    0x3baabd0b_1854_51f1_bd2a_74c87858f461,
    b"Microsoft.Graphics.Imaging.IImageBuffer"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageBuffer_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Storage_Streams")]
    pub Buffer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    Buffer: usize,
    pub PixelFormat: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ImageBufferPixelFormat,
    ) -> windows_core::HRESULT,
    pub PixelHeight:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub PixelWidth:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub RowStride:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub CopyToByteArray:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32, *mut u8) -> windows_core::HRESULT,
    #[cfg(feature = "Graphics_Imaging")]
    pub CopyToSoftwareBitmap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    CopyToSoftwareBitmap: usize,
}
windows_core::imp::define_winrt_interface!(
    IImageBufferStatics,
    IImageBufferStatics_Vtbl,
    0x35b17bd3_f346_529f_8c0f_3bf96c56eb13,
    b"Microsoft.Graphics.Imaging.IImageBufferStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageBufferStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Storage_Streams")]
    pub CreateForBuffer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        ImageBufferPixelFormat,
        i32,
        i32,
        i32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    CreateForBuffer: usize,
    #[cfg(feature = "Graphics_Imaging")]
    pub CreateForSoftwareBitmap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    CreateForSoftwareBitmap: usize,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageBuffer(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ImageBuffer,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ImageBuffer,
    super::super::super::Windows::Foundation::IClosable
);
impl ImageBuffer {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn Buffer(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Storage::Streams::IBuffer> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Buffer)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PixelFormat(&self) -> windows_core::Result<ImageBufferPixelFormat> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PixelFormat)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PixelHeight(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PixelHeight)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PixelWidth(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PixelWidth)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RowStride(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RowStride)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CopyToByteArray(&self, values: &mut [u8]) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).CopyToByteArray)(
                windows_core::Interface::as_raw(self),
                values.len().try_into().unwrap(),
                values.as_mut_ptr(),
            )
            .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn CopyToSoftwareBitmap(
        &self,
    ) -> windows_core::Result<super::super::super::Windows::Graphics::Imaging::SoftwareBitmap> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CopyToSoftwareBitmap)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn CreateForBuffer<P0>(
        buffer: P0,
        pixelformat: ImageBufferPixelFormat,
        width: i32,
        height: i32,
        rowstride: i32,
    ) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::super::super::Windows::Storage::Streams::IBuffer>,
    {
        Self::IImageBufferStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForBuffer)(
                windows_core::Interface::as_raw(this),
                buffer.param().abi(),
                pixelformat,
                width,
                height,
                rowstride,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn CreateForSoftwareBitmap<P0>(softwarebitmap: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::super::super::Windows::Graphics::Imaging::SoftwareBitmap>,
    {
        Self::IImageBufferStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForSoftwareBitmap)(
                windows_core::Interface::as_raw(this),
                softwarebitmap.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(any(feature = "Graphics_Imaging", feature = "Storage_Streams"))]
    fn IImageBufferStatics<R, F: FnOnce(&IImageBufferStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ImageBuffer, IImageBufferStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ImageBuffer {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IImageBuffer>();
}
unsafe impl windows_core::Interface for ImageBuffer {
    type Vtable = <IImageBuffer as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IImageBuffer as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ImageBuffer {
    const NAME: &'static str = "Microsoft.Graphics.Imaging.ImageBuffer";
}
unsafe impl Send for ImageBuffer {}
unsafe impl Sync for ImageBuffer {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ImageBufferPixelFormat(pub i32);
impl ImageBufferPixelFormat {
    pub const Rgb8: Self = Self(137224);
    pub const Rgba8: Self = Self(30);
    pub const Argb8: Self = Self(2498570);
    pub const Bgra8: Self = Self(87);
    pub const Gray8: Self = Self(62);
}
impl windows_core::imp::TypeKind for ImageBufferPixelFormat {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ImageBufferPixelFormat {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Graphics.Imaging.ImageBufferPixelFormat;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Graphics.Imaging.ImageBufferPixelFormat",
    );
}
