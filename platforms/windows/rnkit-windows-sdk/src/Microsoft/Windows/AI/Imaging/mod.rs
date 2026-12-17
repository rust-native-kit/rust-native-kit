windows_core::imp::define_winrt_interface!(
    IImageDescriptionGenerator,
    IImageDescriptionGenerator_Vtbl,
    0x576b989e_9829_5682_91b0_a7110fa7d51e,
    b"Microsoft.Windows.AI.Imaging.IImageDescriptionGenerator"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageDescriptionGenerator_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(all(feature = "Graphics_Imaging", feature = "Windows_AI_ContentSafety"))]
    pub DescribeAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        ImageDescriptionKind,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(all(feature = "Graphics_Imaging", feature = "Windows_AI_ContentSafety")))]
    DescribeAsync: usize,
}
windows_core::imp::define_winrt_interface!(
    IImageDescriptionGeneratorStatics,
    IImageDescriptionGeneratorStatics_Vtbl,
    0x5fb50b2a_5700_55a7_b413_6073b4b7f175,
    b"Microsoft.Windows.AI.Imaging.IImageDescriptionGeneratorStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageDescriptionGeneratorStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetReadyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::AIFeatureReadyState,
    ) -> windows_core::HRESULT,
    pub EnsureReadyAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IImageDescriptionResult,
    IImageDescriptionResult_Vtbl,
    0xa066dd0c_110b_5275_a635_52bed7519a2f,
    b"Microsoft.Windows.AI.Imaging.IImageDescriptionResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageDescriptionResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Description: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut ImageDescriptionResultStatus,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IImageObjectExtractor,
    IImageObjectExtractor_Vtbl,
    0x2919fdc0_d772_5fd9_a8b7_ffb56010c99c,
    b"Microsoft.Windows.AI.Imaging.IImageObjectExtractor"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageObjectExtractor_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics_Imaging")]
    pub GetSoftwareBitmapObjectMask: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    GetSoftwareBitmapObjectMask: usize,
    #[cfg(feature = "Graphics_Imaging")]
    pub GetImageBufferObjectMask: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    GetImageBufferObjectMask: usize,
}
windows_core::imp::define_winrt_interface!(
    IImageObjectExtractorHint,
    IImageObjectExtractorHint_Vtbl,
    0x1bd8d67c_8a7a_5fe7_98a5_cbdfeb509452,
    b"Microsoft.Windows.AI.Imaging.IImageObjectExtractorHint"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageObjectExtractorHint_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics")]
    pub IncludeRects: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    IncludeRects: usize,
    #[cfg(feature = "Graphics")]
    pub IncludePoints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    IncludePoints: usize,
    #[cfg(feature = "Graphics")]
    pub ExcludePoints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    ExcludePoints: usize,
}
windows_core::imp::define_winrt_interface!(
    IImageObjectExtractorHintFactory,
    IImageObjectExtractorHintFactory_Vtbl,
    0x5028f206_145d_5a70_9a51_e17e60cfbad8,
    b"Microsoft.Windows.AI.Imaging.IImageObjectExtractorHintFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageObjectExtractorHintFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics")]
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics"))]
    CreateInstance: usize,
}
windows_core::imp::define_winrt_interface!(
    IImageObjectExtractorStatics,
    IImageObjectExtractorStatics_Vtbl,
    0x38fa261e_2c33_54cb_9e10_98d50685743d,
    b"Microsoft.Windows.AI.Imaging.IImageObjectExtractorStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageObjectExtractorStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics_Imaging")]
    pub CreateWithSoftwareBitmapAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    CreateWithSoftwareBitmapAsync: usize,
    #[cfg(feature = "Graphics_Imaging")]
    pub CreateWithImageBufferAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    CreateWithImageBufferAsync: usize,
    pub GetReadyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::AIFeatureReadyState,
    ) -> windows_core::HRESULT,
    pub EnsureReadyAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IImageObjectRemover,
    IImageObjectRemover_Vtbl,
    0xcfa20faf_5ae1_5b8c_b0d8_e7c64db59d26,
    b"Microsoft.Windows.AI.Imaging.IImageObjectRemover"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageObjectRemover_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics_Imaging")]
    pub RemoveFromSoftwareBitmap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    RemoveFromSoftwareBitmap: usize,
    #[cfg(feature = "Graphics_Imaging")]
    pub RemoveFromImageBuffer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    RemoveFromImageBuffer: usize,
}
windows_core::imp::define_winrt_interface!(
    IImageObjectRemoverStatics,
    IImageObjectRemoverStatics_Vtbl,
    0xcbcbd7e1_5b81_503f_8fcb_66ae1d6e5b9c,
    b"Microsoft.Windows.AI.Imaging.IImageObjectRemoverStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageObjectRemoverStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetReadyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::AIFeatureReadyState,
    ) -> windows_core::HRESULT,
    pub EnsureReadyAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IImageScaler,
    IImageScaler_Vtbl,
    0x06eec88e_91c5_5326_8128_2807faafa571,
    b"Microsoft.Windows.AI.Imaging.IImageScaler"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageScaler_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics_Imaging")]
    pub ScaleSoftwareBitmap: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        i32,
        i32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    ScaleSoftwareBitmap: usize,
    #[cfg(feature = "Graphics_Imaging")]
    pub ScaleImageBuffer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        i32,
        i32,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    ScaleImageBuffer: usize,
    pub MaxSupportedScaleFactor:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IImageScalerStatics,
    IImageScalerStatics_Vtbl,
    0x75380c81_9c7f_544b_9337_6e638cfb464a,
    b"Microsoft.Windows.AI.Imaging.IImageScalerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IImageScalerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetReadyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::AIFeatureReadyState,
    ) -> windows_core::HRESULT,
    pub EnsureReadyAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRecognizedLine,
    IRecognizedLine_Vtbl,
    0x612a6be6_f6bb_53c9_84ce_f0a5e565faa7,
    b"Microsoft.Windows.AI.Imaging.IRecognizedLine"
);
#[repr(C)]
#[doc(hidden)]
pub struct IRecognizedLine_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Text: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub BoundingBox: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut RecognizedTextBoundingBox,
    ) -> windows_core::HRESULT,
    pub Words: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Style: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut RecognizedLineStyle,
    ) -> windows_core::HRESULT,
    pub LineStyleConfidence:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRecognizedText,
    IRecognizedText_Vtbl,
    0xae4766d3_2924_57a6_b3d3_b866f59b9972,
    b"Microsoft.Windows.AI.Imaging.IRecognizedText"
);
#[repr(C)]
#[doc(hidden)]
pub struct IRecognizedText_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Lines: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TextAngle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRecognizedWord,
    IRecognizedWord_Vtbl,
    0x6b53daab_3410_5088_826a_0788a1ee3b52,
    b"Microsoft.Windows.AI.Imaging.IRecognizedWord"
);
#[repr(C)]
#[doc(hidden)]
pub struct IRecognizedWord_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Text: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub BoundingBox: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut RecognizedTextBoundingBox,
    ) -> windows_core::HRESULT,
    pub MatchConfidence:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextRecognizer,
    ITextRecognizer_Vtbl,
    0xbe7bf6c0_30f6_570d_bd92_3ffe5665d933,
    b"Microsoft.Windows.AI.Imaging.ITextRecognizer"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextRecognizer_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Graphics_Imaging")]
    pub RecognizeTextFromImageAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    RecognizeTextFromImageAsync: usize,
    #[cfg(feature = "Graphics_Imaging")]
    pub RecognizeTextFromImage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Graphics_Imaging"))]
    RecognizeTextFromImage: usize,
}
windows_core::imp::define_winrt_interface!(
    ITextRecognizerStatics,
    ITextRecognizerStatics_Vtbl,
    0x3788c2fd_e496_53ab_85a7_e54a135824e9,
    b"Microsoft.Windows.AI.Imaging.ITextRecognizerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextRecognizerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetReadyState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::AIFeatureReadyState,
    ) -> windows_core::HRESULT,
    pub EnsureReadyAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageDescriptionGenerator(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ImageDescriptionGenerator,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ImageDescriptionGenerator,
    super::super::super::super::Windows::Foundation::IClosable
);
impl ImageDescriptionGenerator {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(all(feature = "Graphics_Imaging", feature = "Windows_AI_ContentSafety"))]
    pub fn DescribeAsync<P0, P2>(
        &self,
        image: P0,
        kind: ImageDescriptionKind,
        contentfilteroptions: P2,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<ImageDescriptionResult, windows_core::HSTRING>,
    >
    where
        P0: windows_core::Param<super::super::super::Graphics::Imaging::ImageBuffer>,
        P2: windows_core::Param<super::ContentSafety::ContentFilterOptions>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DescribeAsync)(
                windows_core::Interface::as_raw(self),
                image.param().abi(),
                kind,
                contentfilteroptions.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetReadyState() -> windows_core::Result<super::AIFeatureReadyState> {
        Self::IImageDescriptionGeneratorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetReadyState)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn EnsureReadyAsync() -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<super::AIFeatureReadyResult, f64>,
    > {
        Self::IImageDescriptionGeneratorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EnsureReadyAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateAsync() -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
        Self::IImageDescriptionGeneratorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IImageDescriptionGeneratorStatics<
        R,
        F: FnOnce(&IImageDescriptionGeneratorStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ImageDescriptionGenerator,
            IImageDescriptionGeneratorStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ImageDescriptionGenerator {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IImageDescriptionGenerator>();
}
unsafe impl windows_core::Interface for ImageDescriptionGenerator {
    type Vtable = <IImageDescriptionGenerator as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IImageDescriptionGenerator as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ImageDescriptionGenerator {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.ImageDescriptionGenerator";
}
unsafe impl Send for ImageDescriptionGenerator {}
unsafe impl Sync for ImageDescriptionGenerator {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ImageDescriptionKind(pub i32);
impl ImageDescriptionKind {
    pub const BriefDescription: Self = Self(0);
    pub const DetailedDescription: Self = Self(1);
    pub const DiagramDescription: Self = Self(2);
    pub const AccessibleDescription: Self = Self(3);
}
impl windows_core::imp::TypeKind for ImageDescriptionKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ImageDescriptionKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.Imaging.ImageDescriptionKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.Imaging.ImageDescriptionKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageDescriptionResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ImageDescriptionResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ImageDescriptionResult {
    pub fn Description(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Description)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Status(&self) -> windows_core::Result<ImageDescriptionResultStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for ImageDescriptionResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IImageDescriptionResult>();
}
unsafe impl windows_core::Interface for ImageDescriptionResult {
    type Vtable = <IImageDescriptionResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IImageDescriptionResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ImageDescriptionResult {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.ImageDescriptionResult";
}
unsafe impl Send for ImageDescriptionResult {}
unsafe impl Sync for ImageDescriptionResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ImageDescriptionResultStatus(pub i32);
impl ImageDescriptionResultStatus {
    pub const Complete: Self = Self(0);
    pub const InProgress: Self = Self(1);
    pub const BlockedByPolicy: Self = Self(2);
    pub const ImageBlockedByContentModeration: Self = Self(3);
    pub const TextInImageBlockedByContentModeration: Self = Self(4);
    pub const DescriptionTextBlockedByContentModeration: Self = Self(5);
    pub const ImageHasTooMuchText: Self = Self(6);
    pub const InternalError: Self = Self(7);
}
impl windows_core::imp::TypeKind for ImageDescriptionResultStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ImageDescriptionResultStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.Imaging.ImageDescriptionResultStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.Imaging.ImageDescriptionResultStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageObjectExtractor(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ImageObjectExtractor,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ImageObjectExtractor,
    super::super::super::super::Windows::Foundation::IClosable
);
impl ImageObjectExtractor {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn GetSoftwareBitmapObjectMask<P0>(
        &self,
        hint: P0,
    ) -> windows_core::Result<super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap>
    where
        P0: windows_core::Param<ImageObjectExtractorHint>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetSoftwareBitmapObjectMask)(
                windows_core::Interface::as_raw(self),
                hint.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn GetImageBufferObjectMask<P0>(
        &self,
        hint: P0,
    ) -> windows_core::Result<super::super::super::Graphics::Imaging::ImageBuffer>
    where
        P0: windows_core::Param<ImageObjectExtractorHint>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetImageBufferObjectMask)(
                windows_core::Interface::as_raw(self),
                hint.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn CreateWithSoftwareBitmapAsync<P0>(
        softwarebitmap: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap,
            >,
    {
        Self::IImageObjectExtractorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWithSoftwareBitmapAsync)(
                windows_core::Interface::as_raw(this),
                softwarebitmap.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn CreateWithImageBufferAsync<P0>(
        imagebuffer: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
    where
        P0: windows_core::Param<super::super::super::Graphics::Imaging::ImageBuffer>,
    {
        Self::IImageObjectExtractorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWithImageBufferAsync)(
                windows_core::Interface::as_raw(this),
                imagebuffer.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetReadyState() -> windows_core::Result<super::AIFeatureReadyState> {
        Self::IImageObjectExtractorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetReadyState)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn EnsureReadyAsync() -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<super::AIFeatureReadyResult, f64>,
    > {
        Self::IImageObjectExtractorStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EnsureReadyAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IImageObjectExtractorStatics<
        R,
        F: FnOnce(&IImageObjectExtractorStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ImageObjectExtractor,
            IImageObjectExtractorStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ImageObjectExtractor {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IImageObjectExtractor>();
}
unsafe impl windows_core::Interface for ImageObjectExtractor {
    type Vtable = <IImageObjectExtractor as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IImageObjectExtractor as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ImageObjectExtractor {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.ImageObjectExtractor";
}
unsafe impl Send for ImageObjectExtractor {}
unsafe impl Sync for ImageObjectExtractor {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageObjectExtractorHint(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ImageObjectExtractorHint,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ImageObjectExtractorHint {
    #[cfg(feature = "Graphics")]
    pub fn IncludeRects(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVectorView<super::super::super::super::Windows::Graphics::RectInt32>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IncludeRects)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn IncludePoints(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVectorView<super::super::super::super::Windows::Graphics::PointInt32>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IncludePoints)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn ExcludePoints(
        &self,
    ) -> windows_core::Result<
        windows_collections::IVectorView<super::super::super::super::Windows::Graphics::PointInt32>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExcludePoints)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Graphics")]
    pub fn CreateInstance<P0, P1, P2>(
        includerects: P0,
        includepoints: P1,
        excludepoints: P2,
    ) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<
                windows_collections::IVector<
                    super::super::super::super::Windows::Graphics::RectInt32,
                >,
            >,
        P1: windows_core::Param<
                windows_collections::IVector<
                    super::super::super::super::Windows::Graphics::PointInt32,
                >,
            >,
        P2: windows_core::Param<
                windows_collections::IVector<
                    super::super::super::super::Windows::Graphics::PointInt32,
                >,
            >,
    {
        Self::IImageObjectExtractorHintFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                includerects.param().abi(),
                includepoints.param().abi(),
                excludepoints.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "Graphics")]
    fn IImageObjectExtractorHintFactory<
        R,
        F: FnOnce(&IImageObjectExtractorHintFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ImageObjectExtractorHint,
            IImageObjectExtractorHintFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ImageObjectExtractorHint {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IImageObjectExtractorHint>();
}
unsafe impl windows_core::Interface for ImageObjectExtractorHint {
    type Vtable = <IImageObjectExtractorHint as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IImageObjectExtractorHint as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ImageObjectExtractorHint {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.ImageObjectExtractorHint";
}
unsafe impl Send for ImageObjectExtractorHint {}
unsafe impl Sync for ImageObjectExtractorHint {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageObjectRemover(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ImageObjectRemover,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ImageObjectRemover,
    super::super::super::super::Windows::Foundation::IClosable
);
impl ImageObjectRemover {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn RemoveFromSoftwareBitmap<P0, P1>(
        &self,
        softwarebitmap: P0,
        softwarebitmapmask: P1,
    ) -> windows_core::Result<super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap,
            >,
        P1: windows_core::Param<
                super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap,
            >,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveFromSoftwareBitmap)(
                windows_core::Interface::as_raw(self),
                softwarebitmap.param().abi(),
                softwarebitmapmask.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn RemoveFromImageBuffer<P0, P1>(
        &self,
        imagebuffer: P0,
        imagebuffermask: P1,
    ) -> windows_core::Result<super::super::super::Graphics::Imaging::ImageBuffer>
    where
        P0: windows_core::Param<super::super::super::Graphics::Imaging::ImageBuffer>,
        P1: windows_core::Param<super::super::super::Graphics::Imaging::ImageBuffer>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveFromImageBuffer)(
                windows_core::Interface::as_raw(self),
                imagebuffer.param().abi(),
                imagebuffermask.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetReadyState() -> windows_core::Result<super::AIFeatureReadyState> {
        Self::IImageObjectRemoverStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetReadyState)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn EnsureReadyAsync() -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<super::AIFeatureReadyResult, f64>,
    > {
        Self::IImageObjectRemoverStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EnsureReadyAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateAsync() -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
        Self::IImageObjectRemoverStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IImageObjectRemoverStatics<
        R,
        F: FnOnce(&IImageObjectRemoverStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ImageObjectRemover,
            IImageObjectRemoverStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ImageObjectRemover {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IImageObjectRemover>();
}
unsafe impl windows_core::Interface for ImageObjectRemover {
    type Vtable = <IImageObjectRemover as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IImageObjectRemover as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ImageObjectRemover {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.ImageObjectRemover";
}
unsafe impl Send for ImageObjectRemover {}
unsafe impl Sync for ImageObjectRemover {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageScaler(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ImageScaler,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ImageScaler,
    super::super::super::super::Windows::Foundation::IClosable
);
impl ImageScaler {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn ScaleSoftwareBitmap<P0>(
        &self,
        softwarebitmap: P0,
        width: i32,
        height: i32,
    ) -> windows_core::Result<super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Graphics::Imaging::SoftwareBitmap,
            >,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ScaleSoftwareBitmap)(
                windows_core::Interface::as_raw(self),
                softwarebitmap.param().abi(),
                width,
                height,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn ScaleImageBuffer<P0>(
        &self,
        imagebuffer: P0,
        width: i32,
        height: i32,
    ) -> windows_core::Result<super::super::super::Graphics::Imaging::ImageBuffer>
    where
        P0: windows_core::Param<super::super::super::Graphics::Imaging::ImageBuffer>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ScaleImageBuffer)(
                windows_core::Interface::as_raw(self),
                imagebuffer.param().abi(),
                width,
                height,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MaxSupportedScaleFactor(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxSupportedScaleFactor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetReadyState() -> windows_core::Result<super::AIFeatureReadyState> {
        Self::IImageScalerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetReadyState)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn EnsureReadyAsync() -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<super::AIFeatureReadyResult, f64>,
    > {
        Self::IImageScalerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EnsureReadyAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateAsync() -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
        Self::IImageScalerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IImageScalerStatics<R, F: FnOnce(&IImageScalerStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<ImageScaler, IImageScalerStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ImageScaler {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IImageScaler>();
}
unsafe impl windows_core::Interface for ImageScaler {
    type Vtable = <IImageScaler as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IImageScaler as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ImageScaler {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.ImageScaler";
}
unsafe impl Send for ImageScaler {}
unsafe impl Sync for ImageScaler {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecognizedLine(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RecognizedLine,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl RecognizedLine {
    pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Text)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn BoundingBox(&self) -> windows_core::Result<RecognizedTextBoundingBox> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BoundingBox)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Words(&self) -> windows_core::Result<windows_core::Array<RecognizedWord>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Words)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<RecognizedWord>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn Style(&self) -> windows_core::Result<RecognizedLineStyle> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Style)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LineStyleConfidence(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LineStyleConfidence)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for RecognizedLine {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRecognizedLine>();
}
unsafe impl windows_core::Interface for RecognizedLine {
    type Vtable = <IRecognizedLine as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRecognizedLine as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RecognizedLine {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.RecognizedLine";
}
unsafe impl Send for RecognizedLine {}
unsafe impl Sync for RecognizedLine {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RecognizedLineStyle(pub i32);
impl RecognizedLineStyle {
    pub const Handwritten: Self = Self(0);
}
impl windows_core::imp::TypeKind for RecognizedLineStyle {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for RecognizedLineStyle {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.Imaging.RecognizedLineStyle;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.Imaging.RecognizedLineStyle",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecognizedText(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RecognizedText,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl RecognizedText {
    pub fn Lines(&self) -> windows_core::Result<windows_core::Array<RecognizedLine>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Lines)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<RecognizedLine>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn TextAngle(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TextAngle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for RecognizedText {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRecognizedText>();
}
unsafe impl windows_core::Interface for RecognizedText {
    type Vtable = <IRecognizedText as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRecognizedText as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RecognizedText {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.RecognizedText";
}
unsafe impl Send for RecognizedText {}
unsafe impl Sync for RecognizedText {}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RecognizedTextBoundingBox {
    pub BottomLeft: super::super::super::super::Windows::Foundation::Point,
    pub BottomRight: super::super::super::super::Windows::Foundation::Point,
    pub TopLeft: super::super::super::super::Windows::Foundation::Point,
    pub TopRight: super::super::super::super::Windows::Foundation::Point,
}
impl windows_core::imp::TypeKind for RecognizedTextBoundingBox {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for RecognizedTextBoundingBox {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.Windows.AI.Imaging.RecognizedTextBoundingBox;struct(Windows.Foundation.Point;f4;f4);struct(Windows.Foundation.Point;f4;f4);struct(Windows.Foundation.Point;f4;f4);struct(Windows.Foundation.Point;f4;f4))") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.Imaging.RecognizedTextBoundingBox",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecognizedWord(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    RecognizedWord,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl RecognizedWord {
    pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Text)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn BoundingBox(&self) -> windows_core::Result<RecognizedTextBoundingBox> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BoundingBox)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MatchConfidence(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MatchConfidence)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for RecognizedWord {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IRecognizedWord>();
}
unsafe impl windows_core::Interface for RecognizedWord {
    type Vtable = <IRecognizedWord as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IRecognizedWord as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for RecognizedWord {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.RecognizedWord";
}
unsafe impl Send for RecognizedWord {}
unsafe impl Sync for RecognizedWord {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextRecognizer(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TextRecognizer,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    TextRecognizer,
    super::super::super::super::Windows::Foundation::IClosable
);
impl TextRecognizer {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn RecognizeTextFromImageAsync<P0>(
        &self,
        imagebuffer: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<RecognizedText>>
    where
        P0: windows_core::Param<super::super::super::Graphics::Imaging::ImageBuffer>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RecognizeTextFromImageAsync)(
                windows_core::Interface::as_raw(self),
                imagebuffer.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Graphics_Imaging")]
    pub fn RecognizeTextFromImage<P0>(
        &self,
        imagebuffer: P0,
    ) -> windows_core::Result<RecognizedText>
    where
        P0: windows_core::Param<super::super::super::Graphics::Imaging::ImageBuffer>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RecognizeTextFromImage)(
                windows_core::Interface::as_raw(self),
                imagebuffer.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetReadyState() -> windows_core::Result<super::AIFeatureReadyState> {
        Self::ITextRecognizerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetReadyState)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn EnsureReadyAsync() -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<super::AIFeatureReadyResult, f64>,
    > {
        Self::ITextRecognizerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EnsureReadyAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateAsync() -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
        Self::ITextRecognizerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ITextRecognizerStatics<R, F: FnOnce(&ITextRecognizerStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<TextRecognizer, ITextRecognizerStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for TextRecognizer {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITextRecognizer>();
}
unsafe impl windows_core::Interface for TextRecognizer {
    type Vtable = <ITextRecognizer as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITextRecognizer as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TextRecognizer {
    const NAME: &'static str = "Microsoft.Windows.AI.Imaging.TextRecognizer";
}
unsafe impl Send for TextRecognizer {}
unsafe impl Sync for TextRecognizer {}
