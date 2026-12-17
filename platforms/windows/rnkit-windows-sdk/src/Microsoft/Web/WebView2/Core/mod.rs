#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2 {
    pub fn Settings(&self) -> windows_core::Result<CoreWebView2Settings> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Settings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Source(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Source)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn BrowserProcessId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BrowserProcessId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CanGoBack(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CanGoBack)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CanGoForward(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CanGoForward)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DocumentTitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DocumentTitle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ContainsFullScreenElement(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContainsFullScreenElement)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn NavigationStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2NavigationStartingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NavigationStartingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NavigationStarting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNavigationStarting,
            ))
        }
    }
    pub fn ContentLoading<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2ContentLoadingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ContentLoadingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ContentLoading)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveContentLoading,
            ))
        }
    }
    pub fn SourceChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2SourceChangedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2SourceChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).SourceChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveSourceChanged,
            ))
        }
    }
    pub fn HistoryChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).HistoryChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveHistoryChanged,
            ))
        }
    }
    pub fn NavigationCompleted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2NavigationCompletedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NavigationCompletedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NavigationCompleted)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNavigationCompleted,
            ))
        }
    }
    pub fn FrameNavigationStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2NavigationStartingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NavigationStartingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).FrameNavigationStarting)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveFrameNavigationStarting,
            ))
        }
    }
    pub fn FrameNavigationCompleted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2NavigationCompletedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NavigationCompletedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).FrameNavigationCompleted)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveFrameNavigationCompleted,
            ))
        }
    }
    pub fn ScriptDialogOpening<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2ScriptDialogOpeningEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ScriptDialogOpeningEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ScriptDialogOpening)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveScriptDialogOpening,
            ))
        }
    }
    pub fn PermissionRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2PermissionRequestedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2PermissionRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PermissionRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePermissionRequested,
            ))
        }
    }
    pub fn ProcessFailed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2ProcessFailedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ProcessFailedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ProcessFailed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveProcessFailed,
            ))
        }
    }
    pub fn WebMessageReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2WebMessageReceivedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2WebMessageReceivedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).WebMessageReceived)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveWebMessageReceived,
            ))
        }
    }
    pub fn NewWindowRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2NewWindowRequestedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NewWindowRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NewWindowRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNewWindowRequested,
            ))
        }
    }
    pub fn DocumentTitleChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).DocumentTitleChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDocumentTitleChanged,
            ))
        }
    }
    pub fn ContainsFullScreenElementChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ContainsFullScreenElementChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveContainsFullScreenElementChanged,
            ))
        }
    }
    pub fn WebResourceRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2WebResourceRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2WebResourceRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).WebResourceRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveWebResourceRequested,
            ))
        }
    }
    pub fn WindowCloseRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).WindowCloseRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveWindowCloseRequested,
            ))
        }
    }
    pub fn Navigate(&self, uri: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Navigate)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(uri),
            )
            .ok()
        }
    }
    pub fn NavigateToString(
        &self,
        htmlcontent: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).NavigateToString)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(htmlcontent),
            )
            .ok()
        }
    }
    pub fn AddScriptToExecuteOnDocumentCreatedAsync(
        &self,
        javascript: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AddScriptToExecuteOnDocumentCreatedAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(javascript),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RemoveScriptToExecuteOnDocumentCreated(
        &self,
        id: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveScriptToExecuteOnDocumentCreated)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(id),
            )
            .ok()
        }
    }
    pub fn ExecuteScriptAsync(
        &self,
        javascript: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ExecuteScriptAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(javascript),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn CapturePreviewAsync<P1>(
        &self,
        imageformat: CoreWebView2CapturePreviewImageFormat,
        imagestream: P1,
    ) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P1: windows_core::Param<
                super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
            >,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CapturePreviewAsync)(
                windows_core::Interface::as_raw(self),
                imageformat,
                imagestream.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Reload(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Reload)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn PostWebMessageAsJson(
        &self,
        webmessageasjson: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).PostWebMessageAsJson)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(webmessageasjson),
            )
            .ok()
        }
    }
    pub fn PostWebMessageAsString(
        &self,
        webmessageasstring: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).PostWebMessageAsString)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(webmessageasstring),
            )
            .ok()
        }
    }
    pub fn CallDevToolsProtocolMethodAsync(
        &self,
        methodname: &windows_core::HSTRING,
        parametersasjson: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CallDevToolsProtocolMethodAsync)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(methodname),
                core::mem::transmute_copy(parametersasjson),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GoBack(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).GoBack)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn GoForward(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).GoForward)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn GetDevToolsProtocolEventReceiver(
        &self,
        eventname: &windows_core::HSTRING,
    ) -> windows_core::Result<CoreWebView2DevToolsProtocolEventReceiver> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDevToolsProtocolEventReceiver)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(eventname),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Stop(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Stop)(windows_core::Interface::as_raw(self)).ok()
        }
    }
    pub fn AddHostObjectToScript<P1>(
        &self,
        name: &windows_core::HSTRING,
        rawobject: P1,
    ) -> windows_core::Result<()>
    where
        P1: windows_core::Param<windows_core::IInspectable>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).AddHostObjectToScript)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                rawobject.param().abi(),
            )
            .ok()
        }
    }
    pub fn RemoveHostObjectFromScript(
        &self,
        name: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveHostObjectFromScript)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
            )
            .ok()
        }
    }
    pub fn OpenDevToolsWindow(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).OpenDevToolsWindow)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn AddWebResourceRequestedFilter(
        &self,
        uri: &windows_core::HSTRING,
        resourcecontext: CoreWebView2WebResourceContext,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).AddWebResourceRequestedFilter)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(uri),
                resourcecontext,
            )
            .ok()
        }
    }
    pub fn RemoveWebResourceRequestedFilter(
        &self,
        uri: &windows_core::HSTRING,
        resourcecontext: CoreWebView2WebResourceContext,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveWebResourceRequestedFilter)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(uri),
                resourcecontext,
            )
            .ok()
        }
    }
    pub fn BasicAuthenticationRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2BasicAuthenticationRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_10>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2BasicAuthenticationRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).BasicAuthenticationRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveBasicAuthenticationRequested,
            ))
        }
    }
    pub fn ContextMenuRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2ContextMenuRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_11>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ContextMenuRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ContextMenuRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveContextMenuRequested,
            ))
        }
    }
    pub fn CallDevToolsProtocolMethodForSessionAsync(
        &self,
        sessionid: &windows_core::HSTRING,
        methodname: &windows_core::HSTRING,
        parametersasjson: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_11>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CallDevToolsProtocolMethodForSessionAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(sessionid),
                core::mem::transmute_copy(methodname),
                core::mem::transmute_copy(parametersasjson),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn StatusBarText(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_12>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).StatusBarText)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn StatusBarTextChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_12>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).StatusBarTextChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveStatusBarTextChanged,
            ))
        }
    }
    pub fn Profile(&self) -> windows_core::Result<CoreWebView2Profile> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_13>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Profile)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ServerCertificateErrorDetected<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2ServerCertificateErrorDetectedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_14>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ServerCertificateErrorDetectedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ServerCertificateErrorDetected)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveServerCertificateErrorDetected,
            ))
        }
    }
    pub fn ClearServerCertificateErrorActionsAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_14>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ClearServerCertificateErrorActionsAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FaviconUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_15>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FaviconUri)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn FaviconChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_15>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FaviconChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFaviconChanged,
            ))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn GetFaviconAsync(
        &self,
        format: CoreWebView2FaviconImageFormat,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<
            super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
        >,
    > {
        let this = &windows_core::Interface::cast::<ICoreWebView2_15>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetFaviconAsync)(
                windows_core::Interface::as_raw(this),
                format,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PrintAsync<P0>(
        &self,
        printsettings: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2PrintStatus>>
    where
        P0: windows_core::Param<CoreWebView2PrintSettings>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_16>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PrintAsync)(
                windows_core::Interface::as_raw(this),
                printsettings.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ShowPrintUI(
        &self,
        printdialogkind: CoreWebView2PrintDialogKind,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_16>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).ShowPrintUI)(
                windows_core::Interface::as_raw(this),
                printdialogkind,
            )
            .ok()
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn PrintToPdfStreamAsync<P0>(
        &self,
        printsettings: P0,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<
            super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
        >,
    >
    where
        P0: windows_core::Param<CoreWebView2PrintSettings>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_16>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PrintToPdfStreamAsync)(
                windows_core::Interface::as_raw(this),
                printsettings.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PostSharedBufferToScript<P0>(
        &self,
        sharedbuffer: P0,
        access: CoreWebView2SharedBufferAccess,
        additionaldataasjson: &windows_core::HSTRING,
    ) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2SharedBuffer>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_17>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).PostSharedBufferToScript)(
                windows_core::Interface::as_raw(this),
                sharedbuffer.param().abi(),
                access,
                core::mem::transmute_copy(additionaldataasjson),
            )
            .ok()
        }
    }
    pub fn LaunchingExternalUriScheme<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2LaunchingExternalUriSchemeEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_18>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2LaunchingExternalUriSchemeEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).LaunchingExternalUriScheme)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveLaunchingExternalUriScheme,
            ))
        }
    }
    pub fn MemoryUsageTargetLevel(
        &self,
    ) -> windows_core::Result<CoreWebView2MemoryUsageTargetLevel> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_19>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MemoryUsageTargetLevel)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMemoryUsageTargetLevel(
        &self,
        value: CoreWebView2MemoryUsageTargetLevel,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_19>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetMemoryUsageTargetLevel)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn CookieManager(&self) -> windows_core::Result<CoreWebView2CookieManager> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CookieManager)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Environment(&self) -> windows_core::Result<CoreWebView2Environment> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Environment)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn WebResourceResponseReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2WebResourceResponseReceivedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_2>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2WebResourceResponseReceivedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).WebResourceResponseReceived)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveWebResourceResponseReceived,
            ))
        }
    }
    pub fn DOMContentLoaded<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2DOMContentLoadedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_2>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2DOMContentLoadedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).DOMContentLoaded)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveDOMContentLoaded,
            ))
        }
    }
    pub fn NavigateWithWebResourceRequest<P0>(&self, request: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2WebResourceRequest>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).NavigateWithWebResourceRequest)(
                windows_core::Interface::as_raw(this),
                request.param().abi(),
            )
            .ok()
        }
    }
    pub fn FrameId(&self) -> windows_core::Result<u32> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_20>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FrameId)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ExecuteScriptWithResultAsync(
        &self,
        javascript: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2ExecuteScriptResult>>
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_21>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ExecuteScriptWithResultAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(javascript),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn NotificationReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2NotificationReceivedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_24>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NotificationReceivedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).NotificationReceived)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveNotificationReceived,
            ))
        }
    }
    pub fn SaveAsUIShowing<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2SaveAsUIShowingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_25>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2SaveAsUIShowingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).SaveAsUIShowing)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveSaveAsUIShowing,
            ))
        }
    }
    pub fn ShowSaveAsUIAsync(
        &self,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2SaveAsUIResult>> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_25>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ShowSaveAsUIAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SaveFileSecurityCheckStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2SaveFileSecurityCheckStartingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_26>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2SaveFileSecurityCheckStartingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).SaveFileSecurityCheckStarting)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveSaveFileSecurityCheckStarting,
            ))
        }
    }
    pub fn ScreenCaptureStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2ScreenCaptureStartingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_27>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ScreenCaptureStartingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ScreenCaptureStarting)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveScreenCaptureStarting,
            ))
        }
    }
    pub fn IsSuspended(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsSuspended)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TrySuspendAsync(&self) -> windows_core::Result<windows_future::IAsyncOperation<bool>> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TrySuspendAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Resume(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Resume)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn SetVirtualHostNameToFolderMapping(
        &self,
        hostname: &windows_core::HSTRING,
        folderpath: &windows_core::HSTRING,
        accesskind: CoreWebView2HostResourceAccessKind,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetVirtualHostNameToFolderMapping)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(hostname),
                core::mem::transmute_copy(folderpath),
                accesskind,
            )
            .ok()
        }
    }
    pub fn ClearVirtualHostNameToFolderMapping(
        &self,
        hostname: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).ClearVirtualHostNameToFolderMapping)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(hostname),
            )
            .ok()
        }
    }
    pub fn FrameCreated<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2FrameCreatedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_4>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2FrameCreatedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).FrameCreated)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveFrameCreated,
            ))
        }
    }
    pub fn DownloadStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2DownloadStartingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_4>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2DownloadStartingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).DownloadStarting)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveDownloadStarting,
            ))
        }
    }
    pub fn ClientCertificateRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2ClientCertificateRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_5>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ClientCertificateRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ClientCertificateRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveClientCertificateRequested,
            ))
        }
    }
    pub fn OpenTaskManagerWindow(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_6>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).OpenTaskManagerWindow)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        }
    }
    pub fn PrintToPdfAsync<P1>(
        &self,
        resultfilepath: &windows_core::HSTRING,
        printsettings: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<bool>>
    where
        P1: windows_core::Param<CoreWebView2PrintSettings>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PrintToPdfAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(resultfilepath),
                printsettings.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsMuted(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsMuted)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsMuted(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_8>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsMuted)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsDocumentPlayingAudio(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsDocumentPlayingAudio)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsMutedChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_8>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).IsMutedChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveIsMutedChanged,
            ))
        }
    }
    pub fn IsDocumentPlayingAudioChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_8>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).IsDocumentPlayingAudioChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveIsDocumentPlayingAudioChanged,
            ))
        }
    }
    pub fn IsDefaultDownloadDialogOpen(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_9>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsDefaultDownloadDialogOpen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DefaultDownloadDialogCornerAlignment(
        &self,
    ) -> windows_core::Result<CoreWebView2DefaultDownloadDialogCornerAlignment> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_9>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DefaultDownloadDialogCornerAlignment)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDefaultDownloadDialogCornerAlignment(
        &self,
        value: CoreWebView2DefaultDownloadDialogCornerAlignment,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_9>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetDefaultDownloadDialogCornerAlignment)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn DefaultDownloadDialogMargin(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Point> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_9>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DefaultDownloadDialogMargin)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDefaultDownloadDialogMargin(
        &self,
        value: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_9>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetDefaultDownloadDialogMargin)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsDefaultDownloadDialogOpenChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_9>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this)
                .IsDefaultDownloadDialogOpenChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveIsDefaultDownloadDialogOpenChanged,
            ))
        }
    }
    pub fn OpenDefaultDownloadDialog(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_9>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).OpenDefaultDownloadDialog)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        }
    }
    pub fn CloseDefaultDownloadDialog(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_9>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).CloseDefaultDownloadDialog)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        }
    }
    pub fn AddWebResourceRequestedFilter2(
        &self,
        uri: &windows_core::HSTRING,
        resourcecontext: CoreWebView2WebResourceContext,
        requestsourcekinds: CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_Manual>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).AddWebResourceRequestedFilter)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(uri),
                resourcecontext,
                requestsourcekinds,
            )
            .ok()
        }
    }
    pub fn RemoveWebResourceRequestedFilter2(
        &self,
        uri: &windows_core::HSTRING,
        resourcecontext: CoreWebView2WebResourceContext,
        requestsourcekinds: CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2_Manual>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).RemoveWebResourceRequestedFilter)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(uri),
                resourcecontext,
                requestsourcekinds,
            )
            .ok()
        }
    }
    pub fn PostWebMessageAsJson2<P1>(
        &self,
        webmessageasjson: &windows_core::HSTRING,
        additionalobjects: P1,
    ) -> windows_core::Result<()>
    where
        P1: windows_core::Param<windows_collections::IVectorView<windows_core::IInspectable>>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2_Manual2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).PostWebMessageAsJson)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(webmessageasjson),
                additionalobjects.param().abi(),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2 {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2>();
}
unsafe impl windows_core::Interface for CoreWebView2 {
    type Vtable = <ICoreWebView2 as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2 as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2 {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2";
}
unsafe impl Send for CoreWebView2 {}
unsafe impl Sync for CoreWebView2 {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2AcceleratorKeyPressedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2AcceleratorKeyPressedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2AcceleratorKeyPressedEventArgs {
    pub fn KeyEventKind(&self) -> windows_core::Result<CoreWebView2KeyEventKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).KeyEventKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn VirtualKey(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).VirtualKey)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn KeyEventLParam(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).KeyEventLParam)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PhysicalKeyStatus(&self) -> windows_core::Result<CoreWebView2PhysicalKeyStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PhysicalKeyStatus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsBrowserAcceleratorKeyEnabled(&self) -> windows_core::Result<bool> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2AcceleratorKeyPressedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsBrowserAcceleratorKeyEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsBrowserAcceleratorKeyEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2AcceleratorKeyPressedEventArgs2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsBrowserAcceleratorKeyEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2AcceleratorKeyPressedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2AcceleratorKeyPressedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2AcceleratorKeyPressedEventArgs {
    type Vtable = <ICoreWebView2AcceleratorKeyPressedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2AcceleratorKeyPressedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2AcceleratorKeyPressedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2AcceleratorKeyPressedEventArgs";
}
unsafe impl Send for CoreWebView2AcceleratorKeyPressedEventArgs {}
unsafe impl Sync for CoreWebView2AcceleratorKeyPressedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2BasicAuthenticationRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2BasicAuthenticationRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2BasicAuthenticationRequestedEventArgs {
    pub fn Uri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Challenge(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Challenge)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Response(&self) -> windows_core::Result<CoreWebView2BasicAuthenticationResponse> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Response)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Cancel(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cancel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCancel(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2BasicAuthenticationRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2BasicAuthenticationRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2BasicAuthenticationRequestedEventArgs {
    type Vtable =
        <ICoreWebView2BasicAuthenticationRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2BasicAuthenticationRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2BasicAuthenticationRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2BasicAuthenticationRequestedEventArgs";
}
unsafe impl Send for CoreWebView2BasicAuthenticationRequestedEventArgs {}
unsafe impl Sync for CoreWebView2BasicAuthenticationRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2BasicAuthenticationResponse(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2BasicAuthenticationResponse,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2BasicAuthenticationResponse {
    pub fn UserName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UserName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetUserName(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetUserName)(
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
}
impl windows_core::RuntimeType for CoreWebView2BasicAuthenticationResponse {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2BasicAuthenticationResponse,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2BasicAuthenticationResponse {
    type Vtable = <ICoreWebView2BasicAuthenticationResponse as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2BasicAuthenticationResponse as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2BasicAuthenticationResponse {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2BasicAuthenticationResponse";
}
unsafe impl Send for CoreWebView2BasicAuthenticationResponse {}
unsafe impl Sync for CoreWebView2BasicAuthenticationResponse {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2BoundsMode(pub i32);
impl CoreWebView2BoundsMode {
    pub const UseRawPixels: Self = Self(0);
    pub const UseRasterizationScale: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2BoundsMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2BoundsMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2BoundsMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2BoundsMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2BrowserExtension(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2BrowserExtension,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2BrowserExtension {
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
    pub fn IsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RemoveAsync(&self) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RemoveAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn EnableAsync(
        &self,
        isenabled: bool,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EnableAsync)(
                windows_core::Interface::as_raw(self),
                isenabled,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2BrowserExtension {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2BrowserExtension>();
}
unsafe impl windows_core::Interface for CoreWebView2BrowserExtension {
    type Vtable = <ICoreWebView2BrowserExtension as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2BrowserExtension as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2BrowserExtension {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2BrowserExtension";
}
unsafe impl Send for CoreWebView2BrowserExtension {}
unsafe impl Sync for CoreWebView2BrowserExtension {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2BrowserProcessExitKind(pub i32);
impl CoreWebView2BrowserProcessExitKind {
    pub const Normal: Self = Self(0);
    pub const Failed: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2BrowserProcessExitKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2BrowserProcessExitKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2BrowserProcessExitKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2BrowserProcessExitKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2BrowserProcessExitedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2BrowserProcessExitedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2BrowserProcessExitedEventArgs {
    pub fn BrowserProcessExitKind(
        &self,
    ) -> windows_core::Result<CoreWebView2BrowserProcessExitKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BrowserProcessExitKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn BrowserProcessId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BrowserProcessId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2BrowserProcessExitedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2BrowserProcessExitedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2BrowserProcessExitedEventArgs {
    type Vtable = <ICoreWebView2BrowserProcessExitedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2BrowserProcessExitedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2BrowserProcessExitedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2BrowserProcessExitedEventArgs";
}
unsafe impl Send for CoreWebView2BrowserProcessExitedEventArgs {}
unsafe impl Sync for CoreWebView2BrowserProcessExitedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2BrowsingDataKinds(pub u32);
impl CoreWebView2BrowsingDataKinds {
    pub const FileSystems: Self = Self(1);
    pub const IndexedDb: Self = Self(2);
    pub const LocalStorage: Self = Self(4);
    pub const WebSql: Self = Self(8);
    pub const CacheStorage: Self = Self(16);
    pub const AllDomStorage: Self = Self(32);
    pub const Cookies: Self = Self(64);
    pub const AllSite: Self = Self(128);
    pub const DiskCache: Self = Self(256);
    pub const DownloadHistory: Self = Self(512);
    pub const GeneralAutofill: Self = Self(1024);
    pub const PasswordAutosave: Self = Self(2048);
    pub const BrowsingHistory: Self = Self(4096);
    pub const Settings: Self = Self(8192);
    pub const AllProfile: Self = Self(16384);
    pub const ServiceWorkers: Self = Self(32768);
}
impl windows_core::imp::TypeKind for CoreWebView2BrowsingDataKinds {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2BrowsingDataKinds {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2BrowsingDataKinds;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2BrowsingDataKinds",
    );
}
impl CoreWebView2BrowsingDataKinds {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreWebView2BrowsingDataKinds {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreWebView2BrowsingDataKinds {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreWebView2BrowsingDataKinds {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreWebView2BrowsingDataKinds {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreWebView2BrowsingDataKinds {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2CapturePreviewImageFormat(pub i32);
impl CoreWebView2CapturePreviewImageFormat {
    pub const Png: Self = Self(0);
    pub const Jpeg: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2CapturePreviewImageFormat {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2CapturePreviewImageFormat {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2CapturePreviewImageFormat;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2CapturePreviewImageFormat",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Certificate(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Certificate,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Certificate {
    #[cfg(feature = "Security_Cryptography_Certificates")]
    pub fn ToCertificate(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::Security::Cryptography::Certificates::Certificate,
    > {
        let this = &windows_core::Interface::cast::<CoreWebView2Certificate_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToCertificate)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Subject(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Subject)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Issuer(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Issuer)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ValidFrom(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ValidFrom)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ValidTo(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ValidTo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DerEncodedSerialNumber(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DerEncodedSerialNumber)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DisplayName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PemEncodedIssuerCertificateChain(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PemEncodedIssuerCertificateChain)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ToPemEncoding(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ToPemEncoding)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2Certificate {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Certificate>();
}
unsafe impl windows_core::Interface for CoreWebView2Certificate {
    type Vtable = <ICoreWebView2Certificate as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Certificate as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2Certificate {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Certificate";
}
unsafe impl Send for CoreWebView2Certificate {}
unsafe impl Sync for CoreWebView2Certificate {}
windows_core::imp::define_winrt_interface!(
    CoreWebView2Certificate_Manual,
    CoreWebView2Certificate_Manual_Vtbl,
    0x4b9b0fe5_0ad9_5594_81e7_b18ecc0636de,
    b"Microsoft.Web.WebView2.Core.CoreWebView2Certificate_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct CoreWebView2Certificate_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Security_Cryptography_Certificates")]
    pub ToCertificate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Security_Cryptography_Certificates"))]
    ToCertificate: usize,
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ChannelSearchKind(pub i32);
impl CoreWebView2ChannelSearchKind {
    pub const MostStable: Self = Self(0);
    pub const LeastStable: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2ChannelSearchKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ChannelSearchKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ChannelSearchKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ChannelSearchKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ClientCertificate(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ClientCertificate,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ClientCertificate {
    #[cfg(feature = "Security_Cryptography_Certificates")]
    pub fn ToCertificate(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::Security::Cryptography::Certificates::Certificate,
    > {
        let this = &windows_core::Interface::cast::<CoreWebView2ClientCertificate_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ToCertificate)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Subject(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Subject)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Issuer(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Issuer)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ValidFrom(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ValidFrom)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ValidTo(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ValidTo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DerEncodedSerialNumber(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DerEncodedSerialNumber)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DisplayName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PemEncodedIssuerCertificateChain(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PemEncodedIssuerCertificateChain)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Kind(&self) -> windows_core::Result<CoreWebView2ClientCertificateKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ToPemEncoding(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ToPemEncoding)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ClientCertificate {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ClientCertificate>();
}
unsafe impl windows_core::Interface for CoreWebView2ClientCertificate {
    type Vtable = <ICoreWebView2ClientCertificate as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ClientCertificate as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ClientCertificate {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ClientCertificate";
}
unsafe impl Send for CoreWebView2ClientCertificate {}
unsafe impl Sync for CoreWebView2ClientCertificate {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ClientCertificateKind(pub i32);
impl CoreWebView2ClientCertificateKind {
    pub const SmartCard: Self = Self(0);
    pub const Pin: Self = Self(1);
    pub const Other: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2ClientCertificateKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ClientCertificateKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ClientCertificateKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ClientCertificateKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ClientCertificateRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ClientCertificateRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ClientCertificateRequestedEventArgs {
    pub fn Host(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Host)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Port(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Port)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsProxy(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsProxy)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AllowedCertificateAuthorities(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::HSTRING>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowedCertificateAuthorities)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MutuallyTrustedCertificates(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<CoreWebView2ClientCertificate>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MutuallyTrustedCertificates)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SelectedCertificate(&self) -> windows_core::Result<CoreWebView2ClientCertificate> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SelectedCertificate)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetSelectedCertificate<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2ClientCertificate>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetSelectedCertificate)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Cancel(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cancel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCancel(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ClientCertificateRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ClientCertificateRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ClientCertificateRequestedEventArgs {
    type Vtable =
        <ICoreWebView2ClientCertificateRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ClientCertificateRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ClientCertificateRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ClientCertificateRequestedEventArgs";
}
unsafe impl Send for CoreWebView2ClientCertificateRequestedEventArgs {}
unsafe impl Sync for CoreWebView2ClientCertificateRequestedEventArgs {}
windows_core::imp::define_winrt_interface!(
    CoreWebView2ClientCertificate_Manual,
    CoreWebView2ClientCertificate_Manual_Vtbl,
    0xfaefefc2_20c3_5d86_8a74_f6d87d6ff8fa,
    b"Microsoft.Web.WebView2.Core.CoreWebView2ClientCertificate_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct CoreWebView2ClientCertificate_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Security_Cryptography_Certificates")]
    pub ToCertificate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Security_Cryptography_Certificates"))]
    ToCertificate: usize,
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2CompositionController(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2CompositionController,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(CoreWebView2CompositionController, CoreWebView2Controller);
impl CoreWebView2CompositionController {
    pub fn RootVisualTarget(&self) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RootVisualTarget)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetRootVisualTarget<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<windows_core::IInspectable>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetRootVisualTarget)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn CursorChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).CursorChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveCursorChanged,
            ))
        }
    }
    pub fn SendMouseInput(
        &self,
        eventkind: CoreWebView2MouseEventKind,
        virtualkeys: CoreWebView2MouseEventVirtualKeys,
        mousedata: u32,
        point: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SendMouseInput)(
                windows_core::Interface::as_raw(self),
                eventkind,
                virtualkeys,
                mousedata,
                point,
            )
            .ok()
        }
    }
    pub fn SendPointerInput<P1>(
        &self,
        eventkind: CoreWebView2PointerEventKind,
        pointerinfo: P1,
    ) -> windows_core::Result<()>
    where
        P1: windows_core::Param<CoreWebView2PointerInfo>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SendPointerInput)(
                windows_core::Interface::as_raw(self),
                eventkind,
                pointerinfo.param().abi(),
            )
            .ok()
        }
    }
    #[cfg(feature = "UI_Core")]
    pub fn Cursor(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::UI::Core::CoreCursor> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cursor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer_DragDrop_Core")]    pub fn DragEnter < P0 , P1 , > (& self , draginfo : P0 , draguioverride : P1 ,) -> windows_core::Result < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > where P0 : windows_core::Param < super::super::super::super::Windows::ApplicationModel::DataTransfer::DragDrop::Core::CoreDragInfo > , P1 : windows_core::Param < super::super::super::super::Windows::ApplicationModel::DataTransfer::DragDrop::Core::CoreDragUIOverride > ,{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DragEnter)(
                windows_core::Interface::as_raw(self),
                draginfo.param().abi(),
                draguioverride.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer_DragDrop_Core")]    pub fn DragOver < P0 , P1 , > (& self , draginfo : P0 , draguioverride : P1 ,) -> windows_core::Result < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > where P0 : windows_core::Param < super::super::super::super::Windows::ApplicationModel::DataTransfer::DragDrop::Core::CoreDragInfo > , P1 : windows_core::Param < super::super::super::super::Windows::ApplicationModel::DataTransfer::DragDrop::Core::CoreDragUIOverride > ,{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DragOver)(
                windows_core::Interface::as_raw(self),
                draginfo.param().abi(),
                draguioverride.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "ApplicationModel_DataTransfer_DragDrop_Core")]    pub fn Drop < P0 , > (& self , draginfo : P0 ,) -> windows_core::Result < super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation > where P0 : windows_core::Param < super::super::super::super::Windows::ApplicationModel::DataTransfer::DragDrop::Core::CoreDragInfo > ,{
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Drop)(
                windows_core::Interface::as_raw(self),
                draginfo.param().abi(),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn DragLeave(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2CompositionController3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).DragLeave)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn NonClientRegionChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2NonClientRegionChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2CompositionController4>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NonClientRegionChangedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).NonClientRegionChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveNonClientRegionChanged,
            ))
        }
    }
    pub fn GetNonClientRegionAtPoint(
        &self,
        point: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<CoreWebView2NonClientRegionKind> {
        let this = &windows_core::Interface::cast::<ICoreWebView2CompositionController4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetNonClientRegionAtPoint)(
                windows_core::Interface::as_raw(this),
                point,
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn QueryNonClientRegion(
        &self,
        kind: CoreWebView2NonClientRegionKind,
    ) -> windows_core::Result<
        windows_collections::IVectorView<super::super::super::super::Windows::Foundation::Rect>,
    > {
        let this = &windows_core::Interface::cast::<ICoreWebView2CompositionController4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).QueryNonClientRegion)(
                windows_core::Interface::as_raw(this),
                kind,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsVisible(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsVisible)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsVisible(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsVisible)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn Bounds(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Rect> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Bounds)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetBounds(
        &self,
        value: super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetBounds)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ZoomFactor(&self) -> windows_core::Result<f64> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ZoomFactor)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetZoomFactor(&self, value: f64) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetZoomFactor)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ParentWindow(&self) -> windows_core::Result<CoreWebView2ControllerWindowReference> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ParentWindow)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetParentWindow<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetParentWindow)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn CoreWebView2(&self) -> windows_core::Result<CoreWebView2> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CoreWebView2)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ZoomFactorChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            CoreWebView2Controller,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ZoomFactorChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveZoomFactorChanged,
            ))
        }
    }
    pub fn MoveFocusRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<CoreWebView2MoveFocusRequestedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            CoreWebView2Controller,
            CoreWebView2MoveFocusRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).MoveFocusRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveMoveFocusRequested,
            ))
        }
    }
    pub fn GotFocus<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            CoreWebView2Controller,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).GotFocus)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveGotFocus,
            ))
        }
    }
    pub fn LostFocus<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            CoreWebView2Controller,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).LostFocus)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveLostFocus,
            ))
        }
    }
    pub fn AcceleratorKeyPressed<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<CoreWebView2AcceleratorKeyPressedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            CoreWebView2Controller,
            CoreWebView2AcceleratorKeyPressedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).AcceleratorKeyPressed)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveAcceleratorKeyPressed,
            ))
        }
    }
    pub fn SetBoundsAndZoomFactor(
        &self,
        bounds: super::super::super::super::Windows::Foundation::Rect,
        zoomfactor: f64,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetBoundsAndZoomFactor)(
                windows_core::Interface::as_raw(this),
                bounds,
                zoomfactor,
            )
            .ok()
        }
    }
    pub fn MoveFocus(&self, reason: CoreWebView2MoveFocusReason) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).MoveFocus)(
                windows_core::Interface::as_raw(this),
                reason,
            )
            .ok()
        }
    }
    pub fn NotifyParentWindowPositionChanged(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).NotifyParentWindowPositionChanged)(
                windows_core::Interface::as_raw(this),
            )
            .ok()
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    #[cfg(feature = "UI")]
    pub fn DefaultBackgroundColor(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::UI::Color> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DefaultBackgroundColor)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "UI")]
    pub fn SetDefaultBackgroundColor(
        &self,
        value: super::super::super::super::Windows::UI::Color,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetDefaultBackgroundColor)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn RasterizationScale(&self) -> windows_core::Result<f64> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RasterizationScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRasterizationScale(&self, value: f64) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetRasterizationScale)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ShouldDetectMonitorScaleChanges(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ShouldDetectMonitorScaleChanges)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShouldDetectMonitorScaleChanges(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetShouldDetectMonitorScaleChanges)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn BoundsMode(&self) -> windows_core::Result<CoreWebView2BoundsMode> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).BoundsMode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetBoundsMode(&self, value: CoreWebView2BoundsMode) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetBoundsMode)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn RasterizationScaleChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2Controller>,
                windows_core::Ref<windows_core::IInspectable>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            CoreWebView2Controller,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).RasterizationScaleChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveRasterizationScaleChanged,
            ))
        }
    }
    pub fn AllowExternalDrop(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AllowExternalDrop)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowExternalDrop(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller4>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAllowExternalDrop)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsBrowserHitTransparent(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrivatePartialController>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsBrowserHitTransparent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2CompositionController {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2CompositionController>();
}
unsafe impl windows_core::Interface for CoreWebView2CompositionController {
    type Vtable = <ICoreWebView2CompositionController as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2CompositionController as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2CompositionController {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2CompositionController";
}
unsafe impl Send for CoreWebView2CompositionController {}
unsafe impl Sync for CoreWebView2CompositionController {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ContentLoadingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ContentLoadingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ContentLoadingEventArgs {
    pub fn IsErrorPage(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsErrorPage)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn NavigationId(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NavigationId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ContentLoadingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ContentLoadingEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2ContentLoadingEventArgs {
    type Vtable = <ICoreWebView2ContentLoadingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ContentLoadingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ContentLoadingEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ContentLoadingEventArgs";
}
unsafe impl Send for CoreWebView2ContentLoadingEventArgs {}
unsafe impl Sync for CoreWebView2ContentLoadingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ContextMenuItem(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ContextMenuItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ContextMenuItem {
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
    pub fn Label(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Label)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn CommandId(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CommandId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ShortcutKeyDescription(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShortcutKeyDescription)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn Icon(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Kind(&self) -> windows_core::Result<CoreWebView2ContextMenuItemKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsChecked(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsChecked)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsChecked(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsChecked)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Children(&self) -> windows_core::Result<windows_collections::IVector<Self>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Children)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CustomItemSelected<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).CustomItemSelected)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveCustomItemSelected,
            ))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ContextMenuItem {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ContextMenuItem>();
}
unsafe impl windows_core::Interface for CoreWebView2ContextMenuItem {
    type Vtable = <ICoreWebView2ContextMenuItem as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2ContextMenuItem as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ContextMenuItem {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItem";
}
unsafe impl Send for CoreWebView2ContextMenuItem {}
unsafe impl Sync for CoreWebView2ContextMenuItem {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ContextMenuItemKind(pub i32);
impl CoreWebView2ContextMenuItemKind {
    pub const Command: Self = Self(0);
    pub const CheckBox: Self = Self(1);
    pub const Radio: Self = Self(2);
    pub const Separator: Self = Self(3);
    pub const Submenu: Self = Self(4);
}
impl windows_core::imp::TypeKind for CoreWebView2ContextMenuItemKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ContextMenuItemKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItemKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuItemKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ContextMenuRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ContextMenuRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ContextMenuRequestedEventArgs {
    pub fn MenuItems(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<CoreWebView2ContextMenuItem>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MenuItems)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ContextMenuTarget(&self) -> windows_core::Result<CoreWebView2ContextMenuTarget> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContextMenuTarget)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Location(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Location)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SelectedCommandId(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SelectedCommandId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSelectedCommandId(&self, value: i32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSelectedCommandId)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ContextMenuRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ContextMenuRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ContextMenuRequestedEventArgs {
    type Vtable = <ICoreWebView2ContextMenuRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ContextMenuRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ContextMenuRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuRequestedEventArgs";
}
unsafe impl Send for CoreWebView2ContextMenuRequestedEventArgs {}
unsafe impl Sync for CoreWebView2ContextMenuRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ContextMenuTarget(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ContextMenuTarget,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ContextMenuTarget {
    pub fn Kind(&self) -> windows_core::Result<CoreWebView2ContextMenuTargetKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsEditable(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsEditable)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsRequestedForMainFrame(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsRequestedForMainFrame)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PageUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PageUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn FrameUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FrameUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn HasLinkUri(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasLinkUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LinkUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LinkUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn HasLinkText(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasLinkText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn LinkText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LinkText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn HasSourceUri(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasSourceUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SourceUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SourceUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn HasSelection(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasSelection)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SelectionText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SelectionText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ContextMenuTarget {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ContextMenuTarget>();
}
unsafe impl windows_core::Interface for CoreWebView2ContextMenuTarget {
    type Vtable = <ICoreWebView2ContextMenuTarget as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ContextMenuTarget as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ContextMenuTarget {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuTarget";
}
unsafe impl Send for CoreWebView2ContextMenuTarget {}
unsafe impl Sync for CoreWebView2ContextMenuTarget {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ContextMenuTargetKind(pub i32);
impl CoreWebView2ContextMenuTargetKind {
    pub const Page: Self = Self(0);
    pub const Image: Self = Self(1);
    pub const SelectedText: Self = Self(2);
    pub const Audio: Self = Self(3);
    pub const Video: Self = Self(4);
}
impl windows_core::imp::TypeKind for CoreWebView2ContextMenuTargetKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ContextMenuTargetKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuTargetKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ContextMenuTargetKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Controller(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Controller,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Controller {
    pub fn IsVisible(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsVisible)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsVisible(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsVisible)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Bounds(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Bounds)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetBounds(
        &self,
        value: super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetBounds)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ZoomFactor(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ZoomFactor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetZoomFactor(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetZoomFactor)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ParentWindow(&self) -> windows_core::Result<CoreWebView2ControllerWindowReference> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ParentWindow)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetParentWindow<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetParentWindow)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn CoreWebView2(&self) -> windows_core::Result<CoreWebView2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CoreWebView2)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ZoomFactorChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ZoomFactorChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveZoomFactorChanged,
            ))
        }
    }
    pub fn MoveFocusRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2MoveFocusRequestedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2MoveFocusRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).MoveFocusRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveMoveFocusRequested,
            ))
        }
    }
    pub fn GotFocus<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).GotFocus)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveGotFocus,
            ))
        }
    }
    pub fn LostFocus<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).LostFocus)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveLostFocus,
            ))
        }
    }
    pub fn AcceleratorKeyPressed<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2AcceleratorKeyPressedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2AcceleratorKeyPressedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).AcceleratorKeyPressed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveAcceleratorKeyPressed,
            ))
        }
    }
    pub fn SetBoundsAndZoomFactor(
        &self,
        bounds: super::super::super::super::Windows::Foundation::Rect,
        zoomfactor: f64,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetBoundsAndZoomFactor)(
                windows_core::Interface::as_raw(self),
                bounds,
                zoomfactor,
            )
            .ok()
        }
    }
    pub fn MoveFocus(&self, reason: CoreWebView2MoveFocusReason) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).MoveFocus)(
                windows_core::Interface::as_raw(self),
                reason,
            )
            .ok()
        }
    }
    pub fn NotifyParentWindowPositionChanged(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).NotifyParentWindowPositionChanged)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    #[cfg(feature = "UI")]
    pub fn DefaultBackgroundColor(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::UI::Color> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DefaultBackgroundColor)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "UI")]
    pub fn SetDefaultBackgroundColor(
        &self,
        value: super::super::super::super::Windows::UI::Color,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetDefaultBackgroundColor)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn RasterizationScale(&self) -> windows_core::Result<f64> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RasterizationScale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetRasterizationScale(&self, value: f64) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetRasterizationScale)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ShouldDetectMonitorScaleChanges(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ShouldDetectMonitorScaleChanges)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShouldDetectMonitorScaleChanges(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetShouldDetectMonitorScaleChanges)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn BoundsMode(&self) -> windows_core::Result<CoreWebView2BoundsMode> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).BoundsMode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetBoundsMode(&self, value: CoreWebView2BoundsMode) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetBoundsMode)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn RasterizationScaleChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller3>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).RasterizationScaleChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveRasterizationScaleChanged,
            ))
        }
    }
    pub fn AllowExternalDrop(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AllowExternalDrop)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowExternalDrop(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Controller4>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAllowExternalDrop)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsBrowserHitTransparent(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrivatePartialController>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsBrowserHitTransparent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2Controller {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Controller>();
}
unsafe impl windows_core::Interface for CoreWebView2Controller {
    type Vtable = <ICoreWebView2Controller as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Controller as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2Controller {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Controller";
}
unsafe impl Send for CoreWebView2Controller {}
unsafe impl Sync for CoreWebView2Controller {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ControllerOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ControllerOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ControllerOptions {
    pub fn ProfileName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProfileName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetProfileName(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetProfileName)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn IsInPrivateModeEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsInPrivateModeEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsInPrivateModeEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsInPrivateModeEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ScriptLocale(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2ControllerOptions2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ScriptLocale)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetScriptLocale(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2ControllerOptions2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetScriptLocale)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ControllerOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ControllerOptions>();
}
unsafe impl windows_core::Interface for CoreWebView2ControllerOptions {
    type Vtable = <ICoreWebView2ControllerOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ControllerOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ControllerOptions {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ControllerOptions";
}
unsafe impl Send for CoreWebView2ControllerOptions {}
unsafe impl Sync for CoreWebView2ControllerOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ControllerWindowReference(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ControllerWindowReference,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ControllerWindowReference {
    pub fn WindowHandle(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WindowHandle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "UI_Core")]
    pub fn CoreWindow(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::UI::Core::CoreWindow> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CoreWindow)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateFromWindowHandle(windowhandle: u64) -> windows_core::Result<Self> {
        Self::ICoreWebView2ControllerWindowReferenceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromWindowHandle)(
                windows_core::Interface::as_raw(this),
                windowhandle,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    #[cfg(feature = "UI_Core")]
    pub fn CreateFromCoreWindow<P0>(corewindow: P0) -> windows_core::Result<Self>
    where
        P0: windows_core::Param<super::super::super::super::Windows::UI::Core::CoreWindow>,
    {
        Self::ICoreWebView2ControllerWindowReferenceStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateFromCoreWindow)(
                windows_core::Interface::as_raw(this),
                corewindow.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    fn ICoreWebView2ControllerWindowReferenceStatics<
        R,
        F: FnOnce(&ICoreWebView2ControllerWindowReferenceStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreWebView2ControllerWindowReference,
            ICoreWebView2ControllerWindowReferenceStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CoreWebView2ControllerWindowReference {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ControllerWindowReference>();
}
unsafe impl windows_core::Interface for CoreWebView2ControllerWindowReference {
    type Vtable = <ICoreWebView2ControllerWindowReference as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ControllerWindowReference as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ControllerWindowReference {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ControllerWindowReference";
}
unsafe impl Send for CoreWebView2ControllerWindowReference {}
unsafe impl Sync for CoreWebView2ControllerWindowReference {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Cookie(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Cookie,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Cookie {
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
    pub fn Value(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Value)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetValue(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetValue)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Domain(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Domain)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Path(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Path)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Expires(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Expires)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetExpires(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetExpires)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsHttpOnly(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsHttpOnly)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsHttpOnly(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsHttpOnly)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn SameSite(&self) -> windows_core::Result<CoreWebView2CookieSameSiteKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SameSite)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSameSite(&self, value: CoreWebView2CookieSameSiteKind) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSameSite)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsSecure(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSecure)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsSecure(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsSecure)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsSession(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSession)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2Cookie {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Cookie>();
}
unsafe impl windows_core::Interface for CoreWebView2Cookie {
    type Vtable = <ICoreWebView2Cookie as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Cookie as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2Cookie {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Cookie";
}
unsafe impl Send for CoreWebView2Cookie {}
unsafe impl Sync for CoreWebView2Cookie {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2CookieManager(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2CookieManager,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2CookieManager {
    pub fn CreateCookie(
        &self,
        name: &windows_core::HSTRING,
        value: &windows_core::HSTRING,
        domain: &windows_core::HSTRING,
        path: &windows_core::HSTRING,
    ) -> windows_core::Result<CoreWebView2Cookie> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCookie)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                core::mem::transmute_copy(value),
                core::mem::transmute_copy(domain),
                core::mem::transmute_copy(path),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CopyCookie<P0>(&self, cookieparam: P0) -> windows_core::Result<CoreWebView2Cookie>
    where
        P0: windows_core::Param<CoreWebView2Cookie>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CopyCookie)(
                windows_core::Interface::as_raw(self),
                cookieparam.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AddOrUpdateCookie<P0>(&self, cookie: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2Cookie>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).AddOrUpdateCookie)(
                windows_core::Interface::as_raw(self),
                cookie.param().abi(),
            )
            .ok()
        }
    }
    pub fn DeleteCookie<P0>(&self, cookie: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2Cookie>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).DeleteCookie)(
                windows_core::Interface::as_raw(self),
                cookie.param().abi(),
            )
            .ok()
        }
    }
    pub fn DeleteCookies(
        &self,
        name: &windows_core::HSTRING,
        uri: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).DeleteCookies)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                core::mem::transmute_copy(uri),
            )
            .ok()
        }
    }
    pub fn DeleteCookiesWithDomainAndPath(
        &self,
        name: &windows_core::HSTRING,
        domain: &windows_core::HSTRING,
        path: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).DeleteCookiesWithDomainAndPath)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                core::mem::transmute_copy(domain),
                core::mem::transmute_copy(path),
            )
            .ok()
        }
    }
    pub fn DeleteAllCookies(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).DeleteAllCookies)(
                windows_core::Interface::as_raw(self),
            )
            .ok()
        }
    }
    pub fn GetCookiesAsync(
        &self,
        uri: &windows_core::HSTRING,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<windows_collections::IVectorView<CoreWebView2Cookie>>,
    > {
        let this = &windows_core::Interface::cast::<ICoreWebView2CookieManager_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCookiesAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(uri),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2CookieManager {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2CookieManager>();
}
unsafe impl windows_core::Interface for CoreWebView2CookieManager {
    type Vtable = <ICoreWebView2CookieManager as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2CookieManager as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2CookieManager {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2CookieManager";
}
unsafe impl Send for CoreWebView2CookieManager {}
unsafe impl Sync for CoreWebView2CookieManager {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2CookieSameSiteKind(pub i32);
impl CoreWebView2CookieSameSiteKind {
    pub const None: Self = Self(0);
    pub const Lax: Self = Self(1);
    pub const Strict: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2CookieSameSiteKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2CookieSameSiteKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2CookieSameSiteKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2CookieSameSiteKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2CustomSchemeRegistration(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2CustomSchemeRegistration,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2CustomSchemeRegistration {
    pub fn TreatAsSecure(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TreatAsSecure)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTreatAsSecure(&self, value: i32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTreatAsSecure)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn HasAuthorityComponent(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasAuthorityComponent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHasAuthorityComponent(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHasAuthorityComponent)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn CreateInstance(schemename: &windows_core::HSTRING) -> windows_core::Result<Self> {
        Self::ICoreWebView2CustomSchemeRegistrationFactory(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateInstance)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(schemename),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn SchemeName(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2CustomSchemeRegistration_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SchemeName)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn AllowedOrigins(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<windows_core::HSTRING>> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2CustomSchemeRegistration_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AllowedOrigins)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    fn ICoreWebView2CustomSchemeRegistrationFactory<
        R,
        F: FnOnce(&ICoreWebView2CustomSchemeRegistrationFactory) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreWebView2CustomSchemeRegistration,
            ICoreWebView2CustomSchemeRegistrationFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CoreWebView2CustomSchemeRegistration {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2CustomSchemeRegistration>();
}
unsafe impl windows_core::Interface for CoreWebView2CustomSchemeRegistration {
    type Vtable = <ICoreWebView2CustomSchemeRegistration as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2CustomSchemeRegistration as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2CustomSchemeRegistration {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2CustomSchemeRegistration";
}
unsafe impl Send for CoreWebView2CustomSchemeRegistration {}
unsafe impl Sync for CoreWebView2CustomSchemeRegistration {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DOMContentLoadedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DOMContentLoadedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2DOMContentLoadedEventArgs {
    pub fn NavigationId(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NavigationId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2DOMContentLoadedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2DOMContentLoadedEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2DOMContentLoadedEventArgs {
    type Vtable = <ICoreWebView2DOMContentLoadedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DOMContentLoadedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2DOMContentLoadedEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2DOMContentLoadedEventArgs";
}
unsafe impl Send for CoreWebView2DOMContentLoadedEventArgs {}
unsafe impl Sync for CoreWebView2DOMContentLoadedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2DefaultDownloadDialogCornerAlignment(pub i32);
impl CoreWebView2DefaultDownloadDialogCornerAlignment {
    pub const TopLeft: Self = Self(0);
    pub const TopRight: Self = Self(1);
    pub const BottomLeft: Self = Self(2);
    pub const BottomRight: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreWebView2DefaultDownloadDialogCornerAlignment {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2DefaultDownloadDialogCornerAlignment {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2DefaultDownloadDialogCornerAlignment;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2DefaultDownloadDialogCornerAlignment",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DevToolsProtocolEventReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DevToolsProtocolEventReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2DevToolsProtocolEventReceivedEventArgs {
    pub fn ParameterObjectAsJson(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ParameterObjectAsJson)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SessionId(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<
            ICoreWebView2DevToolsProtocolEventReceivedEventArgs2,
        >(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SessionId)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2DevToolsProtocolEventReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2DevToolsProtocolEventReceivedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2DevToolsProtocolEventReceivedEventArgs {
    type Vtable =
        <ICoreWebView2DevToolsProtocolEventReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DevToolsProtocolEventReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2DevToolsProtocolEventReceivedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2DevToolsProtocolEventReceivedEventArgs";
}
unsafe impl Send for CoreWebView2DevToolsProtocolEventReceivedEventArgs {}
unsafe impl Sync for CoreWebView2DevToolsProtocolEventReceivedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DevToolsProtocolEventReceiver(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DevToolsProtocolEventReceiver,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2DevToolsProtocolEventReceiver {
    pub fn DevToolsProtocolEventReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<CoreWebView2>,
                windows_core::Ref<CoreWebView2DevToolsProtocolEventReceivedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            CoreWebView2,
            CoreWebView2DevToolsProtocolEventReceivedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).DevToolsProtocolEventReceived)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDevToolsProtocolEventReceived,
            ))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2DevToolsProtocolEventReceiver {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2DevToolsProtocolEventReceiver,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2DevToolsProtocolEventReceiver {
    type Vtable = <ICoreWebView2DevToolsProtocolEventReceiver as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DevToolsProtocolEventReceiver as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2DevToolsProtocolEventReceiver {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2DevToolsProtocolEventReceiver";
}
unsafe impl Send for CoreWebView2DevToolsProtocolEventReceiver {}
unsafe impl Sync for CoreWebView2DevToolsProtocolEventReceiver {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2DownloadInterruptReason(pub i32);
impl CoreWebView2DownloadInterruptReason {
    pub const None: Self = Self(0);
    pub const FileFailed: Self = Self(1);
    pub const FileAccessDenied: Self = Self(2);
    pub const FileNoSpace: Self = Self(3);
    pub const FileNameTooLong: Self = Self(4);
    pub const FileTooLarge: Self = Self(5);
    pub const FileMalicious: Self = Self(6);
    pub const FileTransientError: Self = Self(7);
    pub const FileBlockedByPolicy: Self = Self(8);
    pub const FileSecurityCheckFailed: Self = Self(9);
    pub const FileTooShort: Self = Self(10);
    pub const FileHashMismatch: Self = Self(11);
    pub const NetworkFailed: Self = Self(12);
    pub const NetworkTimeout: Self = Self(13);
    pub const NetworkDisconnected: Self = Self(14);
    pub const NetworkServerDown: Self = Self(15);
    pub const NetworkInvalidRequest: Self = Self(16);
    pub const ServerFailed: Self = Self(17);
    pub const ServerNoRange: Self = Self(18);
    pub const ServerBadContent: Self = Self(19);
    pub const ServerUnauthorized: Self = Self(20);
    pub const ServerCertificateProblem: Self = Self(21);
    pub const ServerForbidden: Self = Self(22);
    pub const ServerUnexpectedResponse: Self = Self(23);
    pub const ServerContentLengthMismatch: Self = Self(24);
    pub const ServerCrossOriginRedirect: Self = Self(25);
    pub const UserCanceled: Self = Self(26);
    pub const UserShutdown: Self = Self(27);
    pub const UserPaused: Self = Self(28);
    pub const DownloadProcessCrashed: Self = Self(29);
}
impl windows_core::imp::TypeKind for CoreWebView2DownloadInterruptReason {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2DownloadInterruptReason {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2DownloadInterruptReason;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2DownloadInterruptReason",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DownloadOperation(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DownloadOperation,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2DownloadOperation {
    pub fn Uri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ContentDisposition(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContentDisposition)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn MimeType(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MimeType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn TotalBytesToReceive(&self) -> windows_core::Result<i64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TotalBytesToReceive)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn BytesReceived(&self) -> windows_core::Result<i64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BytesReceived)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn EstimatedEndTime(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EstimatedEndTime)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ResultFilePath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResultFilePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn State(&self) -> windows_core::Result<CoreWebView2DownloadState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).State)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn InterruptReason(&self) -> windows_core::Result<CoreWebView2DownloadInterruptReason> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InterruptReason)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CanResume(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CanResume)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn BytesReceivedChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).BytesReceivedChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveBytesReceivedChanged,
            ))
        }
    }
    pub fn EstimatedEndTimeChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).EstimatedEndTimeChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveEstimatedEndTimeChanged,
            ))
        }
    }
    pub fn StateChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).StateChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveStateChanged,
            ))
        }
    }
    pub fn Cancel(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Cancel)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Pause(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Pause)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Resume(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Resume)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2DownloadOperation {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2DownloadOperation>();
}
unsafe impl windows_core::Interface for CoreWebView2DownloadOperation {
    type Vtable = <ICoreWebView2DownloadOperation as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DownloadOperation as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2DownloadOperation {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2DownloadOperation";
}
unsafe impl Send for CoreWebView2DownloadOperation {}
unsafe impl Sync for CoreWebView2DownloadOperation {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2DownloadStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2DownloadStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2DownloadStartingEventArgs {
    pub fn DownloadOperation(&self) -> windows_core::Result<CoreWebView2DownloadOperation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DownloadOperation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Cancel(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cancel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCancel(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ResultFilePath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResultFilePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetResultFilePath(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetResultFilePath)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2DownloadStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2DownloadStartingEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2DownloadStartingEventArgs {
    type Vtable = <ICoreWebView2DownloadStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2DownloadStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2DownloadStartingEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2DownloadStartingEventArgs";
}
unsafe impl Send for CoreWebView2DownloadStartingEventArgs {}
unsafe impl Sync for CoreWebView2DownloadStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2DownloadState(pub i32);
impl CoreWebView2DownloadState {
    pub const InProgress: Self = Self(0);
    pub const Interrupted: Self = Self(1);
    pub const Completed: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2DownloadState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2DownloadState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2DownloadState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2DownloadState",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Environment(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Environment,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Environment {
    pub fn BrowserVersionString(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BrowserVersionString)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn NewBrowserVersionAvailable<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NewBrowserVersionAvailable)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNewBrowserVersionAvailable,
            ))
        }
    }
    pub fn CreateCoreWebView2ControllerAsync<P0>(
        &self,
        parentwindow: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2Controller>>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateCoreWebView2ControllerAsync)(
                windows_core::Interface::as_raw(self),
                parentwindow.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn CreateWebResourceResponse<P0>(
        &self,
        content: P0,
        statuscode: i32,
        reasonphrase: &windows_core::HSTRING,
        headers: &windows_core::HSTRING,
    ) -> windows_core::Result<CoreWebView2WebResourceResponse>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
            >,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CreateWebResourceResponse)(
                windows_core::Interface::as_raw(self),
                content.param().abi(),
                statuscode,
                core::mem::transmute_copy(reasonphrase),
                core::mem::transmute_copy(headers),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateCoreWebView2ControllerOptions(
        &self,
    ) -> windows_core::Result<CoreWebView2ControllerOptions> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment10>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateCoreWebView2ControllerOptions)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FailureReportFolderPath(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment11>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FailureReportFolderPath)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn CreateSharedBuffer(&self, size: u64) -> windows_core::Result<CoreWebView2SharedBuffer> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment12>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateSharedBuffer)(
                windows_core::Interface::as_raw(this),
                size,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetProcessExtendedInfosAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<
            windows_collections::IVectorView<CoreWebView2ProcessExtendedInfo>,
        >,
    > {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment13>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetProcessExtendedInfosAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateWebFileSystemFileHandle(
        &self,
        path: &windows_core::HSTRING,
        permission: CoreWebView2FileSystemHandlePermission,
    ) -> windows_core::Result<CoreWebView2FileSystemHandle> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment14>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWebFileSystemFileHandle)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(path),
                permission,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateWebFileSystemDirectoryHandle(
        &self,
        path: &windows_core::HSTRING,
        permission: CoreWebView2FileSystemHandlePermission,
    ) -> windows_core::Result<CoreWebView2FileSystemHandle> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment14>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWebFileSystemDirectoryHandle)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(path),
                permission,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn CreateWebResourceRequest<P2>(
        &self,
        uri: &windows_core::HSTRING,
        method: &windows_core::HSTRING,
        postdata: P2,
        headers: &windows_core::HSTRING,
    ) -> windows_core::Result<CoreWebView2WebResourceRequest>
    where
        P2: windows_core::Param<
                super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
            >,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWebResourceRequest)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(uri),
                core::mem::transmute_copy(method),
                postdata.param().abi(),
                core::mem::transmute_copy(headers),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateCoreWebView2CompositionControllerAsync<P0>(
        &self,
        parentwindow: P0,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2CompositionController>>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateCoreWebView2CompositionControllerAsync)(
                windows_core::Interface::as_raw(this),
                parentwindow.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateCoreWebView2PointerInfo(&self) -> windows_core::Result<CoreWebView2PointerInfo> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateCoreWebView2PointerInfo)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn BrowserProcessExited<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2BrowserProcessExitedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment5>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2BrowserProcessExitedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).BrowserProcessExited)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveBrowserProcessExited,
            ))
        }
    }
    pub fn CreatePrintSettings(&self) -> windows_core::Result<CoreWebView2PrintSettings> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreatePrintSettings)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn UserDataFolder(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).UserDataFolder)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ProcessInfosChanged<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment8>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ProcessInfosChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveProcessInfosChanged,
            ))
        }
    }
    pub fn GetProcessInfos(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<CoreWebView2ProcessInfo>> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetProcessInfos)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn CreateContextMenuItem<P1>(
        &self,
        label: &windows_core::HSTRING,
        iconstream: P1,
        kind: CoreWebView2ContextMenuItemKind,
    ) -> windows_core::Result<CoreWebView2ContextMenuItem>
    where
        P1: windows_core::Param<
                super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
            >,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment9>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateContextMenuItem)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(label),
                iconstream.param().abi(),
                kind,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateAsync() -> windows_core::Result<windows_future::IAsyncOperation<Self>> {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn CreateWithOptionsAsync<P2>(
        browserexecutablefolder: &windows_core::HSTRING,
        userdatafolder: &windows_core::HSTRING,
        options: P2,
    ) -> windows_core::Result<windows_future::IAsyncOperation<Self>>
    where
        P2: windows_core::Param<CoreWebView2EnvironmentOptions>,
    {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateWithOptionsAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(browserexecutablefolder),
                core::mem::transmute_copy(userdatafolder),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        })
    }
    pub fn GetAvailableBrowserVersionString() -> windows_core::Result<windows_core::HSTRING> {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetAvailableBrowserVersionString)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn GetAvailableBrowserVersionString2(
        browserexecutablefolder: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_core::HSTRING> {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetAvailableBrowserVersionString2)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(browserexecutablefolder),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn CompareBrowserVersionString(
        browserversionstring1: &windows_core::HSTRING,
        browserversionstring2: &windows_core::HSTRING,
    ) -> windows_core::Result<i32> {
        Self::ICoreWebView2EnvironmentStatics(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CompareBrowserVersionString)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(browserversionstring1),
                core::mem::transmute_copy(browserversionstring2),
                &mut result__,
            )
            .map(|| result__)
        })
    }
    pub fn GetAvailableBrowserVersionStringWithOptions<P1>(
        browserexecutablefolder: &windows_core::HSTRING,
        options: P1,
    ) -> windows_core::Result<windows_core::HSTRING>
    where
        P1: windows_core::Param<CoreWebView2EnvironmentOptions>,
    {
        Self::ICoreWebView2EnvironmentStatics2(|this| unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetAvailableBrowserVersionStringWithOptions)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(browserexecutablefolder),
                options.param().abi(),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        })
    }
    pub fn CreateCoreWebView2ControllerAsync2<P0, P1>(
        &self,
        parentwindow: P0,
        options: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2Controller>>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
        P1: windows_core::Param<CoreWebView2ControllerOptions>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateCoreWebView2ControllerAsync)(
                windows_core::Interface::as_raw(this),
                parentwindow.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CreateCoreWebView2CompositionControllerAsync2<P0, P1>(
        &self,
        parentwindow: P0,
        options: P1,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2CompositionController>>
    where
        P0: windows_core::Param<CoreWebView2ControllerWindowReference>,
        P1: windows_core::Param<CoreWebView2ControllerOptions>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Environment_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CreateCoreWebView2CompositionControllerAsync)(
                windows_core::Interface::as_raw(this),
                parentwindow.param().abi(),
                options.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    fn ICoreWebView2EnvironmentStatics<
        R,
        F: FnOnce(&ICoreWebView2EnvironmentStatics) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreWebView2Environment,
            ICoreWebView2EnvironmentStatics,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    fn ICoreWebView2EnvironmentStatics2<
        R,
        F: FnOnce(&ICoreWebView2EnvironmentStatics2) -> windows_core::Result<R>,
    >(
        callback: F,
    ) -> windows_core::Result<R> {
        static SHARED: windows_core::imp::FactoryCache<
            CoreWebView2Environment,
            ICoreWebView2EnvironmentStatics2,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
}
impl windows_core::RuntimeType for CoreWebView2Environment {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Environment>();
}
unsafe impl windows_core::Interface for CoreWebView2Environment {
    type Vtable = <ICoreWebView2Environment as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Environment as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2Environment {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Environment";
}
unsafe impl Send for CoreWebView2Environment {}
unsafe impl Sync for CoreWebView2Environment {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2EnvironmentOptions(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2EnvironmentOptions,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2EnvironmentOptions {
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
            CoreWebView2EnvironmentOptions,
            windows_core::imp::IGenericFactory,
        > = windows_core::imp::FactoryCache::new();
        SHARED.call(callback)
    }
    pub fn AdditionalBrowserArguments(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AdditionalBrowserArguments)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetAdditionalBrowserArguments(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAdditionalBrowserArguments)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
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
    pub fn TargetCompatibleBrowserVersion(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TargetCompatibleBrowserVersion)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetTargetCompatibleBrowserVersion(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTargetCompatibleBrowserVersion)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AllowSingleSignOnUsingOSPrimaryAccount(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowSingleSignOnUsingOSPrimaryAccount)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowSingleSignOnUsingOSPrimaryAccount(
        &self,
        value: bool,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowSingleSignOnUsingOSPrimaryAccount)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ExclusiveUserDataFolderAccess(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ExclusiveUserDataFolderAccess)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetExclusiveUserDataFolderAccess(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetExclusiveUserDataFolderAccess)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsCustomCrashReportingEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsCustomCrashReportingEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsCustomCrashReportingEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsCustomCrashReportingEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn EnableTrackingPrevention(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EnableTrackingPrevention)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetEnableTrackingPrevention(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions5>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetEnableTrackingPrevention)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn AreBrowserExtensionsEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AreBrowserExtensionsEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAreBrowserExtensionsEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions6>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAreBrowserExtensionsEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ChannelSearchKind(&self) -> windows_core::Result<CoreWebView2ChannelSearchKind> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ChannelSearchKind)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetChannelSearchKind(
        &self,
        value: CoreWebView2ChannelSearchKind,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions7>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetChannelSearchKind)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ReleaseChannels(&self) -> windows_core::Result<CoreWebView2ReleaseChannels> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ReleaseChannels)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetReleaseChannels(
        &self,
        value: CoreWebView2ReleaseChannels,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions7>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetReleaseChannels)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ScrollBarStyle(&self) -> windows_core::Result<CoreWebView2ScrollbarStyle> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ScrollBarStyle)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetScrollBarStyle(&self, value: CoreWebView2ScrollbarStyle) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions8>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetScrollBarStyle)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn CustomSchemeRegistrations(
        &self,
    ) -> windows_core::Result<windows_collections::IVector<CoreWebView2CustomSchemeRegistration>>
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions_Manual3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CustomSchemeRegistrations)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetCustomSchemeRegistrations<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<windows_collections::IVector<CoreWebView2CustomSchemeRegistration>>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2EnvironmentOptions_Manual3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetCustomSchemeRegistrations)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2EnvironmentOptions {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2EnvironmentOptions>();
}
unsafe impl windows_core::Interface for CoreWebView2EnvironmentOptions {
    type Vtable = <ICoreWebView2EnvironmentOptions as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2EnvironmentOptions as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2EnvironmentOptions {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2EnvironmentOptions";
}
unsafe impl Send for CoreWebView2EnvironmentOptions {}
unsafe impl Sync for CoreWebView2EnvironmentOptions {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ExecuteScriptResult(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ExecuteScriptResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ExecuteScriptResult {
    pub fn Succeeded(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Succeeded)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ResultAsJson(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResultAsJson)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Exception(&self) -> windows_core::Result<CoreWebView2ScriptException> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Exception)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn TryGetResultAsString(
        &self,
        stringresult: &mut windows_core::HSTRING,
    ) -> windows_core::Result<i32> {
        let this = &windows_core::Interface::cast::<ICoreWebView2ExecuteScriptResult_Manual>(self)?;
        if core::mem::needs_drop::<windows_core::HSTRING>() {
            *stringresult = unsafe { core::mem::zeroed() };
        }
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).TryGetResultAsString)(
                windows_core::Interface::as_raw(this),
                stringresult as *mut _ as _,
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ExecuteScriptResult {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ExecuteScriptResult>();
}
unsafe impl windows_core::Interface for CoreWebView2ExecuteScriptResult {
    type Vtable = <ICoreWebView2ExecuteScriptResult as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ExecuteScriptResult as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ExecuteScriptResult {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ExecuteScriptResult";
}
unsafe impl Send for CoreWebView2ExecuteScriptResult {}
unsafe impl Sync for CoreWebView2ExecuteScriptResult {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2FaviconImageFormat(pub i32);
impl CoreWebView2FaviconImageFormat {
    pub const Png: Self = Self(0);
    pub const Jpeg: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2FaviconImageFormat {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2FaviconImageFormat {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2FaviconImageFormat;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2FaviconImageFormat",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2File(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2File,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2File {
    pub fn Path(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Path)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2File {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2File>();
}
unsafe impl windows_core::Interface for CoreWebView2File {
    type Vtable = <ICoreWebView2File as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2File as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2File {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2File";
}
unsafe impl Send for CoreWebView2File {}
unsafe impl Sync for CoreWebView2File {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2FileSystemHandle(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2FileSystemHandle,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2FileSystemHandle {
    pub fn Kind(&self) -> windows_core::Result<CoreWebView2FileSystemHandleKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Path(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Path)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Permission(&self) -> windows_core::Result<CoreWebView2FileSystemHandlePermission> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Permission)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2FileSystemHandle {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2FileSystemHandle>();
}
unsafe impl windows_core::Interface for CoreWebView2FileSystemHandle {
    type Vtable = <ICoreWebView2FileSystemHandle as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2FileSystemHandle as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2FileSystemHandle {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2FileSystemHandle";
}
unsafe impl Send for CoreWebView2FileSystemHandle {}
unsafe impl Sync for CoreWebView2FileSystemHandle {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2FileSystemHandleKind(pub i32);
impl CoreWebView2FileSystemHandleKind {
    pub const File: Self = Self(0);
    pub const Directory: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2FileSystemHandleKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2FileSystemHandleKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2FileSystemHandleKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2FileSystemHandleKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2FileSystemHandlePermission(pub i32);
impl CoreWebView2FileSystemHandlePermission {
    pub const ReadOnly: Self = Self(0);
    pub const ReadWrite: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2FileSystemHandlePermission {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2FileSystemHandlePermission {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2FileSystemHandlePermission;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2FileSystemHandlePermission",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Frame(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Frame,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Frame {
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
    pub fn NameChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).NameChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveNameChanged,
            ))
        }
    }
    pub fn Destroyed<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).Destroyed)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveDestroyed,
            ))
        }
    }
    pub fn RemoveHostObjectFromScript(
        &self,
        name: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveHostObjectFromScript)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
            )
            .ok()
        }
    }
    pub fn IsDestroyed(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsDestroyed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn NavigationStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2NavigationStartingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame2>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NavigationStartingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).NavigationStarting)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveNavigationStarting,
            ))
        }
    }
    pub fn ContentLoading<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2ContentLoadingEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame2>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ContentLoadingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ContentLoading)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveContentLoading,
            ))
        }
    }
    pub fn NavigationCompleted<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2NavigationCompletedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame2>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2NavigationCompletedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).NavigationCompleted)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveNavigationCompleted,
            ))
        }
    }
    pub fn DOMContentLoaded<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2DOMContentLoadedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame2>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2DOMContentLoadedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).DOMContentLoaded)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveDOMContentLoaded,
            ))
        }
    }
    pub fn WebMessageReceived<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2WebMessageReceivedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame2>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2WebMessageReceivedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).WebMessageReceived)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveWebMessageReceived,
            ))
        }
    }
    pub fn ExecuteScriptAsync(
        &self,
        javascript: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<windows_core::HSTRING>> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ExecuteScriptAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(javascript),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PostWebMessageAsJson(
        &self,
        webmessageasjson: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).PostWebMessageAsJson)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(webmessageasjson),
            )
            .ok()
        }
    }
    pub fn PostWebMessageAsString(
        &self,
        webmessageasstring: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).PostWebMessageAsString)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(webmessageasstring),
            )
            .ok()
        }
    }
    pub fn PermissionRequested<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<CoreWebView2PermissionRequestedEventArgs>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame3>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2PermissionRequestedEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PermissionRequested)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePermissionRequested,
            ))
        }
    }
    pub fn PostSharedBufferToScript<P0>(
        &self,
        sharedbuffer: P0,
        access: CoreWebView2SharedBufferAccess,
        additionaldataasjson: &windows_core::HSTRING,
    ) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2SharedBuffer>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame4>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).PostSharedBufferToScript)(
                windows_core::Interface::as_raw(this),
                sharedbuffer.param().abi(),
                access,
                core::mem::transmute_copy(additionaldataasjson),
            )
            .ok()
        }
    }
    pub fn FrameId(&self) -> windows_core::Result<u32> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FrameId)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ScreenCaptureStarting<F>(
        &self,
        handler: F,
    ) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<Self>,
                windows_core::Ref<CoreWebView2ScreenCaptureStartingEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Frame6>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            CoreWebView2ScreenCaptureStartingEventArgs,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ScreenCaptureStarting)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveScreenCaptureStarting,
            ))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2Frame {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Frame>();
}
unsafe impl windows_core::Interface for CoreWebView2Frame {
    type Vtable = <ICoreWebView2Frame as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Frame as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2Frame {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Frame";
}
unsafe impl Send for CoreWebView2Frame {}
unsafe impl Sync for CoreWebView2Frame {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2FrameCreatedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2FrameCreatedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2FrameCreatedEventArgs {
    pub fn Frame(&self) -> windows_core::Result<CoreWebView2Frame> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Frame)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2FrameCreatedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2FrameCreatedEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2FrameCreatedEventArgs {
    type Vtable = <ICoreWebView2FrameCreatedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2FrameCreatedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2FrameCreatedEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2FrameCreatedEventArgs";
}
unsafe impl Send for CoreWebView2FrameCreatedEventArgs {}
unsafe impl Sync for CoreWebView2FrameCreatedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2FrameInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2FrameInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2FrameInfo {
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
    pub fn Source(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Source)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ParentFrameInfo(&self) -> windows_core::Result<Self> {
        let this = &windows_core::Interface::cast::<ICoreWebView2FrameInfo2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ParentFrameInfo)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FrameId(&self) -> windows_core::Result<u32> {
        let this = &windows_core::Interface::cast::<ICoreWebView2FrameInfo2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FrameId)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn FrameKind(&self) -> windows_core::Result<CoreWebView2FrameKind> {
        let this = &windows_core::Interface::cast::<ICoreWebView2FrameInfo2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FrameKind)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2FrameInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2FrameInfo>();
}
unsafe impl windows_core::Interface for CoreWebView2FrameInfo {
    type Vtable = <ICoreWebView2FrameInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2FrameInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2FrameInfo {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2FrameInfo";
}
unsafe impl Send for CoreWebView2FrameInfo {}
unsafe impl Sync for CoreWebView2FrameInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2FrameKind(pub i32);
impl CoreWebView2FrameKind {
    pub const Unknown: Self = Self(0);
    pub const MainFrame: Self = Self(1);
    pub const Iframe: Self = Self(2);
    pub const Embed: Self = Self(3);
    pub const Object: Self = Self(4);
}
impl windows_core::imp::TypeKind for CoreWebView2FrameKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2FrameKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2FrameKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2FrameKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2HostResourceAccessKind(pub i32);
impl CoreWebView2HostResourceAccessKind {
    pub const Deny: Self = Self(0);
    pub const Allow: Self = Self(1);
    pub const DenyCors: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2HostResourceAccessKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2HostResourceAccessKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2HostResourceAccessKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2HostResourceAccessKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2HttpHeadersCollectionIterator(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2HttpHeadersCollectionIterator,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    CoreWebView2HttpHeadersCollectionIterator,
    windows_collections::IIterator<
        windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
    >
);
impl CoreWebView2HttpHeadersCollectionIterator {
    pub fn Current(
        &self,
    ) -> windows_core::Result<
        windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
    > {
        let this = &windows_core::Interface::cast::<
            windows_collections::IIterator<
                windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
            >,
        >(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Current)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn HasCurrent(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<
            windows_collections::IIterator<
                windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
            >,
        >(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HasCurrent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MoveNext(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<
            windows_collections::IIterator<
                windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
            >,
        >(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MoveNext)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetMany(
        &self,
        items: &mut [Option<
            windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
        >],
    ) -> windows_core::Result<u32> {
        let this = &windows_core::Interface::cast::<
            windows_collections::IIterator<
                windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
            >,
        >(self)?;
        if core::mem::needs_drop::<
            Option<
                windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
            >,
        >() {
            items.fill_with(|| unsafe { core::mem::zeroed() });
        }
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetMany)(
                windows_core::Interface::as_raw(this),
                items.len().try_into().unwrap(),
                core::mem::transmute_copy(&items),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2HttpHeadersCollectionIterator {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2HttpHeadersCollectionIterator,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2HttpHeadersCollectionIterator {
    type Vtable = <ICoreWebView2HttpHeadersCollectionIterator as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2HttpHeadersCollectionIterator as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2HttpHeadersCollectionIterator {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2HttpHeadersCollectionIterator";
}
unsafe impl Send for CoreWebView2HttpHeadersCollectionIterator {}
unsafe impl Sync for CoreWebView2HttpHeadersCollectionIterator {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2HttpRequestHeaders(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2HttpRequestHeaders,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    CoreWebView2HttpRequestHeaders,
    windows_collections::IIterable<
        windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
    >
);
impl CoreWebView2HttpRequestHeaders {
    pub fn GetHeader(
        &self,
        name: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetHeader)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn GetHeaders(
        &self,
        name: &windows_core::HSTRING,
    ) -> windows_core::Result<CoreWebView2HttpHeadersCollectionIterator> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetHeaders)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Contains(&self, name: &windows_core::HSTRING) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Contains)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHeader(
        &self,
        name: &windows_core::HSTRING,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHeader)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn RemoveHeader(&self, name: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).RemoveHeader)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
            )
            .ok()
        }
    }
    pub fn First(
        &self,
    ) -> windows_core::Result<
        windows_collections::IIterator<
            windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
        >,
    > {
        let this = &windows_core::Interface::cast::<
            windows_collections::IIterable<
                windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
            >,
        >(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).First)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2HttpRequestHeaders {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2HttpRequestHeaders>();
}
unsafe impl windows_core::Interface for CoreWebView2HttpRequestHeaders {
    type Vtable = <ICoreWebView2HttpRequestHeaders as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2HttpRequestHeaders as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2HttpRequestHeaders {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2HttpRequestHeaders";
}
unsafe impl Send for CoreWebView2HttpRequestHeaders {}
unsafe impl Sync for CoreWebView2HttpRequestHeaders {}
impl IntoIterator for CoreWebView2HttpRequestHeaders {
    type Item = windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>;
    type IntoIter = windows_collections::BufferedIterator<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(&self)
    }
}
impl IntoIterator for &CoreWebView2HttpRequestHeaders {
    type Item = windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>;
    type IntoIter = windows_collections::BufferedIterator<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        windows_collections::BufferedIterator::new(self.First().unwrap())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2HttpResponseHeaders(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2HttpResponseHeaders,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    CoreWebView2HttpResponseHeaders,
    windows_collections::IIterable<
        windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
    >
);
impl CoreWebView2HttpResponseHeaders {
    pub fn AppendHeader(
        &self,
        name: &windows_core::HSTRING,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).AppendHeader)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Contains(&self, name: &windows_core::HSTRING) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Contains)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetHeader(
        &self,
        name: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetHeader)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn GetHeaders(
        &self,
        name: &windows_core::HSTRING,
    ) -> windows_core::Result<CoreWebView2HttpHeadersCollectionIterator> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetHeaders)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn First(
        &self,
    ) -> windows_core::Result<
        windows_collections::IIterator<
            windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
        >,
    > {
        let this = &windows_core::Interface::cast::<
            windows_collections::IIterable<
                windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>,
            >,
        >(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).First)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2HttpResponseHeaders {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2HttpResponseHeaders>();
}
unsafe impl windows_core::Interface for CoreWebView2HttpResponseHeaders {
    type Vtable = <ICoreWebView2HttpResponseHeaders as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2HttpResponseHeaders as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2HttpResponseHeaders {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2HttpResponseHeaders";
}
unsafe impl Send for CoreWebView2HttpResponseHeaders {}
unsafe impl Sync for CoreWebView2HttpResponseHeaders {}
impl IntoIterator for CoreWebView2HttpResponseHeaders {
    type Item = windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>;
    type IntoIter = windows_collections::BufferedIterator<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        IntoIterator::into_iter(&self)
    }
}
impl IntoIterator for &CoreWebView2HttpResponseHeaders {
    type Item = windows_collections::IKeyValuePair<windows_core::HSTRING, windows_core::HSTRING>;
    type IntoIter = windows_collections::BufferedIterator<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        windows_collections::BufferedIterator::new(self.First().unwrap())
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2KeyEventKind(pub i32);
impl CoreWebView2KeyEventKind {
    pub const KeyDown: Self = Self(0);
    pub const KeyUp: Self = Self(1);
    pub const SystemKeyDown: Self = Self(2);
    pub const SystemKeyUp: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreWebView2KeyEventKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2KeyEventKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2KeyEventKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2KeyEventKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2LaunchingExternalUriSchemeEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2LaunchingExternalUriSchemeEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2LaunchingExternalUriSchemeEventArgs {
    pub fn Uri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn InitiatingOrigin(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InitiatingOrigin)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsUserInitiated(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsUserInitiated)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Cancel(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cancel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCancel(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2LaunchingExternalUriSchemeEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2LaunchingExternalUriSchemeEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2LaunchingExternalUriSchemeEventArgs {
    type Vtable =
        <ICoreWebView2LaunchingExternalUriSchemeEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2LaunchingExternalUriSchemeEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2LaunchingExternalUriSchemeEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2LaunchingExternalUriSchemeEventArgs";
}
unsafe impl Send for CoreWebView2LaunchingExternalUriSchemeEventArgs {}
unsafe impl Sync for CoreWebView2LaunchingExternalUriSchemeEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2MemoryUsageTargetLevel(pub i32);
impl CoreWebView2MemoryUsageTargetLevel {
    pub const Normal: Self = Self(0);
    pub const Low: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2MemoryUsageTargetLevel {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2MemoryUsageTargetLevel {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2MemoryUsageTargetLevel;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2MemoryUsageTargetLevel",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2MouseEventKind(pub i32);
impl CoreWebView2MouseEventKind {
    pub const HorizontalWheel: Self = Self(526);
    pub const LeftButtonDoubleClick: Self = Self(515);
    pub const LeftButtonDown: Self = Self(513);
    pub const LeftButtonUp: Self = Self(514);
    pub const Leave: Self = Self(675);
    pub const MiddleButtonDoubleClick: Self = Self(521);
    pub const MiddleButtonDown: Self = Self(519);
    pub const MiddleButtonUp: Self = Self(520);
    pub const Move: Self = Self(512);
    pub const RightButtonDoubleClick: Self = Self(518);
    pub const RightButtonDown: Self = Self(516);
    pub const RightButtonUp: Self = Self(517);
    pub const Wheel: Self = Self(522);
    pub const XButtonDoubleClick: Self = Self(525);
    pub const XButtonDown: Self = Self(523);
    pub const XButtonUp: Self = Self(524);
    pub const NonClientRightButtonDown: Self = Self(164);
    pub const NonClientRightButtonUp: Self = Self(165);
}
impl windows_core::imp::TypeKind for CoreWebView2MouseEventKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2MouseEventKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2MouseEventKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2MouseEventKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2MouseEventVirtualKeys(pub u32);
impl CoreWebView2MouseEventVirtualKeys {
    pub const None: Self = Self(0);
    pub const LeftButton: Self = Self(1);
    pub const RightButton: Self = Self(2);
    pub const Shift: Self = Self(4);
    pub const Control: Self = Self(8);
    pub const MiddleButton: Self = Self(16);
    pub const XButton1: Self = Self(32);
    pub const XButton2: Self = Self(64);
}
impl windows_core::imp::TypeKind for CoreWebView2MouseEventVirtualKeys {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2MouseEventVirtualKeys {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2MouseEventVirtualKeys;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2MouseEventVirtualKeys",
    );
}
impl CoreWebView2MouseEventVirtualKeys {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreWebView2MouseEventVirtualKeys {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreWebView2MouseEventVirtualKeys {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreWebView2MouseEventVirtualKeys {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreWebView2MouseEventVirtualKeys {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreWebView2MouseEventVirtualKeys {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2MoveFocusReason(pub i32);
impl CoreWebView2MoveFocusReason {
    pub const Programmatic: Self = Self(0);
    pub const Next: Self = Self(1);
    pub const Previous: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2MoveFocusReason {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2MoveFocusReason {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2MoveFocusReason;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2MoveFocusReason",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2MoveFocusRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2MoveFocusRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2MoveFocusRequestedEventArgs {
    pub fn Reason(&self) -> windows_core::Result<CoreWebView2MoveFocusReason> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Reason)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2MoveFocusRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2MoveFocusRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2MoveFocusRequestedEventArgs {
    type Vtable = <ICoreWebView2MoveFocusRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2MoveFocusRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2MoveFocusRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2MoveFocusRequestedEventArgs";
}
unsafe impl Send for CoreWebView2MoveFocusRequestedEventArgs {}
unsafe impl Sync for CoreWebView2MoveFocusRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NavigationCompletedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NavigationCompletedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2NavigationCompletedEventArgs {
    pub fn IsSuccess(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSuccess)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn WebErrorStatus(&self) -> windows_core::Result<CoreWebView2WebErrorStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WebErrorStatus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn NavigationId(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NavigationId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn HttpStatusCode(&self) -> windows_core::Result<i32> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2NavigationCompletedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HttpStatusCode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2NavigationCompletedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NavigationCompletedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NavigationCompletedEventArgs {
    type Vtable = <ICoreWebView2NavigationCompletedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NavigationCompletedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2NavigationCompletedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NavigationCompletedEventArgs";
}
unsafe impl Send for CoreWebView2NavigationCompletedEventArgs {}
unsafe impl Sync for CoreWebView2NavigationCompletedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2NavigationKind(pub i32);
impl CoreWebView2NavigationKind {
    pub const Reload: Self = Self(0);
    pub const BackOrForward: Self = Self(1);
    pub const NewDocument: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2NavigationKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2NavigationKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2NavigationKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2NavigationKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NavigationStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NavigationStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2NavigationStartingEventArgs {
    pub fn Uri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsUserInitiated(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsUserInitiated)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsRedirected(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsRedirected)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RequestHeaders(&self) -> windows_core::Result<CoreWebView2HttpRequestHeaders> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RequestHeaders)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Cancel(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cancel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCancel(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn NavigationId(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NavigationId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AdditionalAllowedFrameAncestors(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2NavigationStartingEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AdditionalAllowedFrameAncestors)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetAdditionalAllowedFrameAncestors(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2NavigationStartingEventArgs2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAdditionalAllowedFrameAncestors)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn NavigationKind(&self) -> windows_core::Result<CoreWebView2NavigationKind> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2NavigationStartingEventArgs3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).NavigationKind)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2NavigationStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NavigationStartingEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NavigationStartingEventArgs {
    type Vtable = <ICoreWebView2NavigationStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NavigationStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2NavigationStartingEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NavigationStartingEventArgs";
}
unsafe impl Send for CoreWebView2NavigationStartingEventArgs {}
unsafe impl Sync for CoreWebView2NavigationStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NewWindowRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NewWindowRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2NewWindowRequestedEventArgs {
    pub fn Uri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn NewWindow(&self) -> windows_core::Result<CoreWebView2> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NewWindow)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetNewWindow<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetNewWindow)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsUserInitiated(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsUserInitiated)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn WindowFeatures(&self) -> windows_core::Result<CoreWebView2WindowFeatures> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WindowFeatures)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2NewWindowRequestedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Name)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn OriginalSourceFrameInfo(&self) -> windows_core::Result<CoreWebView2FrameInfo> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2NewWindowRequestedEventArgs3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).OriginalSourceFrameInfo)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2NewWindowRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NewWindowRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NewWindowRequestedEventArgs {
    type Vtable = <ICoreWebView2NewWindowRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NewWindowRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2NewWindowRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NewWindowRequestedEventArgs";
}
unsafe impl Send for CoreWebView2NewWindowRequestedEventArgs {}
unsafe impl Sync for CoreWebView2NewWindowRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NonClientRegionChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NonClientRegionChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2NonClientRegionChangedEventArgs {
    pub fn RegionKind(&self) -> windows_core::Result<CoreWebView2NonClientRegionKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RegionKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2NonClientRegionChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NonClientRegionChangedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NonClientRegionChangedEventArgs {
    type Vtable = <ICoreWebView2NonClientRegionChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NonClientRegionChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2NonClientRegionChangedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NonClientRegionChangedEventArgs";
}
unsafe impl Send for CoreWebView2NonClientRegionChangedEventArgs {}
unsafe impl Sync for CoreWebView2NonClientRegionChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2NonClientRegionKind(pub i32);
impl CoreWebView2NonClientRegionKind {
    pub const Nowhere: Self = Self(0);
    pub const Client: Self = Self(1);
    pub const Caption: Self = Self(2);
    pub const Minimize: Self = Self(8);
    pub const Maximize: Self = Self(9);
    pub const Close: Self = Self(20);
}
impl windows_core::imp::TypeKind for CoreWebView2NonClientRegionKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2NonClientRegionKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2NonClientRegionKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2NonClientRegionKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Notification(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Notification,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Notification {
    pub fn Body(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Body)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Direction(&self) -> windows_core::Result<CoreWebView2TextDirectionKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Direction)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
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
    pub fn Tag(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Tag)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IconUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IconUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Title)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn BadgeUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BadgeUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn BodyImageUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).BodyImageUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ShouldRenotify(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldRenotify)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RequiresInteraction(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RequiresInteraction)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsSilent(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsSilent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Timestamp(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Timestamp)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn CloseRequested<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).CloseRequested)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveCloseRequested,
            ))
        }
    }
    pub fn ReportShown(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ReportShown)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
    pub fn ReportClicked(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ReportClicked)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
    pub fn ReportClosed(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).ReportClosed)(windows_core::Interface::as_raw(
                self,
            ))
            .ok()
        }
    }
    pub fn VibrationPattern(&self) -> windows_core::Result<windows_collections::IVectorView<u64>> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Notification_Manual2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).VibrationPattern)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2Notification {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Notification>();
}
unsafe impl windows_core::Interface for CoreWebView2Notification {
    type Vtable = <ICoreWebView2Notification as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Notification as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2Notification {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Notification";
}
unsafe impl Send for CoreWebView2Notification {}
unsafe impl Sync for CoreWebView2Notification {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2NotificationReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2NotificationReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2NotificationReceivedEventArgs {
    pub fn SenderOrigin(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SenderOrigin)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Notification(&self) -> windows_core::Result<CoreWebView2Notification> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Notification)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2NotificationReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2NotificationReceivedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2NotificationReceivedEventArgs {
    type Vtable = <ICoreWebView2NotificationReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2NotificationReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2NotificationReceivedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2NotificationReceivedEventArgs";
}
unsafe impl Send for CoreWebView2NotificationReceivedEventArgs {}
unsafe impl Sync for CoreWebView2NotificationReceivedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PdfToolbarItems(pub u32);
impl CoreWebView2PdfToolbarItems {
    pub const None: Self = Self(0);
    pub const Save: Self = Self(1);
    pub const Print: Self = Self(2);
    pub const SaveAs: Self = Self(4);
    pub const ZoomIn: Self = Self(8);
    pub const ZoomOut: Self = Self(16);
    pub const Rotate: Self = Self(32);
    pub const FitPage: Self = Self(64);
    pub const PageLayout: Self = Self(128);
    pub const Bookmarks: Self = Self(256);
    pub const PageSelector: Self = Self(512);
    pub const Search: Self = Self(1024);
    pub const FullScreen: Self = Self(2048);
    pub const MoreSettings: Self = Self(4096);
}
impl windows_core::imp::TypeKind for CoreWebView2PdfToolbarItems {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PdfToolbarItems {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PdfToolbarItems;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PdfToolbarItems",
    );
}
impl CoreWebView2PdfToolbarItems {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreWebView2PdfToolbarItems {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreWebView2PdfToolbarItems {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreWebView2PdfToolbarItems {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreWebView2PdfToolbarItems {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreWebView2PdfToolbarItems {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PermissionKind(pub i32);
impl CoreWebView2PermissionKind {
    pub const UnknownPermission: Self = Self(0);
    pub const Microphone: Self = Self(1);
    pub const Camera: Self = Self(2);
    pub const Geolocation: Self = Self(3);
    pub const Notifications: Self = Self(4);
    pub const OtherSensors: Self = Self(5);
    pub const ClipboardRead: Self = Self(6);
    pub const MultipleAutomaticDownloads: Self = Self(7);
    pub const FileReadWrite: Self = Self(8);
    pub const Autoplay: Self = Self(9);
    pub const LocalFonts: Self = Self(10);
    pub const MidiSystemExclusiveMessages: Self = Self(11);
    pub const WindowManagement: Self = Self(12);
}
impl windows_core::imp::TypeKind for CoreWebView2PermissionKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PermissionKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PermissionKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PermissionKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2PermissionRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2PermissionRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2PermissionRequestedEventArgs {
    pub fn Uri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PermissionKind(&self) -> windows_core::Result<CoreWebView2PermissionKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PermissionKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn IsUserInitiated(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsUserInitiated)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn State(&self) -> windows_core::Result<CoreWebView2PermissionState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).State)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetState(&self, value: CoreWebView2PermissionState) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetState)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2PermissionRequestedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Handled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2PermissionRequestedEventArgs2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetHandled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn SavesInProfile(&self) -> windows_core::Result<bool> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2PermissionRequestedEventArgs3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SavesInProfile)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSavesInProfile(&self, value: bool) -> windows_core::Result<()> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2PermissionRequestedEventArgs3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetSavesInProfile)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2PermissionRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2PermissionRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2PermissionRequestedEventArgs {
    type Vtable = <ICoreWebView2PermissionRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2PermissionRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2PermissionRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2PermissionRequestedEventArgs";
}
unsafe impl Send for CoreWebView2PermissionRequestedEventArgs {}
unsafe impl Sync for CoreWebView2PermissionRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2PermissionSetting(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2PermissionSetting,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2PermissionSetting {
    pub fn PermissionKind(&self) -> windows_core::Result<CoreWebView2PermissionKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PermissionKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PermissionOrigin(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PermissionOrigin)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PermissionState(&self) -> windows_core::Result<CoreWebView2PermissionState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PermissionState)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2PermissionSetting {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2PermissionSetting>();
}
unsafe impl windows_core::Interface for CoreWebView2PermissionSetting {
    type Vtable = <ICoreWebView2PermissionSetting as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2PermissionSetting as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2PermissionSetting {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2PermissionSetting";
}
unsafe impl Send for CoreWebView2PermissionSetting {}
unsafe impl Sync for CoreWebView2PermissionSetting {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PermissionState(pub i32);
impl CoreWebView2PermissionState {
    pub const Default: Self = Self(0);
    pub const Allow: Self = Self(1);
    pub const Deny: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2PermissionState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PermissionState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PermissionState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PermissionState",
    );
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PhysicalKeyStatus {
    pub RepeatCount: u32,
    pub ScanCode: u32,
    pub IsExtendedKey: i32,
    pub IsMenuKeyDown: i32,
    pub WasKeyDown: i32,
    pub IsKeyReleased: i32,
}
impl windows_core::imp::TypeKind for CoreWebView2PhysicalKeyStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PhysicalKeyStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"struct(Microsoft.Web.WebView2.Core.CoreWebView2PhysicalKeyStatus;u4;u4;i4;i4;i4;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PhysicalKeyStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PointerEventKind(pub i32);
impl CoreWebView2PointerEventKind {
    pub const Activate: Self = Self(587);
    pub const Down: Self = Self(582);
    pub const Enter: Self = Self(585);
    pub const Leave: Self = Self(586);
    pub const Up: Self = Self(583);
    pub const Update: Self = Self(581);
}
impl windows_core::imp::TypeKind for CoreWebView2PointerEventKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PointerEventKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PointerEventKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PointerEventKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2PointerInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2PointerInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2PointerInfo {
    pub fn PointerKind(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPointerKind(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPointerKind)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PointerId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPointerId(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPointerId)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn FrameId(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FrameId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetFrameId(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetFrameId)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PointerFlags(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerFlags)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPointerFlags(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPointerFlags)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PointerDeviceRect(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PointerDeviceRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPointerDeviceRect(
        &self,
        value: super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPointerDeviceRect)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DisplayRect(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayRect)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDisplayRect(
        &self,
        value: super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDisplayRect)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PixelLocation(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PixelLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPixelLocation(
        &self,
        value: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPixelLocation)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn HimetricLocation(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HimetricLocation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHimetricLocation(
        &self,
        value: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHimetricLocation)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PixelLocationRaw(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PixelLocationRaw)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPixelLocationRaw(
        &self,
        value: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPixelLocationRaw)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn HimetricLocationRaw(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Point> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HimetricLocationRaw)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHimetricLocationRaw(
        &self,
        value: super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHimetricLocationRaw)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Time(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Time)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTime(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTime)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn HistoryCount(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HistoryCount)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHistoryCount(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHistoryCount)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn InputData(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).InputData)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetInputData(&self, value: i32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetInputData)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn KeyStates(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).KeyStates)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetKeyStates(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetKeyStates)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PerformanceCount(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PerformanceCount)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPerformanceCount(&self, value: u64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPerformanceCount)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ButtonChangeKind(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ButtonChangeKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetButtonChangeKind(&self, value: i32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetButtonChangeKind)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PenFlags(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PenFlags)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPenFlags(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPenFlags)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PenMask(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PenMask)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPenMask(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPenMask)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PenPressure(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PenPressure)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPenPressure(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPenPressure)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PenRotation(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PenRotation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPenRotation(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPenRotation)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PenTiltX(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PenTiltX)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPenTiltX(&self, value: i32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPenTiltX)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PenTiltY(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PenTiltY)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPenTiltY(&self, value: i32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPenTiltY)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TouchFlags(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TouchFlags)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTouchFlags(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTouchFlags)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TouchMask(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TouchMask)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTouchMask(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTouchMask)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TouchContact(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TouchContact)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTouchContact(
        &self,
        value: super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTouchContact)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TouchContactRaw(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Rect> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TouchContactRaw)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTouchContactRaw(
        &self,
        value: super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTouchContactRaw)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TouchOrientation(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TouchOrientation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTouchOrientation(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTouchOrientation)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn TouchPressure(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TouchPressure)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetTouchPressure(&self, value: u32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetTouchPressure)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2PointerInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2PointerInfo>();
}
unsafe impl windows_core::Interface for CoreWebView2PointerInfo {
    type Vtable = <ICoreWebView2PointerInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2PointerInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2PointerInfo {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2PointerInfo";
}
unsafe impl Send for CoreWebView2PointerInfo {}
unsafe impl Sync for CoreWebView2PointerInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PreferredColorScheme(pub i32);
impl CoreWebView2PreferredColorScheme {
    pub const Auto: Self = Self(0);
    pub const Light: Self = Self(1);
    pub const Dark: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2PreferredColorScheme {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PreferredColorScheme {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PreferredColorScheme;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PreferredColorScheme",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintCollation(pub i32);
impl CoreWebView2PrintCollation {
    pub const Default: Self = Self(0);
    pub const Collated: Self = Self(1);
    pub const Uncollated: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintCollation {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintCollation {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintCollation;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintCollation",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintColorMode(pub i32);
impl CoreWebView2PrintColorMode {
    pub const Default: Self = Self(0);
    pub const Color: Self = Self(1);
    pub const Grayscale: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintColorMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintColorMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintColorMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintColorMode",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintDialogKind(pub i32);
impl CoreWebView2PrintDialogKind {
    pub const Browser: Self = Self(0);
    pub const System: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintDialogKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintDialogKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintDialogKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintDialogKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintDuplex(pub i32);
impl CoreWebView2PrintDuplex {
    pub const Default: Self = Self(0);
    pub const OneSided: Self = Self(1);
    pub const TwoSidedLongEdge: Self = Self(2);
    pub const TwoSidedShortEdge: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintDuplex {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintDuplex {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintDuplex;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintDuplex",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintMediaSize(pub i32);
impl CoreWebView2PrintMediaSize {
    pub const Default: Self = Self(0);
    pub const Custom: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintMediaSize {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintMediaSize {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintMediaSize;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintMediaSize",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintOrientation(pub i32);
impl CoreWebView2PrintOrientation {
    pub const Portrait: Self = Self(0);
    pub const Landscape: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintOrientation {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintOrientation {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintOrientation;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintOrientation",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2PrintSettings(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2PrintSettings,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2PrintSettings {
    pub fn Orientation(&self) -> windows_core::Result<CoreWebView2PrintOrientation> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Orientation)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetOrientation(&self, value: CoreWebView2PrintOrientation) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetOrientation)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ScaleFactor(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ScaleFactor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetScaleFactor(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetScaleFactor)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PageWidth(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PageWidth)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPageWidth(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPageWidth)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn PageHeight(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PageHeight)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPageHeight(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPageHeight)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MarginTop(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MarginTop)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMarginTop(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMarginTop)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MarginBottom(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MarginBottom)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMarginBottom(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMarginBottom)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MarginLeft(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MarginLeft)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMarginLeft(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMarginLeft)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn MarginRight(&self) -> windows_core::Result<f64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MarginRight)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMarginRight(&self, value: f64) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMarginRight)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ShouldPrintBackgrounds(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldPrintBackgrounds)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShouldPrintBackgrounds(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetShouldPrintBackgrounds)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ShouldPrintSelectionOnly(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldPrintSelectionOnly)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShouldPrintSelectionOnly(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetShouldPrintSelectionOnly)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ShouldPrintHeaderAndFooter(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldPrintHeaderAndFooter)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetShouldPrintHeaderAndFooter(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetShouldPrintHeaderAndFooter)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn HeaderTitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HeaderTitle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetHeaderTitle(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHeaderTitle)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn FooterUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FooterUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetFooterUri(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetFooterUri)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn PageRanges(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PageRanges)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetPageRanges(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetPageRanges)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn PagesPerSide(&self) -> windows_core::Result<i32> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PagesPerSide)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPagesPerSide(&self, value: i32) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetPagesPerSide)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn Copies(&self) -> windows_core::Result<i32> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Copies)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCopies(&self, value: i32) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetCopies)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn Collation(&self) -> windows_core::Result<CoreWebView2PrintCollation> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Collation)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCollation(&self, value: CoreWebView2PrintCollation) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetCollation)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn ColorMode(&self) -> windows_core::Result<CoreWebView2PrintColorMode> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ColorMode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetColorMode(&self, value: CoreWebView2PrintColorMode) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetColorMode)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn Duplex(&self) -> windows_core::Result<CoreWebView2PrintDuplex> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Duplex)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetDuplex(&self, value: CoreWebView2PrintDuplex) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetDuplex)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn MediaSize(&self) -> windows_core::Result<CoreWebView2PrintMediaSize> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).MediaSize)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetMediaSize(&self, value: CoreWebView2PrintMediaSize) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetMediaSize)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn PrinterName(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PrinterName)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetPrinterName(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2PrintSettings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetPrinterName)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2PrintSettings {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2PrintSettings>();
}
unsafe impl windows_core::Interface for CoreWebView2PrintSettings {
    type Vtable = <ICoreWebView2PrintSettings as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2PrintSettings as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2PrintSettings {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2PrintSettings";
}
unsafe impl Send for CoreWebView2PrintSettings {}
unsafe impl Sync for CoreWebView2PrintSettings {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2PrintStatus(pub i32);
impl CoreWebView2PrintStatus {
    pub const Succeeded: Self = Self(0);
    pub const PrinterUnavailable: Self = Self(1);
    pub const OtherError: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2PrintStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2PrintStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2PrintStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2PrintStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ProcessExtendedInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ProcessExtendedInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ProcessExtendedInfo {
    pub fn ProcessInfo(&self) -> windows_core::Result<CoreWebView2ProcessInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn AssociatedFrameInfos(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<CoreWebView2FrameInfo>> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AssociatedFrameInfos)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ProcessExtendedInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ProcessExtendedInfo>();
}
unsafe impl windows_core::Interface for CoreWebView2ProcessExtendedInfo {
    type Vtable = <ICoreWebView2ProcessExtendedInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ProcessExtendedInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ProcessExtendedInfo {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ProcessExtendedInfo";
}
unsafe impl Send for CoreWebView2ProcessExtendedInfo {}
unsafe impl Sync for CoreWebView2ProcessExtendedInfo {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ProcessFailedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ProcessFailedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ProcessFailedEventArgs {
    pub fn ProcessFailedKind(&self) -> windows_core::Result<CoreWebView2ProcessFailedKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessFailedKind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Reason(&self) -> windows_core::Result<CoreWebView2ProcessFailedReason> {
        let this = &windows_core::Interface::cast::<ICoreWebView2ProcessFailedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Reason)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ExitCode(&self) -> windows_core::Result<i32> {
        let this = &windows_core::Interface::cast::<ICoreWebView2ProcessFailedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ExitCode)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ProcessDescription(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2ProcessFailedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ProcessDescription)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn FrameInfosForFailedProcess(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<CoreWebView2FrameInfo>> {
        let this = &windows_core::Interface::cast::<ICoreWebView2ProcessFailedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FrameInfosForFailedProcess)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn FailureSourceModulePath(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2ProcessFailedEventArgs3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FailureSourceModulePath)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ProcessFailedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ProcessFailedEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2ProcessFailedEventArgs {
    type Vtable = <ICoreWebView2ProcessFailedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ProcessFailedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ProcessFailedEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedEventArgs";
}
unsafe impl Send for CoreWebView2ProcessFailedEventArgs {}
unsafe impl Sync for CoreWebView2ProcessFailedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ProcessFailedKind(pub i32);
impl CoreWebView2ProcessFailedKind {
    pub const BrowserProcessExited: Self = Self(0);
    pub const RenderProcessExited: Self = Self(1);
    pub const RenderProcessUnresponsive: Self = Self(2);
    pub const FrameRenderProcessExited: Self = Self(3);
    pub const UtilityProcessExited: Self = Self(4);
    pub const SandboxHelperProcessExited: Self = Self(5);
    pub const GpuProcessExited: Self = Self(6);
    pub const PpapiPluginProcessExited: Self = Self(7);
    pub const PpapiBrokerProcessExited: Self = Self(8);
    pub const UnknownProcessExited: Self = Self(9);
}
impl windows_core::imp::TypeKind for CoreWebView2ProcessFailedKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ProcessFailedKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ProcessFailedReason(pub i32);
impl CoreWebView2ProcessFailedReason {
    pub const Unexpected: Self = Self(0);
    pub const Unresponsive: Self = Self(1);
    pub const Terminated: Self = Self(2);
    pub const Crashed: Self = Self(3);
    pub const LaunchFailed: Self = Self(4);
    pub const OutOfMemory: Self = Self(5);
    pub const ProfileDeleted: Self = Self(6);
}
impl windows_core::imp::TypeKind for CoreWebView2ProcessFailedReason {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ProcessFailedReason {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedReason;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ProcessFailedReason",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ProcessInfo(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ProcessInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ProcessInfo {
    pub fn ProcessId(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProcessId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Kind(&self) -> windows_core::Result<CoreWebView2ProcessKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ProcessInfo {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ProcessInfo>();
}
unsafe impl windows_core::Interface for CoreWebView2ProcessInfo {
    type Vtable = <ICoreWebView2ProcessInfo as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2ProcessInfo as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ProcessInfo {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ProcessInfo";
}
unsafe impl Send for CoreWebView2ProcessInfo {}
unsafe impl Sync for CoreWebView2ProcessInfo {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ProcessKind(pub i32);
impl CoreWebView2ProcessKind {
    pub const Browser: Self = Self(0);
    pub const Renderer: Self = Self(1);
    pub const Utility: Self = Self(2);
    pub const SandboxHelper: Self = Self(3);
    pub const Gpu: Self = Self(4);
    pub const PpapiPlugin: Self = Self(5);
    pub const PpapiBroker: Self = Self(6);
}
impl windows_core::imp::TypeKind for CoreWebView2ProcessKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ProcessKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ProcessKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ProcessKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Profile(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Profile,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Profile {
    pub fn ClearBrowsingDataAsync(
        &self,
        datakinds: CoreWebView2BrowsingDataKinds,
        starttime: windows_time::DateTime,
        endtime: windows_time::DateTime,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        let this = &windows_core::Interface::cast::<CoreWebView2Profile_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ClearBrowsingDataAsync)(
                windows_core::Interface::as_raw(this),
                datakinds,
                starttime,
                endtime,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ClearBrowsingDataAsync2(&self) -> windows_core::Result<windows_future::IAsyncAction> {
        let this = &windows_core::Interface::cast::<CoreWebView2Profile_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ClearBrowsingDataAsync2)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetNonDefaultPermissionSettingsAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<
            windows_collections::IVectorView<CoreWebView2PermissionSetting>,
        >,
    > {
        let this = &windows_core::Interface::cast::<CoreWebView2Profile_Manual2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetNonDefaultPermissionSettingsAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetBrowserExtensionsAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<
            windows_collections::IVectorView<CoreWebView2BrowserExtension>,
        >,
    > {
        let this = &windows_core::Interface::cast::<CoreWebView2Profile_Manual3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetBrowserExtensionsAsync)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ProfileName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProfileName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsInPrivateModeEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsInPrivateModeEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ProfilePath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProfilePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DefaultDownloadFolderPath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DefaultDownloadFolderPath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetDefaultDownloadFolderPath(
        &self,
        value: &windows_core::HSTRING,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetDefaultDownloadFolderPath)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn PreferredColorScheme(&self) -> windows_core::Result<CoreWebView2PreferredColorScheme> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PreferredColorScheme)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPreferredColorScheme(
        &self,
        value: CoreWebView2PreferredColorScheme,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetPreferredColorScheme)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ClearBrowsingDataAsync3(
        &self,
        datakinds: CoreWebView2BrowsingDataKinds,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ClearBrowsingDataAsync)(
                windows_core::Interface::as_raw(this),
                datakinds,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PreferredTrackingPreventionLevel(
        &self,
    ) -> windows_core::Result<CoreWebView2TrackingPreventionLevel> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PreferredTrackingPreventionLevel)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetPreferredTrackingPreventionLevel(
        &self,
        value: CoreWebView2TrackingPreventionLevel,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetPreferredTrackingPreventionLevel)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn SetPermissionStateAsync(
        &self,
        permissionkind: CoreWebView2PermissionKind,
        origin: &windows_core::HSTRING,
        state: CoreWebView2PermissionState,
    ) -> windows_core::Result<windows_future::IAsyncAction> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SetPermissionStateAsync)(
                windows_core::Interface::as_raw(this),
                permissionkind,
                core::mem::transmute_copy(origin),
                state,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn CookieManager(&self) -> windows_core::Result<CoreWebView2CookieManager> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).CookieManager)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsPasswordAutosaveEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPasswordAutosaveEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsPasswordAutosaveEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile6>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsPasswordAutosaveEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsGeneralAutofillEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsGeneralAutofillEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsGeneralAutofillEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile6>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsGeneralAutofillEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn AddBrowserExtensionAsync(
        &self,
        extensionfolderpath: &windows_core::HSTRING,
    ) -> windows_core::Result<windows_future::IAsyncOperation<CoreWebView2BrowserExtension>> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AddBrowserExtensionAsync)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(extensionfolderpath),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Deleted<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(windows_core::Ref<Self>, windows_core::Ref<windows_core::IInspectable>)
            + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile8>(self)?;
        let handler = <super::super::super::super::Windows::Foundation::TypedEventHandler<
            Self,
            windows_core::IInspectable,
        >>::new(move |a0, a1| {
            handler(a0, a1);
            Ok(())
        });
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).Deleted)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveDeleted,
            ))
        }
    }
    pub fn Delete(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Profile8>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Delete)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2Profile {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Profile>();
}
unsafe impl windows_core::Interface for CoreWebView2Profile {
    type Vtable = <ICoreWebView2Profile as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Profile as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2Profile {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Profile";
}
unsafe impl Send for CoreWebView2Profile {}
unsafe impl Sync for CoreWebView2Profile {}
windows_core::imp::define_winrt_interface!(
    CoreWebView2Profile_Manual,
    CoreWebView2Profile_Manual_Vtbl,
    0xb42bfab4_c4bf_5469_89ac_cadc69e3b0f5,
    b"Microsoft.Web.WebView2.Core.CoreWebView2Profile_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct CoreWebView2Profile_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ClearBrowsingDataAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2BrowsingDataKinds,
        windows_time::DateTime,
        windows_time::DateTime,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ClearBrowsingDataAsync2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    CoreWebView2Profile_Manual2,
    CoreWebView2Profile_Manual2_Vtbl,
    0x6e62815a_6269_5756_92c3_f08afe17649c,
    b"Microsoft.Web.WebView2.Core.CoreWebView2Profile_Manual2"
);
#[repr(C)]
#[doc(hidden)]
pub struct CoreWebView2Profile_Manual2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetNonDefaultPermissionSettingsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    CoreWebView2Profile_Manual3,
    CoreWebView2Profile_Manual3_Vtbl,
    0xc6129971_9ecc_5634_8896_723c1dbacd6f,
    b"Microsoft.Web.WebView2.Core.CoreWebView2Profile_Manual3"
);
#[repr(C)]
#[doc(hidden)]
pub struct CoreWebView2Profile_Manual3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetBrowserExtensionsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ReleaseChannels(pub u32);
impl CoreWebView2ReleaseChannels {
    pub const None: Self = Self(0);
    pub const Stable: Self = Self(1);
    pub const Beta: Self = Self(2);
    pub const Dev: Self = Self(4);
    pub const Canary: Self = Self(8);
}
impl windows_core::imp::TypeKind for CoreWebView2ReleaseChannels {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ReleaseChannels {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ReleaseChannels;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ReleaseChannels",
    );
}
impl CoreWebView2ReleaseChannels {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreWebView2ReleaseChannels {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreWebView2ReleaseChannels {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreWebView2ReleaseChannels {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreWebView2ReleaseChannels {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreWebView2ReleaseChannels {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2SaveAsKind(pub i32);
impl CoreWebView2SaveAsKind {
    pub const Default: Self = Self(0);
    pub const HtmlOnly: Self = Self(1);
    pub const SingleFile: Self = Self(2);
    pub const Complete: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreWebView2SaveAsKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2SaveAsKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2SaveAsKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2SaveAsKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2SaveAsUIResult(pub i32);
impl CoreWebView2SaveAsUIResult {
    pub const Success: Self = Self(0);
    pub const InvalidPath: Self = Self(1);
    pub const FileAlreadyExists: Self = Self(2);
    pub const KindNotSupported: Self = Self(3);
    pub const Cancelled: Self = Self(4);
}
impl windows_core::imp::TypeKind for CoreWebView2SaveAsUIResult {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2SaveAsUIResult {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2SaveAsUIResult;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2SaveAsUIResult",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2SaveAsUIShowingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2SaveAsUIShowingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2SaveAsUIShowingEventArgs {
    pub fn ContentMimeType(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ContentMimeType)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Cancel(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cancel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCancel(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn SuppressDefaultDialog(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SuppressDefaultDialog)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSuppressDefaultDialog(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSuppressDefaultDialog)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn SaveAsFilePath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SaveAsFilePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetSaveAsFilePath(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSaveAsFilePath)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AllowReplace(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AllowReplace)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAllowReplace(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAllowReplace)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Kind(&self) -> windows_core::Result<CoreWebView2SaveAsKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetKind(&self, value: CoreWebView2SaveAsKind) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetKind)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2SaveAsUIShowingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2SaveAsUIShowingEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2SaveAsUIShowingEventArgs {
    type Vtable = <ICoreWebView2SaveAsUIShowingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2SaveAsUIShowingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2SaveAsUIShowingEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2SaveAsUIShowingEventArgs";
}
unsafe impl Send for CoreWebView2SaveAsUIShowingEventArgs {}
unsafe impl Sync for CoreWebView2SaveAsUIShowingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2SaveFileSecurityCheckStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2SaveFileSecurityCheckStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2SaveFileSecurityCheckStartingEventArgs {
    pub fn CancelSave(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CancelSave)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCancelSave(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancelSave)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn DocumentOriginUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DocumentOriginUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn FileExtension(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FileExtension)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn FilePath(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FilePath)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SuppressDefaultPolicy(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SuppressDefaultPolicy)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetSuppressDefaultPolicy(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSuppressDefaultPolicy)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2SaveFileSecurityCheckStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2SaveFileSecurityCheckStartingEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2SaveFileSecurityCheckStartingEventArgs {
    type Vtable =
        <ICoreWebView2SaveFileSecurityCheckStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2SaveFileSecurityCheckStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2SaveFileSecurityCheckStartingEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2SaveFileSecurityCheckStartingEventArgs";
}
unsafe impl Send for CoreWebView2SaveFileSecurityCheckStartingEventArgs {}
unsafe impl Sync for CoreWebView2SaveFileSecurityCheckStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ScreenCaptureStartingEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ScreenCaptureStartingEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ScreenCaptureStartingEventArgs {
    pub fn Cancel(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Cancel)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetCancel(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCancel)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn Handled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Handled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHandled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetHandled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn OriginalSourceFrameInfo(&self) -> windows_core::Result<CoreWebView2FrameInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OriginalSourceFrameInfo)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ScreenCaptureStartingEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ScreenCaptureStartingEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ScreenCaptureStartingEventArgs {
    type Vtable = <ICoreWebView2ScreenCaptureStartingEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ScreenCaptureStartingEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ScreenCaptureStartingEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ScreenCaptureStartingEventArgs";
}
unsafe impl Send for CoreWebView2ScreenCaptureStartingEventArgs {}
unsafe impl Sync for CoreWebView2ScreenCaptureStartingEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ScriptDialogKind(pub i32);
impl CoreWebView2ScriptDialogKind {
    pub const Alert: Self = Self(0);
    pub const Confirm: Self = Self(1);
    pub const Prompt: Self = Self(2);
    pub const Beforeunload: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreWebView2ScriptDialogKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ScriptDialogKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ScriptDialogKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ScriptDialogKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ScriptDialogOpeningEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ScriptDialogOpeningEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ScriptDialogOpeningEventArgs {
    pub fn Uri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Kind(&self) -> windows_core::Result<CoreWebView2ScriptDialogKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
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
    pub fn DefaultText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DefaultText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ResultText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResultText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetResultText(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetResultText)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Accept(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Accept)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ScriptDialogOpeningEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ScriptDialogOpeningEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ScriptDialogOpeningEventArgs {
    type Vtable = <ICoreWebView2ScriptDialogOpeningEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ScriptDialogOpeningEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ScriptDialogOpeningEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ScriptDialogOpeningEventArgs";
}
unsafe impl Send for CoreWebView2ScriptDialogOpeningEventArgs {}
unsafe impl Sync for CoreWebView2ScriptDialogOpeningEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ScriptException(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ScriptException,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ScriptException {
    pub fn LineNumber(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LineNumber)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ColumnNumber(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ColumnNumber)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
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
    pub fn ToJson(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ToJson)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ScriptException {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2ScriptException>();
}
unsafe impl windows_core::Interface for CoreWebView2ScriptException {
    type Vtable = <ICoreWebView2ScriptException as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2ScriptException as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ScriptException {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2ScriptException";
}
unsafe impl Send for CoreWebView2ScriptException {}
unsafe impl Sync for CoreWebView2ScriptException {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ScrollbarStyle(pub i32);
impl CoreWebView2ScrollbarStyle {
    pub const Default: Self = Self(0);
    pub const FluentOverlay: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2ScrollbarStyle {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ScrollbarStyle {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ScrollbarStyle;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ScrollbarStyle",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2ServerCertificateErrorAction(pub i32);
impl CoreWebView2ServerCertificateErrorAction {
    pub const AlwaysAllow: Self = Self(0);
    pub const Cancel: Self = Self(1);
    pub const Default: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2ServerCertificateErrorAction {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2ServerCertificateErrorAction {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2ServerCertificateErrorAction;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2ServerCertificateErrorAction",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2ServerCertificateErrorDetectedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2ServerCertificateErrorDetectedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2ServerCertificateErrorDetectedEventArgs {
    pub fn ErrorStatus(&self) -> windows_core::Result<CoreWebView2WebErrorStatus> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ErrorStatus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RequestUri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RequestUri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ServerCertificate(&self) -> windows_core::Result<CoreWebView2Certificate> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ServerCertificate)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Action(&self) -> windows_core::Result<CoreWebView2ServerCertificateErrorAction> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Action)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAction(
        &self,
        value: CoreWebView2ServerCertificateErrorAction,
    ) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAction)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2ServerCertificateErrorDetectedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2ServerCertificateErrorDetectedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2ServerCertificateErrorDetectedEventArgs {
    type Vtable =
        <ICoreWebView2ServerCertificateErrorDetectedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2ServerCertificateErrorDetectedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2ServerCertificateErrorDetectedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2ServerCertificateErrorDetectedEventArgs";
}
unsafe impl Send for CoreWebView2ServerCertificateErrorDetectedEventArgs {}
unsafe impl Sync for CoreWebView2ServerCertificateErrorDetectedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2Settings(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2Settings,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2Settings {
    pub fn IsScriptEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsScriptEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsScriptEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsScriptEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsWebMessageEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsWebMessageEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsWebMessageEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsWebMessageEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AreDefaultScriptDialogsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreDefaultScriptDialogsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAreDefaultScriptDialogsEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreDefaultScriptDialogsEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsStatusBarEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsStatusBarEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsStatusBarEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsStatusBarEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AreDevToolsEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreDevToolsEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAreDevToolsEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreDevToolsEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AreDefaultContextMenusEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreDefaultContextMenusEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAreDefaultContextMenusEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreDefaultContextMenusEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn AreHostObjectsAllowed(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AreHostObjectsAllowed)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAreHostObjectsAllowed(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetAreHostObjectsAllowed)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsZoomControlEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsZoomControlEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsZoomControlEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsZoomControlEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn IsBuiltInErrorPageEnabled(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsBuiltInErrorPageEnabled)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsBuiltInErrorPageEnabled(&self, value: bool) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetIsBuiltInErrorPageEnabled)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn UserAgent(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).UserAgent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetUserAgent(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings2>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetUserAgent)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn AreBrowserAcceleratorKeysEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings3>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AreBrowserAcceleratorKeysEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetAreBrowserAcceleratorKeysEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings3>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetAreBrowserAcceleratorKeysEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsPasswordAutosaveEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPasswordAutosaveEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsPasswordAutosaveEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings4>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsPasswordAutosaveEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsGeneralAutofillEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings4>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsGeneralAutofillEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsGeneralAutofillEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings4>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsGeneralAutofillEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsPinchZoomEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings5>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsPinchZoomEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsPinchZoomEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings5>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsPinchZoomEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsSwipeNavigationEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings6>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsSwipeNavigationEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsSwipeNavigationEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings6>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsSwipeNavigationEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn HiddenPdfToolbarItems(&self) -> windows_core::Result<CoreWebView2PdfToolbarItems> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings7>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HiddenPdfToolbarItems)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetHiddenPdfToolbarItems(
        &self,
        value: CoreWebView2PdfToolbarItems,
    ) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings7>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetHiddenPdfToolbarItems)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsReputationCheckingRequired(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings8>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsReputationCheckingRequired)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsReputationCheckingRequired(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings8>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsReputationCheckingRequired)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn IsNonClientRegionSupportEnabled(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings9>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsNonClientRegionSupportEnabled)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetIsNonClientRegionSupportEnabled(&self, value: bool) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings9>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetIsNonClientRegionSupportEnabled)(
                windows_core::Interface::as_raw(this),
                value,
            )
            .ok()
        }
    }
    pub fn HostObjectDispatchAdapter(&self) -> windows_core::Result<ICoreWebView2DispatchAdapter> {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HostObjectDispatchAdapter)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetHostObjectDispatchAdapter<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<ICoreWebView2DispatchAdapter>,
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2Settings_Manual>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).SetHostObjectDispatchAdapter)(
                windows_core::Interface::as_raw(this),
                value.param().abi(),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2Settings {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2Settings>();
}
unsafe impl windows_core::Interface for CoreWebView2Settings {
    type Vtable = <ICoreWebView2Settings as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2Settings as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2Settings {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2Settings";
}
unsafe impl Send for CoreWebView2Settings {}
unsafe impl Sync for CoreWebView2Settings {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2SharedBuffer(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2SharedBuffer,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    CoreWebView2SharedBuffer,
    super::super::super::super::Windows::Foundation::IClosable
);
impl CoreWebView2SharedBuffer {
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<
            super::super::super::super::Windows::Foundation::IClosable,
        >(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn Size(&self) -> windows_core::Result<u64> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Size)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn OpenStream(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).OpenStream)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Buffer(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::IMemoryBufferReference>
    {
        let this = &windows_core::Interface::cast::<ICoreWebView2SharedBuffer_Manual>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Buffer)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2SharedBuffer {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2SharedBuffer>();
}
unsafe impl windows_core::Interface for CoreWebView2SharedBuffer {
    type Vtable = <ICoreWebView2SharedBuffer as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2SharedBuffer as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2SharedBuffer {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2SharedBuffer";
}
unsafe impl Send for CoreWebView2SharedBuffer {}
unsafe impl Sync for CoreWebView2SharedBuffer {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2SharedBufferAccess(pub i32);
impl CoreWebView2SharedBufferAccess {
    pub const ReadOnly: Self = Self(0);
    pub const ReadWrite: Self = Self(1);
}
impl windows_core::imp::TypeKind for CoreWebView2SharedBufferAccess {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2SharedBufferAccess {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2SharedBufferAccess;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2SharedBufferAccess",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2SourceChangedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2SourceChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2SourceChangedEventArgs {
    pub fn IsNewDocument(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsNewDocument)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2SourceChangedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2SourceChangedEventArgs>();
}
unsafe impl windows_core::Interface for CoreWebView2SourceChangedEventArgs {
    type Vtable = <ICoreWebView2SourceChangedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2SourceChangedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2SourceChangedEventArgs {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2SourceChangedEventArgs";
}
unsafe impl Send for CoreWebView2SourceChangedEventArgs {}
unsafe impl Sync for CoreWebView2SourceChangedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2TextDirectionKind(pub i32);
impl CoreWebView2TextDirectionKind {
    pub const Default: Self = Self(0);
    pub const LeftToRight: Self = Self(1);
    pub const RightToLeft: Self = Self(2);
}
impl windows_core::imp::TypeKind for CoreWebView2TextDirectionKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2TextDirectionKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2TextDirectionKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2TextDirectionKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2TrackingPreventionLevel(pub i32);
impl CoreWebView2TrackingPreventionLevel {
    pub const None: Self = Self(0);
    pub const Basic: Self = Self(1);
    pub const Balanced: Self = Self(2);
    pub const Strict: Self = Self(3);
}
impl windows_core::imp::TypeKind for CoreWebView2TrackingPreventionLevel {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2TrackingPreventionLevel {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2TrackingPreventionLevel;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2TrackingPreventionLevel",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2WebErrorStatus(pub i32);
impl CoreWebView2WebErrorStatus {
    pub const Unknown: Self = Self(0);
    pub const CertificateCommonNameIsIncorrect: Self = Self(1);
    pub const CertificateExpired: Self = Self(2);
    pub const ClientCertificateContainsErrors: Self = Self(3);
    pub const CertificateRevoked: Self = Self(4);
    pub const CertificateIsInvalid: Self = Self(5);
    pub const ServerUnreachable: Self = Self(6);
    pub const Timeout: Self = Self(7);
    pub const ErrorHttpInvalidServerResponse: Self = Self(8);
    pub const ConnectionAborted: Self = Self(9);
    pub const ConnectionReset: Self = Self(10);
    pub const Disconnected: Self = Self(11);
    pub const CannotConnect: Self = Self(12);
    pub const HostNameNotResolved: Self = Self(13);
    pub const OperationCanceled: Self = Self(14);
    pub const RedirectFailed: Self = Self(15);
    pub const UnexpectedError: Self = Self(16);
    pub const ValidAuthenticationCredentialsRequired: Self = Self(17);
    pub const ValidProxyAuthenticationRequired: Self = Self(18);
}
impl windows_core::imp::TypeKind for CoreWebView2WebErrorStatus {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2WebErrorStatus {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2WebErrorStatus;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2WebErrorStatus",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebMessageReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebMessageReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2WebMessageReceivedEventArgs {
    pub fn Source(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Source)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn WebMessageAsJson(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WebMessageAsJson)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn TryGetWebMessageAsString(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TryGetWebMessageAsString)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn AdditionalObjects(
        &self,
    ) -> windows_core::Result<windows_collections::IVectorView<windows_core::IInspectable>> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2WebMessageReceivedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AdditionalObjects)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2WebMessageReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2WebMessageReceivedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2WebMessageReceivedEventArgs {
    type Vtable = <ICoreWebView2WebMessageReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebMessageReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2WebMessageReceivedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2WebMessageReceivedEventArgs";
}
unsafe impl Send for CoreWebView2WebMessageReceivedEventArgs {}
unsafe impl Sync for CoreWebView2WebMessageReceivedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2WebResourceContext(pub i32);
impl CoreWebView2WebResourceContext {
    pub const All: Self = Self(0);
    pub const Document: Self = Self(1);
    pub const Stylesheet: Self = Self(2);
    pub const Image: Self = Self(3);
    pub const Media: Self = Self(4);
    pub const Font: Self = Self(5);
    pub const Script: Self = Self(6);
    pub const XmlHttpRequest: Self = Self(7);
    pub const Fetch: Self = Self(8);
    pub const TextTrack: Self = Self(9);
    pub const EventSource: Self = Self(10);
    pub const Websocket: Self = Self(11);
    pub const Manifest: Self = Self(12);
    pub const SignedExchange: Self = Self(13);
    pub const Ping: Self = Self(14);
    pub const CspViolationReport: Self = Self(15);
    pub const Other: Self = Self(16);
}
impl windows_core::imp::TypeKind for CoreWebView2WebResourceContext {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2WebResourceContext {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2WebResourceContext;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2WebResourceContext",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceRequest(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceRequest,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2WebResourceRequest {
    pub fn Uri(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Uri)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetUri(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetUri)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Method(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Method)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetMethod(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetMethod)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn Content(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Content)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn SetContent<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
            >,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetContent)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Headers(&self) -> windows_core::Result<CoreWebView2HttpRequestHeaders> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Headers)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2WebResourceRequest {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2WebResourceRequest>();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceRequest {
    type Vtable = <ICoreWebView2WebResourceRequest as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceRequest as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2WebResourceRequest {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceRequest";
}
unsafe impl Send for CoreWebView2WebResourceRequest {}
unsafe impl Sync for CoreWebView2WebResourceRequest {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CoreWebView2WebResourceRequestSourceKinds(pub u32);
impl CoreWebView2WebResourceRequestSourceKinds {
    pub const None: Self = Self(0);
    pub const Document: Self = Self(1);
    pub const SharedWorker: Self = Self(2);
    pub const ServiceWorker: Self = Self(4);
    pub const All: Self = Self(4294967295);
}
impl windows_core::imp::TypeKind for CoreWebView2WebResourceRequestSourceKinds {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CoreWebView2WebResourceRequestSourceKinds {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.Web.WebView2.Core.CoreWebView2WebResourceRequestSourceKinds;u4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.Web.WebView2.Core.CoreWebView2WebResourceRequestSourceKinds",
    );
}
impl CoreWebView2WebResourceRequestSourceKinds {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for CoreWebView2WebResourceRequestSourceKinds {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for CoreWebView2WebResourceRequestSourceKinds {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for CoreWebView2WebResourceRequestSourceKinds {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for CoreWebView2WebResourceRequestSourceKinds {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for CoreWebView2WebResourceRequestSourceKinds {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceRequestedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceRequestedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2WebResourceRequestedEventArgs {
    pub fn Request(&self) -> windows_core::Result<CoreWebView2WebResourceRequest> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Request)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Response(&self) -> windows_core::Result<CoreWebView2WebResourceResponse> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Response)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SetResponse<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<CoreWebView2WebResourceResponse>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetResponse)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn ResourceContext(&self) -> windows_core::Result<CoreWebView2WebResourceContext> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ResourceContext)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn GetDeferral(
        &self,
    ) -> windows_core::Result<super::super::super::super::Windows::Foundation::Deferral> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetDeferral)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn RequestedSourceKind(
        &self,
    ) -> windows_core::Result<CoreWebView2WebResourceRequestSourceKinds> {
        let this =
            &windows_core::Interface::cast::<ICoreWebView2WebResourceRequestedEventArgs2>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).RequestedSourceKind)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2WebResourceRequestedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2WebResourceRequestedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceRequestedEventArgs {
    type Vtable = <ICoreWebView2WebResourceRequestedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceRequestedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2WebResourceRequestedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceRequestedEventArgs";
}
unsafe impl Send for CoreWebView2WebResourceRequestedEventArgs {}
unsafe impl Sync for CoreWebView2WebResourceRequestedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceResponse(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceResponse,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2WebResourceResponse {
    #[cfg(feature = "Storage_Streams")]
    pub fn Content(
        &self,
    ) -> windows_core::Result<
        super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Content)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn SetContent<P0>(&self, value: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<
                super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
            >,
    {
        unsafe {
            (windows_core::Interface::vtable(self).SetContent)(
                windows_core::Interface::as_raw(self),
                value.param().abi(),
            )
            .ok()
        }
    }
    pub fn Headers(&self) -> windows_core::Result<CoreWebView2HttpResponseHeaders> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Headers)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn StatusCode(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StatusCode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn SetStatusCode(&self, value: i32) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetStatusCode)(
                windows_core::Interface::as_raw(self),
                value,
            )
            .ok()
        }
    }
    pub fn ReasonPhrase(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ReasonPhrase)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetReasonPhrase(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetReasonPhrase)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2WebResourceResponse {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2WebResourceResponse>();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceResponse {
    type Vtable = <ICoreWebView2WebResourceResponse as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceResponse as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2WebResourceResponse {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceResponse";
}
unsafe impl Send for CoreWebView2WebResourceResponse {}
unsafe impl Sync for CoreWebView2WebResourceResponse {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceResponseReceivedEventArgs(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceResponseReceivedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2WebResourceResponseReceivedEventArgs {
    pub fn Request(&self) -> windows_core::Result<CoreWebView2WebResourceRequest> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Request)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Response(&self) -> windows_core::Result<CoreWebView2WebResourceResponseView> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Response)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2WebResourceResponseReceivedEventArgs {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::for_class::<
        Self,
        ICoreWebView2WebResourceResponseReceivedEventArgs,
    >();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceResponseReceivedEventArgs {
    type Vtable =
        <ICoreWebView2WebResourceResponseReceivedEventArgs as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceResponseReceivedEventArgs as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2WebResourceResponseReceivedEventArgs {
    const NAME: &'static str =
        "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceResponseReceivedEventArgs";
}
unsafe impl Send for CoreWebView2WebResourceResponseReceivedEventArgs {}
unsafe impl Sync for CoreWebView2WebResourceResponseReceivedEventArgs {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WebResourceResponseView(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WebResourceResponseView,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2WebResourceResponseView {
    pub fn Headers(&self) -> windows_core::Result<CoreWebView2HttpResponseHeaders> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Headers)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn StatusCode(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StatusCode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ReasonPhrase(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ReasonPhrase)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    #[cfg(feature = "Storage_Streams")]
    pub fn GetContentAsync(
        &self,
    ) -> windows_core::Result<
        windows_future::IAsyncOperation<
            super::super::super::super::Windows::Storage::Streams::IRandomAccessStream,
        >,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetContentAsync)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2WebResourceResponseView {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2WebResourceResponseView>();
}
unsafe impl windows_core::Interface for CoreWebView2WebResourceResponseView {
    type Vtable = <ICoreWebView2WebResourceResponseView as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID =
        <ICoreWebView2WebResourceResponseView as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2WebResourceResponseView {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2WebResourceResponseView";
}
unsafe impl Send for CoreWebView2WebResourceResponseView {}
unsafe impl Sync for CoreWebView2WebResourceResponseView {}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoreWebView2WindowFeatures(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(
    CoreWebView2WindowFeatures,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl CoreWebView2WindowFeatures {
    pub fn HasPosition(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasPosition)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn HasSize(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasSize)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Left(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Left)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Top(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Top)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Height(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Height)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Width(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Width)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ShouldDisplayMenuBar(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldDisplayMenuBar)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ShouldDisplayStatus(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldDisplayStatus)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ShouldDisplayToolbar(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldDisplayToolbar)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ShouldDisplayScrollBars(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShouldDisplayScrollBars)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeType for CoreWebView2WindowFeatures {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, ICoreWebView2WindowFeatures>();
}
unsafe impl windows_core::Interface for CoreWebView2WindowFeatures {
    type Vtable = <ICoreWebView2WindowFeatures as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <ICoreWebView2WindowFeatures as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for CoreWebView2WindowFeatures {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.CoreWebView2WindowFeatures";
}
unsafe impl Send for CoreWebView2WindowFeatures {}
unsafe impl Sync for CoreWebView2WindowFeatures {}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2,
    ICoreWebView2_Vtbl,
    0x3a3f559a_e5e9_5338_bb67_4eb0504a4f14,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Settings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Source: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub BrowserProcessId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub CanGoBack:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub CanGoForward:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DocumentTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ContainsFullScreenElement:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub NavigationStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNavigationStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ContentLoading: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveContentLoading:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SourceChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSourceChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub HistoryChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveHistoryChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NavigationCompleted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNavigationCompleted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub FrameNavigationStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFrameNavigationStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub FrameNavigationCompleted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFrameNavigationCompleted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ScriptDialogOpening: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveScriptDialogOpening:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub PermissionRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePermissionRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ProcessFailed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveProcessFailed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WebMessageReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWebMessageReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NewWindowRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNewWindowRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub DocumentTitleChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDocumentTitleChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ContainsFullScreenElementChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveContainsFullScreenElementChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WebResourceRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWebResourceRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WindowCloseRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWindowCloseRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Navigate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NavigateToString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AddScriptToExecuteOnDocumentCreatedAsync:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub RemoveScriptToExecuteOnDocumentCreated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
    pub ExecuteScriptAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub CapturePreviewAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2CapturePreviewImageFormat,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    CapturePreviewAsync: usize,
    pub Reload: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub PostWebMessageAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PostWebMessageAsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CallDevToolsProtocolMethodAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GoBack: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub GoForward: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub GetDevToolsProtocolEventReceiver: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Stop: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub AddHostObjectToScript: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveHostObjectFromScript: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub OpenDevToolsWindow:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub AddWebResourceRequestedFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2WebResourceContext,
    ) -> windows_core::HRESULT,
    pub RemoveWebResourceRequestedFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2WebResourceContext,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2AcceleratorKeyPressedEventArgs,
    ICoreWebView2AcceleratorKeyPressedEventArgs_Vtbl,
    0x41a56100_92a5_59d1_9e71_9222e33ae38b,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2AcceleratorKeyPressedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2AcceleratorKeyPressedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub KeyEventKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2KeyEventKind,
    ) -> windows_core::HRESULT,
    pub VirtualKey:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub KeyEventLParam:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub PhysicalKeyStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PhysicalKeyStatus,
    ) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2AcceleratorKeyPressedEventArgs2,
    ICoreWebView2AcceleratorKeyPressedEventArgs2_Vtbl,
    0x4d03aa18_806d_5f10_9ad8_cf5d327a58fb,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2AcceleratorKeyPressedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2AcceleratorKeyPressedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsBrowserAcceleratorKeyEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsBrowserAcceleratorKeyEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2BasicAuthenticationRequestedEventArgs,
    ICoreWebView2BasicAuthenticationRequestedEventArgs_Vtbl,
    0x4b16330c_4ca5_555e_af21_164334405f63,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2BasicAuthenticationRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2BasicAuthenticationRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Challenge: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Response: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Cancel:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCancel: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2BasicAuthenticationResponse,
    ICoreWebView2BasicAuthenticationResponse_Vtbl,
    0x08df33b9_6e38_5962_9ffd_caab3c30fbc1,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2BasicAuthenticationResponse"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2BasicAuthenticationResponse_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UserName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetUserName: unsafe extern "system" fn(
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
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2BrowserExtension,
    ICoreWebView2BrowserExtension_Vtbl,
    0xbf991443_ee4f_57b8_bf2c_81cd6dbe1153,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2BrowserExtension"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2BrowserExtension_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub RemoveAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub EnableAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        bool,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2BrowserProcessExitedEventArgs,
    ICoreWebView2BrowserProcessExitedEventArgs_Vtbl,
    0x79963f77_1484_5a46_b91f_dfc5c1a0ce14,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2BrowserProcessExitedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2BrowserProcessExitedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BrowserProcessExitKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2BrowserProcessExitKind,
    ) -> windows_core::HRESULT,
    pub BrowserProcessId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Certificate,
    ICoreWebView2Certificate_Vtbl,
    0x414a3b75_1bc1_55e1_9926_268c0a3462c7,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Certificate"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Certificate_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Subject: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Issuer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ValidFrom:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub ValidTo:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub DerEncodedSerialNumber: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PemEncodedIssuerCertificateChain: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ToPemEncoding: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ClientCertificate,
    ICoreWebView2ClientCertificate_Vtbl,
    0x091b39f2_68df_52b4_8fb0_fd3561af41f2,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ClientCertificate"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ClientCertificate_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Subject: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Issuer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ValidFrom:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub ValidTo:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub DerEncodedSerialNumber: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PemEncodedIssuerCertificateChain: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ClientCertificateKind,
    ) -> windows_core::HRESULT,
    pub ToPemEncoding: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ClientCertificateRequestedEventArgs,
    ICoreWebView2ClientCertificateRequestedEventArgs_Vtbl,
    0x93287b55_31f9_55a0_b68b_d9841d7e1bf4,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ClientCertificateRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ClientCertificateRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Host: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Port: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub IsProxy:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub AllowedCertificateAuthorities: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MutuallyTrustedCertificates: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SelectedCertificate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetSelectedCertificate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Cancel:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCancel: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CompositionController,
    ICoreWebView2CompositionController_Vtbl,
    0x31bbb153_11b2_58e8_9beb_69f5c8e14420,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CompositionController"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CompositionController_Vtbl where { pub base__ : windows_core::IInspectable_Vtbl , pub RootVisualTarget : unsafe extern "system" fn (* mut core::ffi::c_void , * mut * mut core::ffi::c_void) -> windows_core::HRESULT , pub SetRootVisualTarget : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void ,) -> windows_core::HRESULT , pub CursorChanged : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void , * mut i64) -> windows_core::HRESULT , pub RemoveCursorChanged : unsafe extern "system" fn (* mut core::ffi::c_void , i64 ,) -> windows_core::HRESULT , pub SendMouseInput : unsafe extern "system" fn (* mut core::ffi::c_void , CoreWebView2MouseEventKind , CoreWebView2MouseEventVirtualKeys , u32 , super::super::super::super::Windows::Foundation::Point ,) -> windows_core::HRESULT , pub SendPointerInput : unsafe extern "system" fn (* mut core::ffi::c_void , CoreWebView2PointerEventKind , * mut core::ffi::c_void ,) -> windows_core::HRESULT , # [cfg (feature = "UI_Core")] pub Cursor : unsafe extern "system" fn (* mut core::ffi::c_void , * mut * mut core::ffi::c_void) -> windows_core::HRESULT , # [cfg (not (feature = "UI_Core"))] Cursor : usize , # [cfg (feature = "ApplicationModel_DataTransfer_DragDrop_Core")] pub DragEnter : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void , * mut core::ffi::c_void , * mut super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer_DragDrop_Core"))] DragEnter : usize , # [cfg (feature = "ApplicationModel_DataTransfer_DragDrop_Core")] pub DragOver : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void , * mut core::ffi::c_void , * mut super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer_DragDrop_Core"))] DragOver : usize , # [cfg (feature = "ApplicationModel_DataTransfer_DragDrop_Core")] pub Drop : unsafe extern "system" fn (* mut core::ffi::c_void , * mut core::ffi::c_void , * mut super::super::super::super::Windows::ApplicationModel::DataTransfer::DataPackageOperation) -> windows_core::HRESULT , # [cfg (not (feature = "ApplicationModel_DataTransfer_DragDrop_Core"))] Drop : usize , }
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CompositionController2,
    ICoreWebView2CompositionController2_Vtbl,
    0x8cef61b9_fa55_547d_aae6_7bcaed4249a2,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CompositionController2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CompositionController2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CompositionController3,
    ICoreWebView2CompositionController3_Vtbl,
    0xbbbecdcf_0f03_50f0_8f85_9cbf6c9bbe10,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CompositionController3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CompositionController3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DragLeave: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CompositionController4,
    ICoreWebView2CompositionController4_Vtbl,
    0xc950cb84_2648_5ad5_badd_bfe659682fb6,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CompositionController4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CompositionController4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub NonClientRegionChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNonClientRegionChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GetNonClientRegionAtPoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Point,
        *mut CoreWebView2NonClientRegionKind,
    ) -> windows_core::HRESULT,
    pub QueryNonClientRegion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2NonClientRegionKind,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CompositionControllerStatics,
    ICoreWebView2CompositionControllerStatics_Vtbl,
    0x4df0ab1f_7f2a_573b_b81a_b9b531224736,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CompositionControllerStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CompositionControllerStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CompositionControllerStatics2_Manual,
    ICoreWebView2CompositionControllerStatics2_Manual_Vtbl,
    0x48a321e7_4f40_526e_837e_1eb0c477b69d,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CompositionControllerStatics2_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CompositionControllerStatics2_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ContentLoadingEventArgs,
    ICoreWebView2ContentLoadingEventArgs_Vtbl,
    0x6cf95373_946c_5dae_9b3e_0fe23d5aa29f,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ContentLoadingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ContentLoadingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsErrorPage:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub NavigationId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ContextMenuItem,
    ICoreWebView2ContextMenuItem_Vtbl,
    0x2a65706f_941a_52cd_8651_a165586b0abf,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ContextMenuItem"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ContextMenuItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Label: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CommandId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub ShortcutKeyDescription: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    Icon: usize,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ContextMenuItemKind,
    ) -> windows_core::HRESULT,
    pub IsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsChecked:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsChecked:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Children: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CustomItemSelected: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveCustomItemSelected:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ContextMenuRequestedEventArgs,
    ICoreWebView2ContextMenuRequestedEventArgs_Vtbl,
    0xd77bdd8c_9b3e_596e_ae80_320c0df4ecbc,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ContextMenuRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ContextMenuRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub MenuItems: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ContextMenuTarget: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Location: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SelectedCommandId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetSelectedCommandId:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ContextMenuTarget,
    ICoreWebView2ContextMenuTarget_Vtbl,
    0x41e24e6a_4612_5bd9_8e61_e9280615205e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ContextMenuTarget"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ContextMenuTarget_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ContextMenuTargetKind,
    ) -> windows_core::HRESULT,
    pub IsEditable:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsRequestedForMainFrame:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub PageUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FrameUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub HasLinkUri:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub LinkUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub HasLinkText:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub LinkText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub HasSourceUri:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SourceUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub HasSelection:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SelectionText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Controller,
    ICoreWebView2Controller_Vtbl,
    0xa588121c_53bf_590e_80e5_29d729cbd743,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Controller"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Controller_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsVisible:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Bounds: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub SetBounds: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub ZoomFactor:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetZoomFactor:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub ParentWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetParentWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CoreWebView2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ZoomFactorChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveZoomFactorChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub MoveFocusRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveMoveFocusRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GotFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveGotFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub LostFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveLostFocus:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub AcceleratorKeyPressed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveAcceleratorKeyPressed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub SetBoundsAndZoomFactor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Rect,
        f64,
    ) -> windows_core::HRESULT,
    pub MoveFocus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2MoveFocusReason,
    ) -> windows_core::HRESULT,
    pub NotifyParentWindowPositionChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Controller2,
    ICoreWebView2Controller2_Vtbl,
    0x0069c40b_2e8a_513f_9d9d_e0c2b64f7200,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Controller2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Controller2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "UI")]
    pub DefaultBackgroundColor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    DefaultBackgroundColor: usize,
    #[cfg(feature = "UI")]
    pub SetDefaultBackgroundColor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::UI::Color,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI"))]
    SetDefaultBackgroundColor: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Controller3,
    ICoreWebView2Controller3_Vtbl,
    0xe5bae214_791a_5d13_9b76_a257d9fda2ac,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Controller3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Controller3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetRasterizationScale:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub ShouldDetectMonitorScaleChanges:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShouldDetectMonitorScaleChanges:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub BoundsMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2BoundsMode,
    ) -> windows_core::HRESULT,
    pub SetBoundsMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2BoundsMode,
    ) -> windows_core::HRESULT,
    pub RasterizationScaleChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveRasterizationScaleChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Controller4,
    ICoreWebView2Controller4_Vtbl,
    0x94e2862d_4638_54ba_92cf_e31a31499b78,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Controller4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Controller4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AllowExternalDrop:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowExternalDrop:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ControllerFactory,
    ICoreWebView2ControllerFactory_Vtbl,
    0x270b2c5b_c3a9_53d8_a5ca_262ea9ea62e8,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ControllerFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ControllerFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ControllerOptions,
    ICoreWebView2ControllerOptions_Vtbl,
    0x3337e821_3606_5a0e_8e2f_0c1e57d743f7,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ControllerOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ControllerOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProfileName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetProfileName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsInPrivateModeEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsInPrivateModeEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ControllerOptions2,
    ICoreWebView2ControllerOptions2_Vtbl,
    0x41b69e93_cc17_5c7d_a0c8_fa21c27aadb6,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ControllerOptions2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ControllerOptions2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ScriptLocale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetScriptLocale: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ControllerWindowReference,
    ICoreWebView2ControllerWindowReference_Vtbl,
    0x0feddad4_48a3_5cc4_9f61_e7adfd1e9c76,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ControllerWindowReference"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ControllerWindowReference_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub WindowHandle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Core")]
    pub CoreWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Core"))]
    CoreWindow: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ControllerWindowReferenceStatics,
    ICoreWebView2ControllerWindowReferenceStatics_Vtbl,
    0xddf6ebf1_ebc6_5a34_9008_661c3a2eb767,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ControllerWindowReferenceStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ControllerWindowReferenceStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateFromWindowHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u64,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "UI_Core")]
    pub CreateFromCoreWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "UI_Core"))]
    CreateFromCoreWindow: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Cookie,
    ICoreWebView2Cookie_Vtbl,
    0x52f670fe_8ca2_5aad_aedb_25f7903b7038,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Cookie"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Cookie_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Value: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetValue: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Domain: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Path: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Expires:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetExpires: unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub IsHttpOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsHttpOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub SameSite: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2CookieSameSiteKind,
    ) -> windows_core::HRESULT,
    pub SetSameSite: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2CookieSameSiteKind,
    ) -> windows_core::HRESULT,
    pub IsSecure:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsSecure:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsSession:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CookieManager,
    ICoreWebView2CookieManager_Vtbl,
    0x4098f516_adca_5563_aaa5_d7affd847aa3,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CookieManager"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CookieManager_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateCookie: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CopyCookie: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AddOrUpdateCookie: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeleteCookie: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeleteCookies: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeleteCookiesWithDomainAndPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DeleteAllCookies:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CookieManager_Manual,
    ICoreWebView2CookieManager_Manual_Vtbl,
    0x9bcca0ea_7225_577a_bb23_c7c98023154e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CookieManager_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CookieManager_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetCookiesAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CustomSchemeRegistration,
    ICoreWebView2CustomSchemeRegistration_Vtbl,
    0x16dc60d9_ddec_5c3d_bc1f_4408d1875af1,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CustomSchemeRegistration"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CustomSchemeRegistration_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TreatAsSecure:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetTreatAsSecure:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub HasAuthorityComponent:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHasAuthorityComponent:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CustomSchemeRegistrationFactory,
    ICoreWebView2CustomSchemeRegistrationFactory_Vtbl,
    0x309dddfa_ff3e_5d8d_a18a_c1341f325ea7,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CustomSchemeRegistrationFactory"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CustomSchemeRegistrationFactory_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2CustomSchemeRegistration_Manual,
    ICoreWebView2CustomSchemeRegistration_Manual_Vtbl,
    0x074ff15c_7d7f_5101_a02e_c077c5e21c41,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2CustomSchemeRegistration_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2CustomSchemeRegistration_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SchemeName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AllowedOrigins: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DOMContentLoadedEventArgs,
    ICoreWebView2DOMContentLoadedEventArgs_Vtbl,
    0xc474d0a3_24ac_59fc_b78b_da7562a6a052,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2DOMContentLoadedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2DOMContentLoadedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub NavigationId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DevToolsProtocolEventReceivedEventArgs,
    ICoreWebView2DevToolsProtocolEventReceivedEventArgs_Vtbl,
    0xb6a4b41d_fd18_59fa_923a_c57555d960ce,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2DevToolsProtocolEventReceivedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2DevToolsProtocolEventReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ParameterObjectAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DevToolsProtocolEventReceivedEventArgs2,
    ICoreWebView2DevToolsProtocolEventReceivedEventArgs2_Vtbl,
    0x221728ba_635e_50d2_bd3c_fd22f4113978,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2DevToolsProtocolEventReceivedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2DevToolsProtocolEventReceivedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SessionId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DevToolsProtocolEventReceiver,
    ICoreWebView2DevToolsProtocolEventReceiver_Vtbl,
    0xb2a2be79_65fc_5537_8715_3d92bf31090b,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2DevToolsProtocolEventReceiver"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2DevToolsProtocolEventReceiver_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DevToolsProtocolEventReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDevToolsProtocolEventReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DispatchAdapter,
    ICoreWebView2DispatchAdapter_Vtbl,
    0x7888a42d_18f3_5966_80cb_8cc25351bd0a,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2DispatchAdapter"
);
windows_core::imp::interface_hierarchy!(
    ICoreWebView2DispatchAdapter,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ICoreWebView2DispatchAdapter {
    pub fn WrapNamedObject<P1>(
        &self,
        name: &windows_core::HSTRING,
        adapter: P1,
    ) -> windows_core::Result<windows_core::IInspectable>
    where
        P1: windows_core::Param<Self>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WrapNamedObject)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(name),
                adapter.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn WrapObject<P0, P1>(
        &self,
        unwrapped: P0,
        adapter: P1,
    ) -> windows_core::Result<windows_core::IInspectable>
    where
        P0: windows_core::Param<windows_core::IInspectable>,
        P1: windows_core::Param<Self>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WrapObject)(
                windows_core::Interface::as_raw(self),
                unwrapped.param().abi(),
                adapter.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn UnwrapObject<P0>(&self, wrapped: P0) -> windows_core::Result<windows_core::IInspectable>
    where
        P0: windows_core::Param<windows_core::IInspectable>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).UnwrapObject)(
                windows_core::Interface::as_raw(self),
                wrapped.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Clean(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Clean)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
impl windows_core::RuntimeName for ICoreWebView2DispatchAdapter {
    const NAME: &'static str = "Microsoft.Web.WebView2.Core.ICoreWebView2DispatchAdapter";
}
pub trait ICoreWebView2DispatchAdapter_Impl: windows_core::IUnknownImpl {
    fn WrapNamedObject(
        &self,
        name: &windows_core::HSTRING,
        adapter: windows_core::Ref<ICoreWebView2DispatchAdapter>,
    ) -> windows_core::Result<windows_core::IInspectable>;
    fn WrapObject(
        &self,
        unwrapped: windows_core::Ref<windows_core::IInspectable>,
        adapter: windows_core::Ref<ICoreWebView2DispatchAdapter>,
    ) -> windows_core::Result<windows_core::IInspectable>;
    fn UnwrapObject(
        &self,
        wrapped: windows_core::Ref<windows_core::IInspectable>,
    ) -> windows_core::Result<windows_core::IInspectable>;
    fn Clean(&self) -> windows_core::Result<()>;
}
impl ICoreWebView2DispatchAdapter_Vtbl {
    pub const fn new<Identity: ICoreWebView2DispatchAdapter_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn WrapNamedObject<
            Identity: ICoreWebView2DispatchAdapter_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            name: *mut core::ffi::c_void,
            adapter: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICoreWebView2DispatchAdapter_Impl::WrapNamedObject(
                    this,
                    &*(&raw const name).cast(),
                    core::mem::transmute_copy(&adapter),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn WrapObject<
            Identity: ICoreWebView2DispatchAdapter_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            unwrapped: *mut core::ffi::c_void,
            adapter: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICoreWebView2DispatchAdapter_Impl::WrapObject(
                    this,
                    core::mem::transmute_copy(&unwrapped),
                    core::mem::transmute_copy(&adapter),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn UnwrapObject<
            Identity: ICoreWebView2DispatchAdapter_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            wrapped: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICoreWebView2DispatchAdapter_Impl::UnwrapObject(
                    this,
                    core::mem::transmute_copy(&wrapped),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Clean<
            Identity: ICoreWebView2DispatchAdapter_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                ICoreWebView2DispatchAdapter_Impl::Clean(this).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            WrapNamedObject: WrapNamedObject::<Identity, OFFSET>,
            WrapObject: WrapObject::<Identity, OFFSET>,
            UnwrapObject: UnwrapObject::<Identity, OFFSET>,
            Clean: Clean::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICoreWebView2DispatchAdapter as windows_core::Interface>::IID
    }
}
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2DispatchAdapter_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub WrapNamedObject: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WrapObject: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub UnwrapObject: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Clean: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DownloadOperation,
    ICoreWebView2DownloadOperation_Vtbl,
    0xafe73e6b_e760_5a06_9bf6_1e743c13cd2d,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2DownloadOperation"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2DownloadOperation_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ContentDisposition: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MimeType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TotalBytesToReceive:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i64) -> windows_core::HRESULT,
    pub BytesReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i64) -> windows_core::HRESULT,
    pub EstimatedEndTime: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResultFilePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub State: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2DownloadState,
    ) -> windows_core::HRESULT,
    pub InterruptReason: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2DownloadInterruptReason,
    ) -> windows_core::HRESULT,
    pub CanResume:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub BytesReceivedChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveBytesReceivedChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub EstimatedEndTimeChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveEstimatedEndTimeChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub StateChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveStateChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Cancel: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Pause: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub Resume: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2DownloadStartingEventArgs,
    ICoreWebView2DownloadStartingEventArgs_Vtbl,
    0x45d982ba_9256_5b35_b023_26a438599110,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2DownloadStartingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2DownloadStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DownloadOperation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Cancel:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCancel: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ResultFilePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetResultFilePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment,
    ICoreWebView2Environment_Vtbl,
    0xd8cc7831_b783_556b_b9ce_899c1e95d585,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BrowserVersionString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NewBrowserVersionAvailable: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNewBrowserVersionAvailable:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub CreateCoreWebView2ControllerAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub CreateWebResourceResponse: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        i32,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    CreateWebResourceResponse: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment10,
    ICoreWebView2Environment10_Vtbl,
    0xc224e69c_1efd_5ecc_adc8_2b52e7b97ce5,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment10"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment10_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateCoreWebView2ControllerOptions: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment11,
    ICoreWebView2Environment11_Vtbl,
    0xda23d64c_8b61_5b6c_8581_f6a688abd7cd,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment11"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment11_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FailureReportFolderPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment12,
    ICoreWebView2Environment12_Vtbl,
    0x82531ddb_be63_5254_812f_880d9f0ec54e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment12"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment12_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateSharedBuffer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u64,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment13,
    ICoreWebView2Environment13_Vtbl,
    0x22c97f2f_8a28_5794_941c_a25bcc3cf47e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment13"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment13_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetProcessExtendedInfosAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment14,
    ICoreWebView2Environment14_Vtbl,
    0x39f9505f_0d1f_5284_9fa9_9dbd818973fa,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment14"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment14_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateWebFileSystemFileHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2FileSystemHandlePermission,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateWebFileSystemDirectoryHandle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2FileSystemHandlePermission,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment2,
    ICoreWebView2Environment2_Vtbl,
    0x0b634668_1017_5fc7_9921_f1f51866a8c0,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Storage_Streams")]
    pub CreateWebResourceRequest: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    CreateWebResourceRequest: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment3,
    ICoreWebView2Environment3_Vtbl,
    0x5e33f46c_c0b9_5126_8840_17f9c11b3a8a,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateCoreWebView2CompositionControllerAsync:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
    pub CreateCoreWebView2PointerInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment4,
    ICoreWebView2Environment4_Vtbl,
    0x6db697da_eebd_5818_8790_1fe57ef319e2,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment5,
    ICoreWebView2Environment5_Vtbl,
    0xf33399af_e4d3_59dc_ac38_8397aadcedb1,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment5"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BrowserProcessExited: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveBrowserProcessExited:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment6,
    ICoreWebView2Environment6_Vtbl,
    0x965d538f_5958_5d98_8972_f622021df402,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment6"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreatePrintSettings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment7,
    ICoreWebView2Environment7_Vtbl,
    0xe1f44fe2_fc54_5383_a383_c87e1da96b83,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment7"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UserDataFolder: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment8,
    ICoreWebView2Environment8_Vtbl,
    0xdb67c807_d0db_5980_a3a9_75ef8f63d6f6,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment8"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProcessInfosChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveProcessInfosChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub GetProcessInfos: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment9,
    ICoreWebView2Environment9_Vtbl,
    0xc8213ec7_7dc9_5468_a88b_15c6b7144478,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment9"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment9_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Storage_Streams")]
    pub CreateContextMenuItem: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2ContextMenuItemKind,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    CreateContextMenuItem: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions,
    ICoreWebView2EnvironmentOptions_Vtbl,
    0x25d6dc39_0062_5735_8b09_a6f535f19e97,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AdditionalBrowserArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAdditionalBrowserArguments: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Language: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetLanguage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TargetCompatibleBrowserVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetTargetCompatibleBrowserVersion: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AllowSingleSignOnUsingOSPrimaryAccount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowSingleSignOnUsingOSPrimaryAccount:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions2,
    ICoreWebView2EnvironmentOptions2_Vtbl,
    0xe77350fb_77a1_56f7_be95_eb7f8a7a3072,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ExclusiveUserDataFolderAccess:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetExclusiveUserDataFolderAccess:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions3,
    ICoreWebView2EnvironmentOptions3_Vtbl,
    0x48ab919d_2444_5e8c_a6f6_aba840d6c5ff,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsCustomCrashReportingEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsCustomCrashReportingEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions4,
    ICoreWebView2EnvironmentOptions4_Vtbl,
    0xa2cb850f_cd14_5a7d_9c98_53fd51ec9858,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions5,
    ICoreWebView2EnvironmentOptions5_Vtbl,
    0x36b1ca6c_e06c_5050_8ef9_247c5a7aa9c9,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions5"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub EnableTrackingPrevention:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetEnableTrackingPrevention:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions6,
    ICoreWebView2EnvironmentOptions6_Vtbl,
    0xeb5b14c2_6f05_514e_b19a_76744d1ce684,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions6"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AreBrowserExtensionsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreBrowserExtensionsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions7,
    ICoreWebView2EnvironmentOptions7_Vtbl,
    0x7447b9ed_a60d_5af8_ab2a_56c544bc356a,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions7"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ChannelSearchKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ChannelSearchKind,
    ) -> windows_core::HRESULT,
    pub SetChannelSearchKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2ChannelSearchKind,
    ) -> windows_core::HRESULT,
    pub ReleaseChannels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ReleaseChannels,
    ) -> windows_core::HRESULT,
    pub SetReleaseChannels: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2ReleaseChannels,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions8,
    ICoreWebView2EnvironmentOptions8_Vtbl,
    0xf143e9d2_2669_5b6a_8f88_7b05c9e1ef4d,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions8"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ScrollBarStyle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ScrollbarStyle,
    ) -> windows_core::HRESULT,
    pub SetScrollBarStyle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2ScrollbarStyle,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions_Manual,
    ICoreWebView2EnvironmentOptions_Manual_Vtbl,
    0x1f104443_ea93_5a37_b791_34e6a31172ed,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentOptions_Manual3,
    ICoreWebView2EnvironmentOptions_Manual3_Vtbl,
    0x665e9c11_ca1b_5255_a6f5_d741ac39e18f,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentOptions_Manual3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentOptions_Manual3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CustomSchemeRegistrations: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCustomSchemeRegistrations: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentStatics,
    ICoreWebView2EnvironmentStatics_Vtbl,
    0x0e33f804_f20b_5635_8491_162aaa27517b,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentStatics"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentStatics_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateWithOptionsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetAvailableBrowserVersionString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetAvailableBrowserVersionString2: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CompareBrowserVersionString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i32,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2EnvironmentStatics2,
    ICoreWebView2EnvironmentStatics2_Vtbl,
    0xdcba13e4_ee49_5860_8499_c49161a7d8ce,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2EnvironmentStatics2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2EnvironmentStatics2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetAvailableBrowserVersionStringWithOptions:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Environment_Manual,
    ICoreWebView2Environment_Manual_Vtbl,
    0xf51cfabe_73ad_5635_a935_6386aef9238e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Environment_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Environment_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CreateCoreWebView2ControllerAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub CreateCoreWebView2CompositionControllerAsync:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ExecuteScriptResult,
    ICoreWebView2ExecuteScriptResult_Vtbl,
    0x9bef80f9_580c_56a0_8db9_75ec792c8421,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ExecuteScriptResult"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ExecuteScriptResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Succeeded:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ResultAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Exception: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ExecuteScriptResult_Manual,
    ICoreWebView2ExecuteScriptResult_Manual_Vtbl,
    0x5931bc73_376c_5ba7_bcbb_3caec6d1ff5b,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ExecuteScriptResult_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ExecuteScriptResult_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TryGetResultAsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
        *mut i32,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2File,
    ICoreWebView2File_Vtbl,
    0xcab45512_9594_50f1_ac3c_9cc103b574a3,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2File"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2File_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Path: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2FileSystemHandle,
    ICoreWebView2FileSystemHandle_Vtbl,
    0x241cb4c8_0021_5f72_8bf2_e141dce4c151,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2FileSystemHandle"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2FileSystemHandle_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2FileSystemHandleKind,
    ) -> windows_core::HRESULT,
    pub Path: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Permission: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2FileSystemHandlePermission,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Frame,
    ICoreWebView2Frame_Vtbl,
    0x02ffcbf9_19e7_5bb8_8273_346420fb1503,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Frame"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Frame_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NameChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNameChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Destroyed: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDestroyed:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub RemoveHostObjectFromScript: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsDestroyed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Frame2,
    ICoreWebView2Frame2_Vtbl,
    0x33dbc9c9_a103_56e3_b722_363814200320,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Frame2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Frame2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub NavigationStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNavigationStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ContentLoading: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveContentLoading:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NavigationCompleted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNavigationCompleted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub DOMContentLoaded: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDOMContentLoaded:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub WebMessageReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWebMessageReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ExecuteScriptAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PostWebMessageAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PostWebMessageAsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Frame3,
    ICoreWebView2Frame3_Vtbl,
    0x6545dac4_1666_50a5_bbe8_ec04842a466f,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Frame3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Frame3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PermissionRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePermissionRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Frame4,
    ICoreWebView2Frame4_Vtbl,
    0xd46cd758_64b9_543e_a7b8_cac9b4c059a7,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Frame4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Frame4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PostSharedBufferToScript: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2SharedBufferAccess,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Frame5,
    ICoreWebView2Frame5_Vtbl,
    0x27c4803d_9a7f_599a_bf72_07e8dc964a5b,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Frame5"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Frame5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FrameId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Frame6,
    ICoreWebView2Frame6_Vtbl,
    0xba197dad_d2f4_5127_80b8_faab02ec211e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Frame6"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Frame6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ScreenCaptureStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveScreenCaptureStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2FrameCreatedEventArgs,
    ICoreWebView2FrameCreatedEventArgs_Vtbl,
    0x527b01b8_fc6d_5543_8dce_96cdfdb32c81,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2FrameCreatedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2FrameCreatedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Frame: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2FrameInfo,
    ICoreWebView2FrameInfo_Vtbl,
    0xf9b82e06_73f3_513b_bc2c_445ddedba976,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2FrameInfo"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2FrameInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Source: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2FrameInfo2,
    ICoreWebView2FrameInfo2_Vtbl,
    0x7f0770c6_0d5e_529b_b00c_f15656f605c4,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2FrameInfo2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2FrameInfo2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ParentFrameInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FrameId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub FrameKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2FrameKind,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2HttpHeadersCollectionIterator,
    ICoreWebView2HttpHeadersCollectionIterator_Vtbl,
    0xadf264ee_d980_5f48_a60e_8705de046608,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2HttpHeadersCollectionIterator"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2HttpHeadersCollectionIterator_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2HttpRequestHeaders,
    ICoreWebView2HttpRequestHeaders_Vtbl,
    0xdc2226c7_3515_55bb_bcb2_57b78f86b91d,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2HttpRequestHeaders"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2HttpRequestHeaders_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetHeader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetHeaders: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Contains: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub SetHeader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub RemoveHeader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2HttpResponseHeaders,
    ICoreWebView2HttpResponseHeaders_Vtbl,
    0xf3d383e9_747f_5574_8662_9a6b920cecd4,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2HttpResponseHeaders"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2HttpResponseHeaders_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AppendHeader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Contains: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut bool,
    ) -> windows_core::HRESULT,
    pub GetHeader: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetHeaders: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2LaunchingExternalUriSchemeEventArgs,
    ICoreWebView2LaunchingExternalUriSchemeEventArgs_Vtbl,
    0x6ab44f8d_ec6a_56a1_ae3c_9c55dff6cbc6,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2LaunchingExternalUriSchemeEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2LaunchingExternalUriSchemeEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InitiatingOrigin: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsUserInitiated:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Cancel:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCancel: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2MoveFocusRequestedEventArgs,
    ICoreWebView2MoveFocusRequestedEventArgs_Vtbl,
    0x2e29103b_ecdd_5c1d_b288_3f066d608919,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2MoveFocusRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2MoveFocusRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Reason: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2MoveFocusReason,
    ) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NavigationCompletedEventArgs,
    ICoreWebView2NavigationCompletedEventArgs_Vtbl,
    0x4865e238_036a_5664_95a3_447ec44cf498,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NavigationCompletedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NavigationCompletedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSuccess:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub WebErrorStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2WebErrorStatus,
    ) -> windows_core::HRESULT,
    pub NavigationId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NavigationCompletedEventArgs2,
    ICoreWebView2NavigationCompletedEventArgs2_Vtbl,
    0x6e4d3c33_a6e2_5896_90c5_68b4b5e55b40,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NavigationCompletedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NavigationCompletedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HttpStatusCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NavigationStartingEventArgs,
    ICoreWebView2NavigationStartingEventArgs_Vtbl,
    0x548d23d3_fea3_5616_bd05_ae08066c86d3,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NavigationStartingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NavigationStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsUserInitiated:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsRedirected:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub RequestHeaders: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Cancel:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCancel: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub NavigationId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NavigationStartingEventArgs2,
    ICoreWebView2NavigationStartingEventArgs2_Vtbl,
    0xd7a3824e_7654_5c4b_b069_e6501634d84c,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NavigationStartingEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NavigationStartingEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AdditionalAllowedFrameAncestors: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetAdditionalAllowedFrameAncestors: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NavigationStartingEventArgs3,
    ICoreWebView2NavigationStartingEventArgs3_Vtbl,
    0x17db72f6_e995_59f6_91ba_4411e755f3ab,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NavigationStartingEventArgs3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NavigationStartingEventArgs3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub NavigationKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2NavigationKind,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NewWindowRequestedEventArgs,
    ICoreWebView2NewWindowRequestedEventArgs_Vtbl,
    0xe6e013ba_aec8_532e_9ac9_1590af7b25ec,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NewWindowRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NewWindowRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NewWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetNewWindow: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsUserInitiated:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub WindowFeatures: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NewWindowRequestedEventArgs2,
    ICoreWebView2NewWindowRequestedEventArgs2_Vtbl,
    0xf4806259_e63a_5c0b_a02c_5f10e11094f4,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NewWindowRequestedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NewWindowRequestedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NewWindowRequestedEventArgs3,
    ICoreWebView2NewWindowRequestedEventArgs3_Vtbl,
    0x1f0f7826_8d70_5720_bb8b_d87f63cbfb9c,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NewWindowRequestedEventArgs3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NewWindowRequestedEventArgs3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub OriginalSourceFrameInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NonClientRegionChangedEventArgs,
    ICoreWebView2NonClientRegionChangedEventArgs_Vtbl,
    0x4f583622_cd0f_55d6_be7e_8a8f99a20e62,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NonClientRegionChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NonClientRegionChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RegionKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2NonClientRegionKind,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Notification,
    ICoreWebView2Notification_Vtbl,
    0x2516351d_6ccd_5484_bff3_75f4dd4749e5,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Notification"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Notification_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Body: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Direction: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2TextDirectionKind,
    ) -> windows_core::HRESULT,
    pub Language: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Tag: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IconUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Title: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub BadgeUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub BodyImageUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ShouldRenotify:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub RequiresInteraction:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsSilent:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Timestamp:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub CloseRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveCloseRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ReportShown: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub ReportClicked: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub ReportClosed: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2NotificationReceivedEventArgs,
    ICoreWebView2NotificationReceivedEventArgs_Vtbl,
    0x9416a036_5e06_57cb_8bbb_7f6ea1dc9a3d,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2NotificationReceivedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2NotificationReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SenderOrigin: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Notification: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Notification_Manual2,
    ICoreWebView2Notification_Manual2_Vtbl,
    0xa2c84873_f40e_5ade_a7db_e478233c5897,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Notification_Manual2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Notification_Manual2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub VibrationPattern: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PermissionRequestedEventArgs,
    ICoreWebView2PermissionRequestedEventArgs_Vtbl,
    0x118bdd9b_cef1_5910_929e_c1a321328239,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PermissionRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PermissionRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PermissionKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PermissionKind,
    ) -> windows_core::HRESULT,
    pub IsUserInitiated:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub State: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PermissionState,
    ) -> windows_core::HRESULT,
    pub SetState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PermissionState,
    ) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PermissionRequestedEventArgs2,
    ICoreWebView2PermissionRequestedEventArgs2_Vtbl,
    0xa6652fba_ebe5_5891_addc_cb37da8f7e66,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PermissionRequestedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PermissionRequestedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PermissionRequestedEventArgs3,
    ICoreWebView2PermissionRequestedEventArgs3_Vtbl,
    0x200e8bcc_bc11_5beb_aa7a_79d4c95d73aa,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PermissionRequestedEventArgs3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PermissionRequestedEventArgs3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SavesInProfile:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetSavesInProfile:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PermissionSetting,
    ICoreWebView2PermissionSetting_Vtbl,
    0xb4158d0b_8ef8_575f_8e99_5fe02e8b579e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PermissionSetting"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PermissionSetting_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PermissionKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PermissionKind,
    ) -> windows_core::HRESULT,
    pub PermissionOrigin: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PermissionState: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PermissionState,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PointerInfo,
    ICoreWebView2PointerInfo_Vtbl,
    0xc3860e0d_c018_5a84_bc06_9f8f7b275dff,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PointerInfo"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PointerInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PointerKind:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetPointerKind:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub PointerId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetPointerId:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub FrameId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetFrameId: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub PointerFlags:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetPointerFlags:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub PointerDeviceRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub SetPointerDeviceRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub DisplayRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub SetDisplayRect: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub PixelLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SetPixelLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub HimetricLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SetHimetricLocation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub PixelLocationRaw: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SetPixelLocationRaw: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub HimetricLocationRaw: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SetHimetricLocationRaw: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub Time: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetTime: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub HistoryCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetHistoryCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub InputData:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetInputData:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub KeyStates:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetKeyStates:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub PerformanceCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
    pub SetPerformanceCount:
        unsafe extern "system" fn(*mut core::ffi::c_void, u64) -> windows_core::HRESULT,
    pub ButtonChangeKind:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetButtonChangeKind:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub PenFlags:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetPenFlags:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub PenMask:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetPenMask: unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub PenPressure:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetPenPressure:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub PenRotation:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetPenRotation:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub PenTiltX:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetPenTiltX:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub PenTiltY:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetPenTiltY:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub TouchFlags:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetTouchFlags:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub TouchMask:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetTouchMask:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub TouchContact: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub SetTouchContact: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub TouchContactRaw: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub SetTouchContactRaw: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Rect,
    ) -> windows_core::HRESULT,
    pub TouchOrientation:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetTouchOrientation:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
    pub TouchPressure:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub SetTouchPressure:
        unsafe extern "system" fn(*mut core::ffi::c_void, u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PrintSettings,
    ICoreWebView2PrintSettings_Vtbl,
    0x9c75c8c0_ef3d_58a8_9a8c_18eed9fd0f16,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PrintSettings"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PrintSettings_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Orientation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PrintOrientation,
    ) -> windows_core::HRESULT,
    pub SetOrientation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PrintOrientation,
    ) -> windows_core::HRESULT,
    pub ScaleFactor:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetScaleFactor:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub PageWidth:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetPageWidth:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub PageHeight:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetPageHeight:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub MarginTop:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetMarginTop:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub MarginBottom:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetMarginBottom:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub MarginLeft:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetMarginLeft:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub MarginRight:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut f64) -> windows_core::HRESULT,
    pub SetMarginRight:
        unsafe extern "system" fn(*mut core::ffi::c_void, f64) -> windows_core::HRESULT,
    pub ShouldPrintBackgrounds:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShouldPrintBackgrounds:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ShouldPrintSelectionOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShouldPrintSelectionOnly:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub ShouldPrintHeaderAndFooter:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetShouldPrintHeaderAndFooter:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub HeaderTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetHeaderTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FooterUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetFooterUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PrintSettings2,
    ICoreWebView2PrintSettings2_Vtbl,
    0xd2a97895_ca6e_57fc_905d_c6f77a081768,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PrintSettings2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PrintSettings2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PageRanges: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPageRanges: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PagesPerSide:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetPagesPerSide:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub Copies:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetCopies: unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub Collation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PrintCollation,
    ) -> windows_core::HRESULT,
    pub SetCollation: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PrintCollation,
    ) -> windows_core::HRESULT,
    pub ColorMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PrintColorMode,
    ) -> windows_core::HRESULT,
    pub SetColorMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PrintColorMode,
    ) -> windows_core::HRESULT,
    pub Duplex: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PrintDuplex,
    ) -> windows_core::HRESULT,
    pub SetDuplex: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PrintDuplex,
    ) -> windows_core::HRESULT,
    pub MediaSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PrintMediaSize,
    ) -> windows_core::HRESULT,
    pub SetMediaSize: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PrintMediaSize,
    ) -> windows_core::HRESULT,
    pub PrinterName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetPrinterName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PrivatePartial,
    ICoreWebView2PrivatePartial_Vtbl,
    0x2850f27c_0c9d_5cdc_b356_18f5b97d9fcf,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PrivatePartial"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PrivatePartial_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2PrivatePartialController,
    ICoreWebView2PrivatePartialController_Vtbl,
    0x527f6678_8629_5c2a_bc3b_8d5c95e2b9bc,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2PrivatePartialController"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2PrivatePartialController_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsBrowserHitTransparent:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessExtendedInfo,
    ICoreWebView2ProcessExtendedInfo_Vtbl,
    0x60e9238b_621d_57e8_b670_74382b2380a7,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ProcessExtendedInfo"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ProcessExtendedInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProcessInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AssociatedFrameInfos: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessFailedEventArgs,
    ICoreWebView2ProcessFailedEventArgs_Vtbl,
    0x25a8f8c9_d944_539d_afa3_24172b48ef47,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ProcessFailedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ProcessFailedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProcessFailedKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ProcessFailedKind,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessFailedEventArgs2,
    ICoreWebView2ProcessFailedEventArgs2_Vtbl,
    0xc5d9c952_b456_5dc7_9f76_fde967484af5,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ProcessFailedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ProcessFailedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Reason: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ProcessFailedReason,
    ) -> windows_core::HRESULT,
    pub ExitCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub ProcessDescription: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FrameInfosForFailedProcess: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessFailedEventArgs3,
    ICoreWebView2ProcessFailedEventArgs3_Vtbl,
    0xd129a419_adae_5c3c_8fce_5592994e9cd3,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ProcessFailedEventArgs3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ProcessFailedEventArgs3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FailureSourceModulePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ProcessInfo,
    ICoreWebView2ProcessInfo_Vtbl,
    0xb6ec37e1_23eb_5924_b346_e837890aa9d5,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ProcessInfo"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ProcessInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProcessId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ProcessKind,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile,
    ICoreWebView2Profile_Vtbl,
    0xd4bdd25c_a2db_5c03_9659_abdeb9793621,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Profile"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Profile_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ProfileName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsInPrivateModeEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ProfilePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DefaultDownloadFolderPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetDefaultDownloadFolderPath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PreferredColorScheme: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PreferredColorScheme,
    ) -> windows_core::HRESULT,
    pub SetPreferredColorScheme: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PreferredColorScheme,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile2,
    ICoreWebView2Profile2_Vtbl,
    0x93d21e18_1b06_59d0_9687_10f4844b016d,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Profile2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Profile2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ClearBrowsingDataAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2BrowsingDataKinds,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile3,
    ICoreWebView2Profile3_Vtbl,
    0x507ed587_c511_5e47_be5b_fc9ccdf179b6,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Profile3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Profile3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PreferredTrackingPreventionLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2TrackingPreventionLevel,
    ) -> windows_core::HRESULT,
    pub SetPreferredTrackingPreventionLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2TrackingPreventionLevel,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile4,
    ICoreWebView2Profile4_Vtbl,
    0xeeae109a_f641_5a5b_942f_9922594ffb4d,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Profile4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Profile4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SetPermissionStateAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PermissionKind,
        *mut core::ffi::c_void,
        CoreWebView2PermissionState,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile5,
    ICoreWebView2Profile5_Vtbl,
    0xc9aac8f7_e502_5485_b033_99e4940ee0f1,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Profile5"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Profile5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CookieManager: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile6,
    ICoreWebView2Profile6_Vtbl,
    0xc16a4665_9d44_5768_94a3_69b3976fc3d6,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Profile6"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Profile6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPasswordAutosaveEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsPasswordAutosaveEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsGeneralAutofillEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsGeneralAutofillEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile7,
    ICoreWebView2Profile7_Vtbl,
    0x5f665761_5c12_5f39_b9fe_607e6e94add1,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Profile7"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Profile7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AddBrowserExtensionAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Profile8,
    ICoreWebView2Profile8_Vtbl,
    0x9362d39c_d521_59e9_88fd_7c5aa1167da6,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Profile8"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Profile8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Deleted: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDeleted:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub Delete: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SaveAsUIShowingEventArgs,
    ICoreWebView2SaveAsUIShowingEventArgs_Vtbl,
    0xcc39a250_2b4c_5608_9097_c59b8a8231b9,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2SaveAsUIShowingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2SaveAsUIShowingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ContentMimeType: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Cancel:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCancel: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub SuppressDefaultDialog:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetSuppressDefaultDialog:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub SaveAsFilePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetSaveAsFilePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub AllowReplace:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAllowReplace:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2SaveAsKind,
    ) -> windows_core::HRESULT,
    pub SetKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2SaveAsKind,
    ) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SaveFileSecurityCheckStartingEventArgs,
    ICoreWebView2SaveFileSecurityCheckStartingEventArgs_Vtbl,
    0x6f6b50ff_3eae_5c4c_a29f_6fce822a04e0,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2SaveFileSecurityCheckStartingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2SaveFileSecurityCheckStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CancelSave:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCancelSave:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub DocumentOriginUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FileExtension: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FilePath: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SuppressDefaultPolicy:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetSuppressDefaultPolicy:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ScreenCaptureStartingEventArgs,
    ICoreWebView2ScreenCaptureStartingEventArgs_Vtbl,
    0x35f0e2bb_94b0_5be7_b633_f87244e38bfe,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ScreenCaptureStartingEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ScreenCaptureStartingEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Cancel:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetCancel: unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub Handled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetHandled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub OriginalSourceFrameInfo: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ScriptDialogOpeningEventArgs,
    ICoreWebView2ScriptDialogOpeningEventArgs_Vtbl,
    0xa4315212_c7eb_568a_86e4_c61e31ba6cda,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ScriptDialogOpeningEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ScriptDialogOpeningEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ScriptDialogKind,
    ) -> windows_core::HRESULT,
    pub Message: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DefaultText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResultText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetResultText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Accept: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ScriptException,
    ICoreWebView2ScriptException_Vtbl,
    0x09bc3ce3_3978_50a5_86ae_5c596d371c4e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ScriptException"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ScriptException_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub LineNumber:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub ColumnNumber:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Message: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ToJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2ServerCertificateErrorDetectedEventArgs,
    ICoreWebView2ServerCertificateErrorDetectedEventArgs_Vtbl,
    0x90fdc703_5a9e_56f6_a422_7c114c736420,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2ServerCertificateErrorDetectedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2ServerCertificateErrorDetectedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ErrorStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2WebErrorStatus,
    ) -> windows_core::HRESULT,
    pub RequestUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ServerCertificate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Action: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2ServerCertificateErrorAction,
    ) -> windows_core::HRESULT,
    pub SetAction: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2ServerCertificateErrorAction,
    ) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings,
    ICoreWebView2Settings_Vtbl,
    0x003b325e_74cd_52dd_8024_ebb8be38e48e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsScriptEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsScriptEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsWebMessageEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsWebMessageEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AreDefaultScriptDialogsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreDefaultScriptDialogsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsStatusBarEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsStatusBarEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AreDevToolsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreDevToolsEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AreDefaultContextMenusEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreDefaultContextMenusEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub AreHostObjectsAllowed:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreHostObjectsAllowed:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsZoomControlEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsZoomControlEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsBuiltInErrorPageEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsBuiltInErrorPageEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings2,
    ICoreWebView2Settings2_Vtbl,
    0x377d3480_fdb2_56e7_bade_507d352887e9,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UserAgent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetUserAgent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings3,
    ICoreWebView2Settings3_Vtbl,
    0x52200f01_5309_5b2e_a03c_3d2677591940,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AreBrowserAcceleratorKeysEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetAreBrowserAcceleratorKeysEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings4,
    ICoreWebView2Settings4_Vtbl,
    0xd6a955f0_daef_5a6a_a6f6_c72f0ede7620,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPasswordAutosaveEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsPasswordAutosaveEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsGeneralAutofillEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsGeneralAutofillEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings5,
    ICoreWebView2Settings5_Vtbl,
    0xafc42b23_4839_5d73_acf7_e0335631abf5,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings5"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsPinchZoomEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsPinchZoomEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings6,
    ICoreWebView2Settings6_Vtbl,
    0x3fe4ae85_0540_5bf1_b4d9_99ec57aa64f5,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings6"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSwipeNavigationEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsSwipeNavigationEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings7,
    ICoreWebView2Settings7_Vtbl,
    0x688027cd_9f84_59e8_8d5c_91123df24b92,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings7"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HiddenPdfToolbarItems: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2PdfToolbarItems,
    ) -> windows_core::HRESULT,
    pub SetHiddenPdfToolbarItems: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PdfToolbarItems,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings8,
    ICoreWebView2Settings8_Vtbl,
    0x956f1a8f_3198_5577_b250_7d91d17f7eed,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings8"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsReputationCheckingRequired:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsReputationCheckingRequired:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings9,
    ICoreWebView2Settings9_Vtbl,
    0x4c346681_714d_5a3d_8105_2a7b80beeab5,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings9"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings9_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsNonClientRegionSupportEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsNonClientRegionSupportEnabled:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2Settings_Manual,
    ICoreWebView2Settings_Manual_Vtbl,
    0x0a538c87_e000_511c_87ca_ded3413d03da,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2Settings_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2Settings_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HostObjectDispatchAdapter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetHostObjectDispatchAdapter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SharedBuffer,
    ICoreWebView2SharedBuffer_Vtbl,
    0x2907cc84_f843_5959_8734_f871766f8f13,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2SharedBuffer"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2SharedBuffer_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Size: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u64) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub OpenStream: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    OpenStream: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SharedBuffer_Manual,
    ICoreWebView2SharedBuffer_Manual_Vtbl,
    0x1aa4e213_ace3_5f74_a2ae_c6489ceb3239,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2SharedBuffer_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2SharedBuffer_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Buffer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2SourceChangedEventArgs,
    ICoreWebView2SourceChangedEventArgs_Vtbl,
    0xca437b2c_6a18_5552_b749_b198f8cc34d9,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2SourceChangedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2SourceChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsNewDocument:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebMessageReceivedEventArgs,
    ICoreWebView2WebMessageReceivedEventArgs_Vtbl,
    0xeb066159_b725_5d5b_adc8_f5d7b9290304,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WebMessageReceivedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WebMessageReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Source: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WebMessageAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TryGetWebMessageAsString: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebMessageReceivedEventArgs2,
    ICoreWebView2WebMessageReceivedEventArgs2_Vtbl,
    0x71dc5fa0_08a0_5dea_9363_799df5021452,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WebMessageReceivedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WebMessageReceivedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AdditionalObjects: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceRequest,
    ICoreWebView2WebResourceRequest_Vtbl,
    0x5c742259_67d2_5df2_8382_0f201b4d7197,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WebResourceRequest"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WebResourceRequest_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Uri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Method: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetMethod: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub Content: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    Content: usize,
    #[cfg(feature = "Storage_Streams")]
    pub SetContent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    SetContent: usize,
    pub Headers: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceRequestedEventArgs,
    ICoreWebView2WebResourceRequestedEventArgs_Vtbl,
    0x577f1fc4_c943_54a9_9700_bd469b48bd41,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WebResourceRequestedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WebResourceRequestedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Request: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Response: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetResponse: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ResourceContext: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2WebResourceContext,
    ) -> windows_core::HRESULT,
    pub GetDeferral: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceRequestedEventArgs2,
    ICoreWebView2WebResourceRequestedEventArgs2_Vtbl,
    0x0bbe4b89_88a9_575a_b09e_7946ee415e94,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WebResourceRequestedEventArgs2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WebResourceRequestedEventArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RequestedSourceKind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceResponse,
    ICoreWebView2WebResourceResponse_Vtbl,
    0x14621923_e485_5f44_8f5d_bd4243bc398f,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WebResourceResponse"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WebResourceResponse_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    #[cfg(feature = "Storage_Streams")]
    pub Content: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    Content: usize,
    #[cfg(feature = "Storage_Streams")]
    pub SetContent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    SetContent: usize,
    pub Headers: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StatusCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub SetStatusCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> windows_core::HRESULT,
    pub ReasonPhrase: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetReasonPhrase: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceResponseReceivedEventArgs,
    ICoreWebView2WebResourceResponseReceivedEventArgs_Vtbl,
    0x12424671_9711_54f4_bcdf_5f307add6ec2,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WebResourceResponseReceivedEventArgs"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WebResourceResponseReceivedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Request: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Response: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WebResourceResponseView,
    ICoreWebView2WebResourceResponseView_Vtbl,
    0x33ee060b_b578_5698_b541_fef87fe7fe72,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WebResourceResponseView"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WebResourceResponseView_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Headers: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StatusCode:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub ReasonPhrase: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub GetContentAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    GetContentAsync: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2WindowFeatures,
    ICoreWebView2WindowFeatures_Vtbl,
    0xee8686d6_056f_5e06_824f_4e2a24c1c1d6,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2WindowFeatures"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2WindowFeatures_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HasPosition:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub HasSize:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Left: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub Top: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub Height:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub Width: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
    pub ShouldDisplayMenuBar:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ShouldDisplayStatus:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ShouldDisplayToolbar:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ShouldDisplayScrollBars:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_10,
    ICoreWebView2_10_Vtbl,
    0xa7b20434_970f_54b1_aa63_3c42671fa9ab,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_10"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_10_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub BasicAuthenticationRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveBasicAuthenticationRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_11,
    ICoreWebView2_11_Vtbl,
    0xc00acbb1_ae32_501f_ad19_9d0ac32d6142,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_11"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_11_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ContextMenuRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveContextMenuRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub CallDevToolsProtocolMethodForSessionAsync:
        unsafe extern "system" fn(
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut core::ffi::c_void,
            *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_12,
    ICoreWebView2_12_Vtbl,
    0xdbbbe9a1_18d3_5f67_b362_0f4ae937d754,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_12"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_12_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub StatusBarText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StatusBarTextChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveStatusBarTextChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_13,
    ICoreWebView2_13_Vtbl,
    0x314b5846_dbc7_5de4_a792_647ea0f3296a,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_13"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_13_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Profile: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_14,
    ICoreWebView2_14_Vtbl,
    0xa7647b24_3b1e_50a9_be24_6e8ac63fe491,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_14"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_14_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ServerCertificateErrorDetected: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveServerCertificateErrorDetected:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ClearServerCertificateErrorActionsAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_15,
    ICoreWebView2_15_Vtbl,
    0x4443f532_d2ba_5ae2_a9b3_8de62bd5d4a9,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_15"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_15_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FaviconUri: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FaviconChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFaviconChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub GetFaviconAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2FaviconImageFormat,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    GetFaviconAsync: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_16,
    ICoreWebView2_16_Vtbl,
    0x61d0a57c_6c4f_50ff_a137_314b0099a2b8,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_16"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_16_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PrintAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ShowPrintUI: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2PrintDialogKind,
    ) -> windows_core::HRESULT,
    #[cfg(feature = "Storage_Streams")]
    pub PrintToPdfStreamAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    #[cfg(not(feature = "Storage_Streams"))]
    PrintToPdfStreamAsync: usize,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_17,
    ICoreWebView2_17_Vtbl,
    0x2345f9db_5488_559a_82af_9086cc4f7988,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_17"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_17_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PostSharedBufferToScript: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2SharedBufferAccess,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_18,
    ICoreWebView2_18_Vtbl,
    0x94f52e61_9d75_5a81_acd3_830ff29ce6f7,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_18"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_18_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub LaunchingExternalUriScheme: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveLaunchingExternalUriScheme:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_19,
    ICoreWebView2_19_Vtbl,
    0x35a94a5c_e027_5dc5_8c2b_c2fc7d589159,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_19"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_19_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub MemoryUsageTargetLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2MemoryUsageTargetLevel,
    ) -> windows_core::HRESULT,
    pub SetMemoryUsageTargetLevel: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2MemoryUsageTargetLevel,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_2,
    ICoreWebView2_2_Vtbl,
    0x578cb133_2873_5408_bd9e_389bbe9fa7fa,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CookieManager: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Environment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub WebResourceResponseReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveWebResourceResponseReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub DOMContentLoaded: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDOMContentLoaded:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub NavigateWithWebResourceRequest: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_20,
    ICoreWebView2_20_Vtbl,
    0x859c4805_e988_50d5_85d7_a50643fc815e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_20"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_20_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FrameId:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_21,
    ICoreWebView2_21_Vtbl,
    0xf7fc7705_7922_5abc_9e24_c64f1c14b185,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_21"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_21_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ExecuteScriptWithResultAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_22,
    ICoreWebView2_22_Vtbl,
    0xd58aa4cf_9b67_5419_8565_f401a98feeb2,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_22"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_22_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_23,
    ICoreWebView2_23_Vtbl,
    0xd6767391_fdfe_5b95_96ae_11de6b8726dd,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_23"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_23_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_24,
    ICoreWebView2_24_Vtbl,
    0x469056b8_e78d_55ed_9af1_207a7f60911f,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_24"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_24_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub NotificationReceived: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveNotificationReceived:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_25,
    ICoreWebView2_25_Vtbl,
    0xb8e2edce_d943_5871_8397_483dbd6c0f9e,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_25"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_25_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SaveAsUIShowing: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSaveAsUIShowing:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub ShowSaveAsUIAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_26,
    ICoreWebView2_26_Vtbl,
    0xe7d803dd_b2f4_5fa3_8e63_114489d4063d,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_26"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_26_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SaveFileSecurityCheckStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveSaveFileSecurityCheckStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_27,
    ICoreWebView2_27_Vtbl,
    0xd964f497_ffdf_5bcd_bf52_ff4585f2ebc2,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_27"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_27_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ScreenCaptureStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveScreenCaptureStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_3,
    ICoreWebView2_3_Vtbl,
    0xa8c76ae7_6170_5dfe_8f00_79cd76a9b4d9,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_3"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsSuspended:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub TrySuspendAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Resume: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub SetVirtualHostNameToFolderMapping: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2HostResourceAccessKind,
    ) -> windows_core::HRESULT,
    pub ClearVirtualHostNameToFolderMapping: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    )
        -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_4,
    ICoreWebView2_4_Vtbl,
    0x4ac595ce_1502_5775_b2c8_22c11a369c25,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_4"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FrameCreated: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveFrameCreated:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub DownloadStarting: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveDownloadStarting:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_5,
    ICoreWebView2_5_Vtbl,
    0xdd6af643_220c_5dc6_b0a8_22c41e472595,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_5"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_5_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ClientCertificateRequested: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveClientCertificateRequested:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_6,
    ICoreWebView2_6_Vtbl,
    0x92b34b96_853d_5bb6_ac52_30297ce805f1,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_6"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_6_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub OpenTaskManagerWindow:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_7,
    ICoreWebView2_7_Vtbl,
    0xf9b7107a_2e09_5596_a033_911ba12315f7,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_7"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_7_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PrintToPdfAsync: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_8,
    ICoreWebView2_8_Vtbl,
    0xaa2503c0_8d1c_5a3d_b898_f55f7595268a,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_8"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_8_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsMuted:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub SetIsMuted:
        unsafe extern "system" fn(*mut core::ffi::c_void, bool) -> windows_core::HRESULT,
    pub IsDocumentPlayingAudio:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub IsMutedChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveIsMutedChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub IsDocumentPlayingAudioChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveIsDocumentPlayingAudioChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_9,
    ICoreWebView2_9_Vtbl,
    0x64b2ec16_0b29_5216_bf86_e575c88f7031,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_9"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_9_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsDefaultDownloadDialogOpen:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub DefaultDownloadDialogCornerAlignment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CoreWebView2DefaultDownloadDialogCornerAlignment,
    )
        -> windows_core::HRESULT,
    pub SetDefaultDownloadDialogCornerAlignment: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        CoreWebView2DefaultDownloadDialogCornerAlignment,
    )
        -> windows_core::HRESULT,
    pub DefaultDownloadDialogMargin: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub SetDefaultDownloadDialogMargin: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        super::super::super::super::Windows::Foundation::Point,
    ) -> windows_core::HRESULT,
    pub IsDefaultDownloadDialogOpenChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveIsDefaultDownloadDialogOpenChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
    pub OpenDefaultDownloadDialog:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
    pub CloseDefaultDownloadDialog:
        unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_Manual,
    ICoreWebView2_Manual_Vtbl,
    0x2d988546_9962_516b_be53_859fb0f50179,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_Manual"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_Manual_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub AddWebResourceRequestedFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2WebResourceContext,
        CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::HRESULT,
    pub RemoveWebResourceRequestedFilter: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        CoreWebView2WebResourceContext,
        CoreWebView2WebResourceRequestSourceKinds,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICoreWebView2_Manual2,
    ICoreWebView2_Manual2_Vtbl,
    0x57d0c484_f304_52d4_85a6_68cfafd63b61,
    b"Microsoft.Web.WebView2.Core.ICoreWebView2_Manual2"
);
#[repr(C)]
#[doc(hidden)]
pub struct ICoreWebView2_Manual2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PostWebMessageAsJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
