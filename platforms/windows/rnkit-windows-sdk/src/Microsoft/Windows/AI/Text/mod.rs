#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConversationItem(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ConversationItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ConversationItem {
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
            ConversationItem,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Participant(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Participant)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetParticipant(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetParticipant)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Message(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Message)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetMessage(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMessage)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for ConversationItem {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IConversationItem>();
}
unsafe impl windows_core::Interface for ConversationItem {
    type Vtable = <IConversationItem as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IConversationItem as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ConversationItem {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.ConversationItem";
}
unsafe impl Send for ConversationItem {}
unsafe impl Sync for ConversationItem {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConversationSummaryOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ConversationSummaryOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ConversationSummaryOptions {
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
            ConversationSummaryOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn InputKind(&self) -> windows_core::Result<InputKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InputKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInputKind(&self, value: InputKind) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInputKind)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IncludeMessageCitations(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IncludeMessageCitations)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIncludeMessageCitations(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIncludeMessageCitations)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IncludeParticipantAttribution(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IncludeParticipantAttribution)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIncludeParticipantAttribution(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIncludeParticipantAttribution)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MaxKeyPoints(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxKeyPoints)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMaxKeyPoints(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMaxKeyPoints)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Language(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Language)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetLanguage(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetLanguage)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for ConversationSummaryOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IConversationSummaryOptions>();
}
unsafe impl windows_core::Interface for ConversationSummaryOptions {
    type Vtable = <IConversationSummaryOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IConversationSummaryOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ConversationSummaryOptions {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.ConversationSummaryOptions";
}
unsafe impl Send for ConversationSummaryOptions {}
unsafe impl Sync for ConversationSummaryOptions {}
windows_core::imp::define_winrt_interface!(
    IConversationItem,
    IConversationItem_Vtbl,
    0x957b0b85_4d7e_5788_baae_af7cf256bb8e,
    b"Microsoft.Windows.AI.Text.IConversationItem"
);
#[repr(C)]
#[doc(hidden)]
pub struct IConversationItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Participant: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetParticipant: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Message: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetMessage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IConversationSummaryOptions,
    IConversationSummaryOptions_Vtbl,
    0x360bce9f_fd14_5d0e_bd24_fd78ed3038e6,
    b"Microsoft.Windows.AI.Text.IConversationSummaryOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct IConversationSummaryOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub InputKind:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut InputKind) -> windows_core::HRESULT,
    pub SetInputKind:
        unsafe extern "system" fn(*mut core::ffi::c_void, InputKind) -> windows_core::HRESULT,
    pub IncludeMessageCitations:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIncludeMessageCitations:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IncludeParticipantAttribution:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIncludeParticipantAttribution:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub MaxKeyPoints:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetMaxKeyPoints:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub Language: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetLanguage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ILanguageModel,
    ILanguageModel_Vtbl,
    0x6331c629_8c86_5bfe_8c4e_9ca5573cc14b,
    b"Microsoft.Windows.AI.Text.ILanguageModel"
);
#[repr(C)]
#[doc(hidden)]
pub struct ILanguageModel_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ILanguageModel2,
    ILanguageModel2_Vtbl,
    0x653b714e_f9b3_51cb_954f_5ea58f63ab89,
    b"Microsoft.Windows.AI.Text.ILanguageModel2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ILanguageModel2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GenerateResponseAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GenerateResponseAsync2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GenerateResponseAsync3: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Windows_AI_Foundation")]
    pub GenerateResponseFromEmbeddingsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_AI_Foundation"))]
    GenerateResponseFromEmbeddingsAsync: usize,
    #[cfg(feature = "Windows_AI_Foundation")]
    pub GenerateResponseFromEmbeddingsAsync2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_AI_Foundation"))]
    GenerateResponseFromEmbeddingsAsync2: usize,
    #[cfg(feature = "Windows_AI_Foundation")]
    pub GenerateResponseFromEmbeddingsAsync3: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_AI_Foundation"))]
    GenerateResponseFromEmbeddingsAsync3: usize,
    pub GenerateEmbeddingVectors: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Windows_AI_ContentSafety")]
    pub GenerateEmbeddingVectors2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_AI_ContentSafety"))]
    GenerateEmbeddingVectors2: usize,
    pub GetUsablePromptLength: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut u64,
    ) -> windows_core::HRESULT,
    pub GetUsablePromptLength2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut u64,
    ) -> windows_core::HRESULT,
    pub GetVectorSpaceId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::GUID,
    ) -> windows_core::HRESULT,
    pub CreateContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateContext2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Windows_AI_ContentSafety")]
    pub CreateContext3: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_AI_ContentSafety"))]
    CreateContext3: usize,
}
windows_core::imp::define_winrt_interface!(
    ILanguageModelContext,
    ILanguageModelContext_Vtbl,
    0x518b305c_7b69_5a33_8129_d47d6b8eec4e,
    b"Microsoft.Windows.AI.Text.ILanguageModelContext"
);
#[repr(C)]
#[doc(hidden)]
pub struct ILanguageModelContext_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ILanguageModelEmbeddingVectorResult,
    ILanguageModelEmbeddingVectorResult_Vtbl,
    0x4dbdb154_ee3c_56f6_a40b_413e95bd5acb,
    b"Microsoft.Windows.AI.Text.ILanguageModelEmbeddingVectorResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct ILanguageModelEmbeddingVectorResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Windows_AI_Foundation")]
    pub EmbeddingVectors: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_AI_Foundation"))]
    EmbeddingVectors: usize,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut LanguageModelResponseStatus,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ILanguageModelOptions,
    ILanguageModelOptions_Vtbl,
    0x7f380003_5a09_5f1f_afb0_aa483e3670cc,
    b"Microsoft.Windows.AI.Text.ILanguageModelOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct ILanguageModelOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Temperature:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetTemperature:
        unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub TopP: unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> windows_core::HRESULT,
    pub SetTopP: unsafe extern "system" fn(*mut core::ffi::c_void, f32) -> windows_core::HRESULT,
    pub TopK: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetTopK: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    #[cfg(feature = "Windows_AI_ContentSafety")]
    pub ContentFilterOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_AI_ContentSafety"))]
    ContentFilterOptions: usize,
    #[cfg(feature = "Windows_AI_ContentSafety")]
    pub SetContentFilterOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Windows_AI_ContentSafety"))]
    SetContentFilterOptions: usize,
}
windows_core::imp::define_winrt_interface!(
    ILanguageModelResponseResult,
    ILanguageModelResponseResult_Vtbl,
    0x3a256fff_a426_5d3b_8e4b_3ac84162471e,
    b"Microsoft.Windows.AI.Text.ILanguageModelResponseResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct ILanguageModelResponseResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Text: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut LanguageModelResponseStatus,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ILanguageModelStatics,
    ILanguageModelStatics_Vtbl,
    0x8f18f9af_6095_553b_8d9d_6bcc98026546,
    b"Microsoft.Windows.AI.Text.ILanguageModelStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct ILanguageModelStatics_Vtbl {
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
    ITextRewriter,
    ITextRewriter_Vtbl,
    0xeb1e7cf0_e110_506c_b0ea_7a288d8e7778,
    b"Microsoft.Windows.AI.Text.ITextRewriter"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextRewriter_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RewriteAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextRewriter2,
    ITextRewriter2_Vtbl,
    0x7937d261_13ce_5b24_b17c_fe5cd0be23b6,
    b"Microsoft.Windows.AI.Text.ITextRewriter2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextRewriter2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RewriteAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        TextRewriteTone,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextRewriter3,
    ITextRewriter3_Vtbl,
    0x622eb80a_ed1a_5525_80d8_c6e80236a195,
    b"Microsoft.Windows.AI.Text.ITextRewriter3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextRewriter3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RewriteCustomAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextRewriterFactory,
    ITextRewriterFactory_Vtbl,
    0xf452e60d_ef50_5bc9_b483_217d5b4e7151,
    b"Microsoft.Windows.AI.Text.ITextRewriterFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextRewriterFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextSummarizer,
    ITextSummarizer_Vtbl,
    0xeef548c5_d7bc_50be_a8ab_29e241b78bd1,
    b"Microsoft.Windows.AI.Text.ITextSummarizer"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextSummarizer_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SummarizeAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SummarizeParagraphAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextSummarizer2,
    ITextSummarizer2_Vtbl,
    0x9e20797d_1ff6_5295_8cb6_d48fb8ba483b,
    b"Microsoft.Windows.AI.Text.ITextSummarizer2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextSummarizer2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SummarizeConversationAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextSummarizer3,
    ITextSummarizer3_Vtbl,
    0x493d32b9_dbc9_5d4b_802f_90473850500e,
    b"Microsoft.Windows.AI.Text.ITextSummarizer3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextSummarizer3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPromptLargerThanContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *const ConversationItem,
        *mut core::ffi::c_void,
        *mut u64,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextSummarizer4,
    ITextSummarizer4_Vtbl,
    0x5b7a28c0_7777_52e5_9934_b95b514cf535,
    b"Microsoft.Windows.AI.Text.ITextSummarizer4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextSummarizer4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPromptLargerThanContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut u64,
        *mut bool,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextSummarizerFactory,
    ITextSummarizerFactory_Vtbl,
    0xb6a75913_4a1e_59e7_856a_ae7ab2383864,
    b"Microsoft.Windows.AI.Text.ITextSummarizerFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextSummarizerFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextToTableConverter,
    ITextToTableConverter_Vtbl,
    0xa008d9ad_25ce_5a6b_9ceb_d8e95d04e10b,
    b"Microsoft.Windows.AI.Text.ITextToTableConverter"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextToTableConverter_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ConvertAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextToTableConverterFactory,
    ITextToTableConverterFactory_Vtbl,
    0xbb84cbb5_19c8_5857_b65d_705aa1486404,
    b"Microsoft.Windows.AI.Text.ITextToTableConverterFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextToTableConverterFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextToTableResponseResult,
    ITextToTableResponseResult_Vtbl,
    0x391fbf11_59cd_575d_834a_9ef823116f98,
    b"Microsoft.Windows.AI.Text.ITextToTableResponseResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextToTableResponseResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetRows: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Status: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut LanguageModelResponseStatus,
    ) -> windows_core::HRESULT,
    pub ExtendedError: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITextToTableRow,
    ITextToTableRow_Vtbl,
    0x036294fe_e53c_5e66_93d2_7c92338db881,
    b"Microsoft.Windows.AI.Text.ITextToTableRow"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITextToTableRow_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetColumns: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct InputKind(pub i32);
impl InputKind {
    pub const GeneralConversation: Self = Self(0);
    pub const Email: Self = Self(1);
}
impl windows_core::imp::TypeKind for InputKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for InputKind {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Microsoft.Windows.AI.Text.InputKind;i4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.Windows.AI.Text.InputKind");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LanguageModel(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    LanguageModel,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    LanguageModel,
    super::super::super::super::Windows::Foundation::IClosable
);
impl LanguageModel {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn GenerateResponseAsync(
        &self,
        prompt: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    > {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerateResponseAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(prompt),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GenerateResponseAsync2<P1>(
        &self,
        prompt: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    >
    where
        P1: windows_core::Param<LanguageModelOptions>,
    {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerateResponseAsync2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(prompt),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GenerateResponseAsync3<P0, P2>(
        &self,
        context: P0,
        prompt: &windows_core::HSTRING,
        options: P2,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    >
    where
        P0: windows_core::Param<LanguageModelContext>,
        P2: windows_core::Param<LanguageModelOptions>,
    {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerateResponseAsync3)(
                windows_core::Interface::as_raw(this),
                context.param().abi(),
                core::mem::transmute_copy(prompt),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Windows_AI_Foundation")]
    pub fn GenerateResponseFromEmbeddingsAsync<P0>(
        &self,
        promptembedding: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    >
    where
        P0: windows_core::Param<windows_collections::IIterable<super::Foundation::EmbeddingVector>>,
    {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerateResponseFromEmbeddingsAsync)(
                windows_core::Interface::as_raw(this),
                promptembedding.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Windows_AI_Foundation")]
    pub fn GenerateResponseFromEmbeddingsAsync2<P0, P1>(
        &self,
        promptembedding: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    >
    where
        P0: windows_core::Param<windows_collections::IIterable<super::Foundation::EmbeddingVector>>,
        P1: windows_core::Param<LanguageModelOptions>,
    {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerateResponseFromEmbeddingsAsync2)(
                windows_core::Interface::as_raw(this),
                promptembedding.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Windows_AI_Foundation")]
    pub fn GenerateResponseFromEmbeddingsAsync3<P0, P1, P2>(
        &self,
        context: P0,
        promptembedding: P1,
        options: P2,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    >
    where
        P0: windows_core::Param<LanguageModelContext>,
        P1: windows_core::Param<windows_collections::IIterable<super::Foundation::EmbeddingVector>>,
        P2: windows_core::Param<LanguageModelOptions>,
    {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerateResponseFromEmbeddingsAsync3)(
                windows_core::Interface::as_raw(this),
                context.param().abi(),
                promptembedding.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GenerateEmbeddingVectors(
        &self,
        prompt: &windows_core::HSTRING,
    ) -> windows_core::Result<LanguageModelEmbeddingVectorResult> {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerateEmbeddingVectors)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(prompt),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Windows_AI_ContentSafety")]
    pub fn GenerateEmbeddingVectors2<P1>(
        &self,
        prompt: &windows_core::HSTRING,
        contentfilteroptions: P1,
    ) -> windows_core::Result<LanguageModelEmbeddingVectorResult>
    where
        P1: windows_core::Param<super::ContentSafety::ContentFilterOptions>,
    {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GenerateEmbeddingVectors2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(prompt),
                contentfilteroptions.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetUsablePromptLength(
        &self,
        prompt: &windows_core::HSTRING,
    ) -> windows_core::Result<u64> {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetUsablePromptLength)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(prompt),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetUsablePromptLength2<P0>(
        &self,
        context: P0,
        prompt: &windows_core::HSTRING,
    ) -> windows_core::Result<u64>
    where
        P0: windows_core::Param<LanguageModelContext>,
    {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetUsablePromptLength2)(
                windows_core::Interface::as_raw(this),
                context.param().abi(),
                core::mem::transmute_copy(prompt),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetVectorSpaceId(&self) -> windows_core::Result<windows_core::GUID> {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetVectorSpaceId)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CreateContext(&self) -> windows_core::Result<LanguageModelContext> {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateContext)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateContext2(
        &self,
        systemprompt: &windows_core::HSTRING,
    ) -> windows_core::Result<LanguageModelContext> {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateContext2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(systemprompt),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Windows_AI_ContentSafety")]
    pub fn CreateContext3<P1>(
        &self,
        systemprompt: &windows_core::HSTRING,
        contentfilteroptions: P1,
    ) -> windows_core::Result<LanguageModelContext>
    where
        P1: windows_core::Param<super::ContentSafety::ContentFilterOptions>,
    {
        let this = &windows_core::Interface::cast::<ILanguageModel2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateContext3)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(systemprompt),
                contentfilteroptions.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetReadyState() -> windows_core::Result<super::AIFeatureReadyState> {
        Self::ILanguageModelStatics(|this| unsafe {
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
        Self::ILanguageModelStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EnsureReadyAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateAsync() -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
        Self::ILanguageModelStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ILanguageModelStatics<R, F: FnOnce(&ILanguageModelStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<LanguageModel, ILanguageModelStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for LanguageModel {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ILanguageModel>();
}
unsafe impl windows_core::Interface for LanguageModel {
    type Vtable = <ILanguageModel as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ILanguageModel as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for LanguageModel {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.LanguageModel";
}
unsafe impl Send for LanguageModel {}
unsafe impl Sync for LanguageModel {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LanguageModelContext(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    LanguageModelContext,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    LanguageModelContext,
    super::super::super::super::Windows::Foundation::IClosable
);
impl LanguageModelContext {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
}
impl windows_core::RuntimeType for LanguageModelContext {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ILanguageModelContext>();
}
unsafe impl windows_core::Interface for LanguageModelContext {
    type Vtable = <ILanguageModelContext as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ILanguageModelContext as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for LanguageModelContext {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.LanguageModelContext";
}
unsafe impl Send for LanguageModelContext {}
unsafe impl Sync for LanguageModelContext {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LanguageModelEmbeddingVectorResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    LanguageModelEmbeddingVectorResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl LanguageModelEmbeddingVectorResult {
    #[cfg(feature = "Windows_AI_Foundation")]
    pub fn EmbeddingVectors(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<super::Foundation::EmbeddingVector>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EmbeddingVectors)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Status(&self) -> windows_core::Result<LanguageModelResponseStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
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
}
impl windows_core::RuntimeType for LanguageModelEmbeddingVectorResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ILanguageModelEmbeddingVectorResult>();
}
unsafe impl windows_core::Interface for LanguageModelEmbeddingVectorResult {
    type Vtable = <ILanguageModelEmbeddingVectorResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ILanguageModelEmbeddingVectorResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for LanguageModelEmbeddingVectorResult {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.LanguageModelEmbeddingVectorResult";
}
unsafe impl Send for LanguageModelEmbeddingVectorResult {}
unsafe impl Sync for LanguageModelEmbeddingVectorResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LanguageModelOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    LanguageModelOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl LanguageModelOptions {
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
            LanguageModelOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn Temperature(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Temperature)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTemperature(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTemperature)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TopP(&self) -> windows_core::Result<f32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TopP)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTopP(&self, value: f32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopP)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TopK(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TopK)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTopK(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTopK)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    #[cfg(feature = "Windows_AI_ContentSafety")]
    pub fn ContentFilterOptions(
        &self,
    ) -> windows_core::Result<super::ContentSafety::ContentFilterOptions> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContentFilterOptions)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Windows_AI_ContentSafety")]
    pub fn SetContentFilterOptions<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::ContentSafety::ContentFilterOptions>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetContentFilterOptions)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for LanguageModelOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ILanguageModelOptions>();
}
unsafe impl windows_core::Interface for LanguageModelOptions {
    type Vtable = <ILanguageModelOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ILanguageModelOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for LanguageModelOptions {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.LanguageModelOptions";
}
unsafe impl Send for LanguageModelOptions {}
unsafe impl Sync for LanguageModelOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LanguageModelResponseResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    LanguageModelResponseResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl LanguageModelResponseResult {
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
    pub fn Status(&self) -> windows_core::Result<LanguageModelResponseStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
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
}
impl windows_core::RuntimeType for LanguageModelResponseResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ILanguageModelResponseResult>();
}
unsafe impl windows_core::Interface for LanguageModelResponseResult {
    type Vtable = <ILanguageModelResponseResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ILanguageModelResponseResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for LanguageModelResponseResult {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.LanguageModelResponseResult";
}
unsafe impl Send for LanguageModelResponseResult {}
unsafe impl Sync for LanguageModelResponseResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LanguageModelResponseStatus(pub i32);
impl LanguageModelResponseStatus {
    pub const Complete: Self = Self(0);
    pub const InProgress: Self = Self(1);
    pub const BlockedByPolicy: Self = Self(2);
    pub const PromptLargerThanContext: Self = Self(3);
    pub const PromptBlockedByContentModeration: Self = Self(4);
    pub const ResponseBlockedByContentModeration: Self = Self(5);
    pub const Error: Self = Self(6);
}
impl windows_core::imp::TypeKind for LanguageModelResponseStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for LanguageModelResponseStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.Text.LanguageModelResponseStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Windows.AI.Text.LanguageModelResponseStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TextRewriteTone(pub i32);
impl TextRewriteTone {
    pub const Default: Self = Self(0);
    pub const General: Self = Self(1);
    pub const Casual: Self = Self(2);
    pub const Concise: Self = Self(3);
    pub const Formal: Self = Self(4);
}
impl windows_core::imp::TypeKind for TextRewriteTone {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for TextRewriteTone {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Windows.AI.Text.TextRewriteTone;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.Windows.AI.Text.TextRewriteTone");
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextRewriter(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TextRewriter,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TextRewriter {
    pub fn RewriteAsync(
        &self,
        text: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RewriteAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(text),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RewriteAsync2(
        &self,
        text: &windows_core::HSTRING,
        tone: TextRewriteTone,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    > {
        let this = &windows_core::Interface::cast::<ITextRewriter2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RewriteAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(text),
                tone,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RewriteCustomAsync(
        &self,
        text: &windows_core::HSTRING,
        customtone: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    > {
        let this = &windows_core::Interface::cast::<ITextRewriter3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RewriteCustomAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(text),
                core::mem::transmute_copy(customtone),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateInstance<P0>(languagemodel: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<LanguageModel>,
    {
        Self::ITextRewriterFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                languagemodel.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ITextRewriterFactory<R, F: FnOnce(&ITextRewriterFactory) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<TextRewriter, ITextRewriterFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for TextRewriter {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITextRewriter>();
}
unsafe impl windows_core::Interface for TextRewriter {
    type Vtable = <ITextRewriter as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITextRewriter as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TextRewriter {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.TextRewriter";
}
unsafe impl Send for TextRewriter {}
unsafe impl Sync for TextRewriter {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextSummarizer(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TextSummarizer,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TextSummarizer {
    pub fn SummarizeAsync(
        &self,
        text: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SummarizeAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(text),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SummarizeParagraphAsync(
        &self,
        text: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SummarizeParagraphAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(text),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SummarizeConversationAsync<P0, P1>(
        &self,
        messages: P0,
        options: P1,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            LanguageModelResponseResult,
            windows_core::HSTRING,
        >,
    >
    where
        P0: windows_core::Param<windows_collections::IVectorView<ConversationItem>>,
        P1: windows_core::Param<ConversationSummaryOptions>,
    {
        let this = &windows_core::Interface::cast::<ITextSummarizer2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SummarizeConversationAsync)(
                windows_core::Interface::as_raw(this),
                messages.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsPromptLargerThanContext<P1>(
        &self,
        messages: &[Option<ConversationItem>],
        options: P1,
        cutoffposition: &mut u64,
    ) -> windows_core::Result<bool>
    where
        P1: windows_core::Param<ConversationSummaryOptions>,
    {
        let this = &windows_core::Interface::cast::<ITextSummarizer3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPromptLargerThanContext)(
                windows_core::Interface::as_raw(this),
                messages.len().try_into().unwrap(),
                messages.as_ptr().cast(),
                options.param().abi(),
                cutoffposition,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsPromptLargerThanContext2(
        &self,
        text: &windows_core::HSTRING,
        cutoffposition: &mut u64,
    ) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ITextSummarizer4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPromptLargerThanContext)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(text),
                cutoffposition,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CreateInstance<P0>(languagemodel: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<LanguageModel>,
    {
        Self::ITextSummarizerFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                languagemodel.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ITextSummarizerFactory<R, F: FnOnce(&ITextSummarizerFactory) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<TextSummarizer, ITextSummarizerFactory> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for TextSummarizer {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITextSummarizer>();
}
unsafe impl windows_core::Interface for TextSummarizer {
    type Vtable = <ITextSummarizer as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITextSummarizer as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TextSummarizer {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.TextSummarizer";
}
unsafe impl Send for TextSummarizer {}
unsafe impl Sync for TextSummarizer {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextToTableConverter(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TextToTableConverter,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TextToTableConverter {
    pub fn ConvertAsync(
        &self,
        text: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperationWithProgress<
            TextToTableResponseResult,
            windows_core::HSTRING,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ConvertAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(text),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateInstance<P0>(languagemodel: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<LanguageModel>,
    {
        Self::ITextToTableConverterFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                languagemodel.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ITextToTableConverterFactory<
        R,
        F: FnOnce(&ITextToTableConverterFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            TextToTableConverter,
            ITextToTableConverterFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for TextToTableConverter {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITextToTableConverter>();
}
unsafe impl windows_core::Interface for TextToTableConverter {
    type Vtable = <ITextToTableConverter as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITextToTableConverter as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TextToTableConverter {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.TextToTableConverter";
}
unsafe impl Send for TextToTableConverter {}
unsafe impl Sync for TextToTableConverter {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextToTableResponseResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TextToTableResponseResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TextToTableResponseResult {
    pub fn GetRows(&self) -> windows_core::Result<windows_core::Array<TextToTableRow>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetRows)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<TextToTableRow>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn Status(&self) -> windows_core::Result<LanguageModelResponseStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Status)(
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
}
impl windows_core::RuntimeType for TextToTableResponseResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITextToTableResponseResult>();
}
unsafe impl windows_core::Interface for TextToTableResponseResult {
    type Vtable = <ITextToTableResponseResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITextToTableResponseResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TextToTableResponseResult {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.TextToTableResponseResult";
}
unsafe impl Send for TextToTableResponseResult {}
unsafe impl Sync for TextToTableResponseResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextToTableRow(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TextToTableRow,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TextToTableRow {
    pub fn GetColumns(&self) -> windows_core::Result<windows_core::Array<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetColumns)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<windows_core::HSTRING>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
}
impl windows_core::RuntimeType for TextToTableRow {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITextToTableRow>();
}
unsafe impl windows_core::Interface for TextToTableRow {
    type Vtable = <ITextToTableRow as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITextToTableRow as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TextToTableRow {
    const NAME: &'static str = "Microsoft.Windows.AI.Text.TextToTableRow";
}
unsafe impl Send for TextToTableRow {}
unsafe impl Sync for TextToTableRow {}
