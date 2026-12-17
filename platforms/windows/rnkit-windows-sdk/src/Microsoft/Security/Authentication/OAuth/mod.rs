#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthFailure(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AuthFailure,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AuthFailure {
    pub fn Error(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Error)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ErrorDescription(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ErrorDescription)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ErrorUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ErrorUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn State(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).State)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn AdditionalParams(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMapView<windows_core::HSTRING, windows_core::HSTRING>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalParams)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for AuthFailure {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAuthFailure>();
}
unsafe impl windows_core::Interface for AuthFailure {
    type Vtable = <IAuthFailure as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAuthFailure as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AuthFailure {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.AuthFailure";
}
unsafe impl Send for AuthFailure {}
unsafe impl Sync for AuthFailure {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthRequestParams(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AuthRequestParams,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AuthRequestParams {
    pub fn ResponseType(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResponseType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetResponseType(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetResponseType)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn ClientId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ClientId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetClientId(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetClientId)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn RedirectUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RedirectUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetRedirectUri<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetRedirectUri)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn State(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).State)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetState(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetState)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Scope(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Scope)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetScope(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetScope)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn CodeChallenge(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CodeChallenge)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetCodeChallenge(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCodeChallenge)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn CodeChallengeMethod(&self) -> windows_core::Result<CodeChallengeMethodKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CodeChallengeMethod)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCodeChallengeMethod(
        &self,
        value: CodeChallengeMethodKind,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCodeChallengeMethod)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AdditionalParams(
        &self,
    ) -> windows_core::Result<windows_collections::IMap<windows_core::HSTRING, windows_core::HSTRING>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalParams)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateInstance(
        responsetype: &windows_core::HSTRING,
        clientid: &windows_core::HSTRING,
    ) -> windows_core::Result<Self> {
        Self::IAuthRequestParamsFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(responsetype),
                core::mem::transmute_copy(clientid),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateInstance2<P2>(
        responsetype: &windows_core::HSTRING,
        clientid: &windows_core::HSTRING,
        redirecturi: P2,
    ) -> windows_core::Result<Self>
    where
        P2: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        Self::IAuthRequestParamsFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(responsetype),
                core::mem::transmute_copy(clientid),
                redirecturi.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateForAuthorizationCodeRequest(
        clientid: &windows_core::HSTRING,
    ) -> windows_core::Result<Self> {
        Self::IAuthRequestParamsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForAuthorizationCodeRequest)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(clientid),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateForAuthorizationCodeRequest2<P1>(
        clientid: &windows_core::HSTRING,
        redirecturi: P1,
    ) -> windows_core::Result<Self>
    where
        P1: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        Self::IAuthRequestParamsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForAuthorizationCodeRequest2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(clientid),
                redirecturi.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IAuthRequestParamsFactory<
        R,
        F: FnOnce(&IAuthRequestParamsFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            AuthRequestParams,
            IAuthRequestParamsFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IAuthRequestParamsStatics<
        R,
        F: FnOnce(&IAuthRequestParamsStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            AuthRequestParams,
            IAuthRequestParamsStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for AuthRequestParams {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAuthRequestParams>();
}
unsafe impl windows_core::Interface for AuthRequestParams {
    type Vtable = <IAuthRequestParams as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAuthRequestParams as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AuthRequestParams {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.AuthRequestParams";
}
unsafe impl Send for AuthRequestParams {}
unsafe impl Sync for AuthRequestParams {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthRequestResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AuthRequestResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AuthRequestResult {
    pub fn ResponseUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResponseUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Response(&self) -> windows_core::Result<AuthResponse> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Response)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Failure(&self) -> windows_core::Result<AuthFailure> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Failure)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for AuthRequestResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAuthRequestResult>();
}
unsafe impl windows_core::Interface for AuthRequestResult {
    type Vtable = <IAuthRequestResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAuthRequestResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AuthRequestResult {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.AuthRequestResult";
}
unsafe impl Send for AuthRequestResult {}
unsafe impl Sync for AuthRequestResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthResponse(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    AuthResponse,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl AuthResponse {
    pub fn State(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).State)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Code(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Code)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn AccessToken(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AccessToken)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn TokenType(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TokenType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ExpiresIn(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExpiresIn)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Scope(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Scope)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn AdditionalParams(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMapView<windows_core::HSTRING, windows_core::HSTRING>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalParams)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for AuthResponse {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IAuthResponse>();
}
unsafe impl windows_core::Interface for AuthResponse {
    type Vtable = <IAuthResponse as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IAuthResponse as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for AuthResponse {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.AuthResponse";
}
unsafe impl Send for AuthResponse {}
unsafe impl Sync for AuthResponse {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClientAuthentication(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    ClientAuthentication,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ClientAuthentication {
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
            ClientAuthentication,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    #[cfg(feature = "Web_Http_Headers")]
    pub fn Authorization(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::Web::Http::Headers::HttpCredentialsHeaderValue,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Authorization)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Web_Http_Headers")]
    pub fn SetAuthorization<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Web::Http::Headers::HttpCredentialsHeaderValue,
            >,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetAuthorization)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    #[cfg(feature = "Web_Http_Headers")]
    pub fn ProxyAuthorization(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::Web::Http::Headers::HttpCredentialsHeaderValue,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProxyAuthorization)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Web_Http_Headers")]
    pub fn SetProxyAuthorization<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Web::Http::Headers::HttpCredentialsHeaderValue,
            >,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetProxyAuthorization)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn AdditionalHeaders(
        &self,
    ) -> windows_core::Result<windows_collections::IMap<windows_core::HSTRING, windows_core::HSTRING>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalHeaders)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Web_Http_Headers")]
    pub fn CreateInstance<P0>(authorization: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Web::Http::Headers::HttpCredentialsHeaderValue,
            >,
    {
        Self::IClientAuthenticationFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                authorization.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateForBasicAuthorization(
        clientid: &windows_core::HSTRING,
        clientsecret: &windows_core::HSTRING,
    ) -> windows_core::Result<Self> {
        Self::IClientAuthenticationStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForBasicAuthorization)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(clientid),
                core::mem::transmute_copy(clientsecret),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "Web_Http_Headers")]
    fn IClientAuthenticationFactory<
        R,
        F: FnOnce(&IClientAuthenticationFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ClientAuthentication,
            IClientAuthenticationFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn IClientAuthenticationStatics<
        R,
        F: FnOnce(&IClientAuthenticationStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            ClientAuthentication,
            IClientAuthenticationStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for ClientAuthentication {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IClientAuthentication>();
}
unsafe impl windows_core::Interface for ClientAuthentication {
    type Vtable = <IClientAuthentication as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IClientAuthentication as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for ClientAuthentication {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.ClientAuthentication";
}
unsafe impl Send for ClientAuthentication {}
unsafe impl Sync for ClientAuthentication {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CodeChallengeMethodKind(pub i32);
impl CodeChallengeMethodKind {
    pub const None: Self = Self(0);
    pub const S256: Self = Self(1);
    pub const Plain: Self = Self(2);
}
impl windows_core::imp::TypeKind for CodeChallengeMethodKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CodeChallengeMethodKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Security.Authentication.OAuth.CodeChallengeMethodKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Security.Authentication.OAuth.CodeChallengeMethodKind",
    );
}
windows_core::imp::define_winrt_interface!(
    IAuthFailure,
    IAuthFailure_Vtbl,
    0xec55ed5f_0497_53cb_976b_abd146350175,
    b"Microsoft.Security.Authentication.OAuth.IAuthFailure"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAuthFailure_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Error: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ErrorDescription: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ErrorUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub State: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AdditionalParams: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAuthRequestParams,
    IAuthRequestParams_Vtbl,
    0xaac61e23_9155_551a_ac37_cdb2995f88d2,
    b"Microsoft.Security.Authentication.OAuth.IAuthRequestParams"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAuthRequestParams_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ResponseType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetResponseType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ClientId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetClientId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RedirectUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetRedirectUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub State: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Scope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetScope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CodeChallenge: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCodeChallenge: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CodeChallengeMethod: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CodeChallengeMethodKind,
    ) -> windows_core::HRESULT,
    pub SetCodeChallengeMethod: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CodeChallengeMethodKind,
    ) -> windows_core::HRESULT,
    pub AdditionalParams: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAuthRequestParamsFactory,
    IAuthRequestParamsFactory_Vtbl,
    0x539bdca7_bde4_5a63_85d1_33403f6e3452,
    b"Microsoft.Security.Authentication.OAuth.IAuthRequestParamsFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAuthRequestParamsFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateInstance2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAuthRequestParamsStatics,
    IAuthRequestParamsStatics_Vtbl,
    0x0befd4f0_6864_5bf4_bd8e_2f3bf98906b5,
    b"Microsoft.Security.Authentication.OAuth.IAuthRequestParamsStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAuthRequestParamsStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateForAuthorizationCodeRequest: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateForAuthorizationCodeRequest2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAuthRequestResult,
    IAuthRequestResult_Vtbl,
    0x10f8b804_04cf_5651_bd52_7da9346debc1,
    b"Microsoft.Security.Authentication.OAuth.IAuthRequestResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAuthRequestResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ResponseUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Response: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Failure: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IAuthResponse,
    IAuthResponse_Vtbl,
    0x5bc1fa62_fded_5769_9d40_ded1eea90d72,
    b"Microsoft.Security.Authentication.OAuth.IAuthResponse"
);
#[repr(C)]
#[doc(hidden)]
pub struct IAuthResponse_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub State: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Code: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AccessToken: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TokenType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExpiresIn: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Scope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AdditionalParams: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IClientAuthentication,
    IClientAuthentication_Vtbl,
    0xef99342d_d597_5eff_878a_8de0cb597172,
    b"Microsoft.Security.Authentication.OAuth.IClientAuthentication"
);
#[repr(C)]
#[doc(hidden)]
pub struct IClientAuthentication_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Web_Http_Headers")]
    pub Authorization: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Web_Http_Headers"))]
    Authorization: usize,
    #[cfg(feature = "Web_Http_Headers")]
    pub SetAuthorization: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Web_Http_Headers"))]
    SetAuthorization: usize,
    #[cfg(feature = "Web_Http_Headers")]
    pub ProxyAuthorization: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Web_Http_Headers"))]
    ProxyAuthorization: usize,
    #[cfg(feature = "Web_Http_Headers")]
    pub SetProxyAuthorization: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Web_Http_Headers"))]
    SetProxyAuthorization: usize,
    pub AdditionalHeaders: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IClientAuthenticationFactory,
    IClientAuthenticationFactory_Vtbl,
    0x0d50e9f5_c37f_57cc_b9ec_2b193b0f9cec,
    b"Microsoft.Security.Authentication.OAuth.IClientAuthenticationFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct IClientAuthenticationFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Web_Http_Headers")]
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Web_Http_Headers"))]
    CreateInstance: usize,
}
windows_core::imp::define_winrt_interface!(
    IClientAuthenticationStatics,
    IClientAuthenticationStatics_Vtbl,
    0x65613560_2b6f_52fd_a479_3a96624682ae,
    b"Microsoft.Security.Authentication.OAuth.IClientAuthenticationStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IClientAuthenticationStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateForBasicAuthorization: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IOAuth2ManagerStatics,
    IOAuth2ManagerStatics_Vtbl,
    0xac9d0dd1_c07e_5302_8150_199c7d343f57,
    b"Microsoft.Security.Authentication.OAuth.IOAuth2ManagerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct IOAuth2ManagerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI")]
    pub RequestAuthWithParamsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::UI::WindowId,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    RequestAuthWithParamsAsync: usize,
    pub CompleteAuthRequest: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub RequestTokenAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RequestTokenAsync2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITokenFailure,
    ITokenFailure_Vtbl,
    0x60f8d417_ea6a_51d2_8ad7_f0e5177aef0a,
    b"Microsoft.Security.Authentication.OAuth.ITokenFailure"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITokenFailure_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut TokenFailureKind,
    ) -> windows_core::HRESULT,
    pub ErrorCode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_core::HRESULT,
    ) -> windows_core::HRESULT,
    pub Error: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ErrorDescription: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ErrorUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Data_Json")]
    pub AdditionalParams: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Data_Json"))]
    AdditionalParams: usize,
}
windows_core::imp::define_winrt_interface!(
    ITokenRequestParams,
    ITokenRequestParams_Vtbl,
    0x49134dbc_aab5_5ba4_bcdf_950214d81182,
    b"Microsoft.Security.Authentication.OAuth.ITokenRequestParams"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITokenRequestParams_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GrantType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetGrantType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Code: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RedirectUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetRedirectUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CodeVerifier: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCodeVerifier: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ClientId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetClientId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Username: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetUsername: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Password: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPassword: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Scope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetScope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RefreshToken: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetRefreshToken: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AdditionalParams: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITokenRequestParamsFactory,
    ITokenRequestParamsFactory_Vtbl,
    0x2bf39c30_2f30_5788_98d2_a8ba622be809,
    b"Microsoft.Security.Authentication.OAuth.ITokenRequestParamsFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITokenRequestParamsFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITokenRequestParamsStatics,
    ITokenRequestParamsStatics_Vtbl,
    0x68b7af65_4381_5593_8820_f74a605b9f3b,
    b"Microsoft.Security.Authentication.OAuth.ITokenRequestParamsStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITokenRequestParamsStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateForAuthorizationCodeRequest: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateForClientCredentials: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateForExtension: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateForRefreshToken: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITokenRequestResult,
    ITokenRequestResult_Vtbl,
    0x35b31f77_f166_50df_a837_ec0460215166,
    b"Microsoft.Security.Authentication.OAuth.ITokenRequestResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITokenRequestResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Web_Http")]
    pub ResponseMessage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Web_Http"))]
    ResponseMessage: usize,
    pub Response: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Failure: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITokenResponse,
    ITokenResponse_Vtbl,
    0x9d9d8cd3_04b2_5df6_bfd2_e8a6859745da,
    b"Microsoft.Security.Authentication.OAuth.ITokenResponse"
);
#[repr(C)]
#[doc(hidden)]
pub struct ITokenResponse_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AccessToken: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TokenType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ExpiresIn:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub RefreshToken: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Scope: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Data_Json")]
    pub AdditionalParams: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Data_Json"))]
    AdditionalParams: usize,
}
pub struct OAuth2Manager;
impl OAuth2Manager {
    #[cfg(feature = "UI")]
    pub fn RequestAuthWithParamsAsync<P1, P2>(
        parentwindowid: super::super::super::UI::WindowId,
        authendpoint: P1,
        params: P2,
    ) -> windows_core::Result<windows_future::IAsyncOperation<AuthRequestResult>>
    where
        P1: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P2: windows_core::Param<AuthRequestParams>,
    {
        Self::IOAuth2ManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RequestAuthWithParamsAsync)(
                windows_core::Interface::as_raw(this),
                parentwindowid,
                authendpoint.param().abi(),
                params.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CompleteAuthRequest<P0>(responseuri: P0) -> windows_core::Result<bool>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        Self::IOAuth2ManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CompleteAuthRequest)(
                windows_core::Interface::as_raw(this),
                responseuri.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn RequestTokenAsync<P0, P1>(
        tokenendpoint: P0,
        params: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<TokenRequestResult>>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<TokenRequestParams>,
    {
        Self::IOAuth2ManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RequestTokenAsync)(
                windows_core::Interface::as_raw(this),
                tokenendpoint.param().abi(),
                params.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn RequestTokenAsync2<P0, P1, P2>(
        tokenendpoint: P0,
        params: P1,
        clientauth: P2,
    ) -> windows_core::Result<windows_future::IAsyncOperation<TokenRequestResult>>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
        P1: windows_core::Param<TokenRequestParams>,
        P2: windows_core::Param<ClientAuthentication>,
    {
        Self::IOAuth2ManagerStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RequestTokenAsync2)(
                windows_core::Interface::as_raw(this),
                tokenendpoint.param().abi(),
                params.param().abi(),
                clientauth.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn IOAuth2ManagerStatics<R, F: FnOnce(&IOAuth2ManagerStatics) -> windows_core::Result<R>>(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<OAuth2Manager, IOAuth2ManagerStatics> =
            windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeName for OAuth2Manager {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.OAuth2Manager";
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenFailure(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TokenFailure,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TokenFailure {
    pub fn Kind(&self) -> windows_core::Result<TokenFailureKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ErrorCode(&self) -> windows_core::Result<windows_core::HRESULT> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ErrorCode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Error(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Error)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ErrorDescription(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ErrorDescription)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ErrorUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ErrorUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Data_Json")]
    pub fn AdditionalParams(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMapView<
            windows_core::HSTRING,
            super::super::super::super::Windows::Data::Json::IJsonValue,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalParams)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for TokenFailure {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITokenFailure>();
}
unsafe impl windows_core::Interface for TokenFailure {
    type Vtable = <ITokenFailure as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITokenFailure as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TokenFailure {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.TokenFailure";
}
unsafe impl Send for TokenFailure {}
unsafe impl Sync for TokenFailure {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TokenFailureKind(pub i32);
impl TokenFailureKind {
    pub const ErrorResponse: Self = Self(0);
    pub const HttpFailure: Self = Self(1);
    pub const InvalidResponse: Self = Self(2);
}
impl windows_core::imp::TypeKind for TokenFailureKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for TokenFailureKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Security.Authentication.OAuth.TokenFailureKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Security.Authentication.OAuth.TokenFailureKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenRequestParams(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TokenRequestParams,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TokenRequestParams {
    pub fn GrantType(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GrantType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetGrantType(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetGrantType)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Code(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Code)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetCode(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCode)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn RedirectUri(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RedirectUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetRedirectUri<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetRedirectUri)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn CodeVerifier(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CodeVerifier)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetCodeVerifier(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCodeVerifier)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn ClientId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ClientId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetClientId(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetClientId)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Username(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Username)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetUsername(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetUsername)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Password(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Password)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetPassword(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPassword)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Scope(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Scope)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetScope(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetScope)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn RefreshToken(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RefreshToken)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetRefreshToken(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetRefreshToken)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AdditionalParams(
        &self,
    ) -> windows_core::Result<windows_collections::IMap<windows_core::HSTRING, windows_core::HSTRING>>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalParams)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateInstance(granttype: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::ITokenRequestParamsFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(granttype),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateForAuthorizationCodeRequest<P0>(authresponse: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<AuthResponse>,
    {
        Self::ITokenRequestParamsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForAuthorizationCodeRequest)(
                windows_core::Interface::as_raw(this),
                authresponse.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateForClientCredentials() -> windows_core::Result<Self> {
        Self::ITokenRequestParamsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForClientCredentials)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateForExtension<P0>(extensionuri: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::super::super::super::Windows::Foundation::Uri>,
    {
        Self::ITokenRequestParamsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForExtension)(
                windows_core::Interface::as_raw(this),
                extensionuri.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateForRefreshToken(
        refreshtoken: &windows_core::HSTRING,
    ) -> windows_core::Result<Self> {
        Self::ITokenRequestParamsStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateForRefreshToken)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(refreshtoken),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ITokenRequestParamsFactory<
        R,
        F: FnOnce(&ITokenRequestParamsFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            TokenRequestParams,
            ITokenRequestParamsFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ITokenRequestParamsStatics<
        R,
        F: FnOnce(&ITokenRequestParamsStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            TokenRequestParams,
            ITokenRequestParamsStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for TokenRequestParams {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITokenRequestParams>();
}
unsafe impl windows_core::Interface for TokenRequestParams {
    type Vtable = <ITokenRequestParams as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITokenRequestParams as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TokenRequestParams {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.TokenRequestParams";
}
unsafe impl Send for TokenRequestParams {}
unsafe impl Sync for TokenRequestParams {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenRequestResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TokenRequestResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TokenRequestResult {
    #[cfg(feature = "Web_Http")]
    pub fn ResponseMessage(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Web::Http::HttpResponseMessage>
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResponseMessage)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Response(&self) -> windows_core::Result<TokenResponse> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Response)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Failure(&self) -> windows_core::Result<TokenFailure> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Failure)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for TokenRequestResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITokenRequestResult>();
}
unsafe impl windows_core::Interface for TokenRequestResult {
    type Vtable = <ITokenRequestResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITokenRequestResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TokenRequestResult {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.TokenRequestResult";
}
unsafe impl Send for TokenRequestResult {}
unsafe impl Sync for TokenRequestResult {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenResponse(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    TokenResponse,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl TokenResponse {
    pub fn AccessToken(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AccessToken)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn TokenType(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TokenType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ExpiresIn(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExpiresIn)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RefreshToken(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RefreshToken)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Scope(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Scope)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    #[cfg(feature = "Data_Json")]
    pub fn AdditionalParams(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMapView<
            windows_core::HSTRING,
            super::super::super::super::Windows::Data::Json::IJsonValue,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalParams)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for TokenResponse {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ITokenResponse>();
}
unsafe impl windows_core::Interface for TokenResponse {
    type Vtable = <ITokenResponse as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ITokenResponse as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for TokenResponse {
    const NAME: &'static str = "Microsoft.Security.Authentication.OAuth.TokenResponse";
}
unsafe impl Send for TokenResponse {}
unsafe impl Sync for TokenResponse {}
