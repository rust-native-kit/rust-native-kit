//! What Rust code supplies to Windows: a handler, an interface, and a type
//! that derives from a class. The first two need nothing but Windows itself,
//! so they run on any machine that has it. Deriving needs the runtime of the
//! Windows App SDK and the thread that XAML starts; it is compiled here and
//! not run.
#![cfg(windows)]
#![allow(non_snake_case)]

use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{
        Application, IApplicationOverrides, IApplicationOverrides_Impl,
        Input::{ICommand, ICommand_Impl},
        LaunchActivatedEventArgs, RoutedEventHandler,
    },
    Windows::Foundation::EventHandler,
};
use std::sync::{
    Arc,
    atomic::{AtomicI64, AtomicU32, Ordering::SeqCst},
};
use windows_core::{ComObject, IInspectable, Ref, Result, implement};

#[test]
fn a_closure_is_a_handler_that_windows_calls() -> Result<()> {
    let calls = Arc::new(AtomicU32::new(0));
    let seen = calls.clone();
    let handler = RoutedEventHandler::new(move |sender, arguments| {
        assert!(sender.is_null() && arguments.is_null());
        seen.fetch_add(1, SeqCst);
        Ok(())
    });
    handler.Invoke(None, None)?;
    handler.Invoke(None, None)?;
    assert_eq!(calls.load(SeqCst), 2);
    Ok(())
}

/// A command as a button of WinUI takes one: an interface of the SDK that
/// any object may implement.
#[implement(ICommand)]
#[derive(Default)]
struct Counting {
    executed: AtomicU32,
    removed: AtomicI64,
}

impl ICommand_Impl for Counting_Impl {
    fn CanExecuteChanged(&self, handler: Ref<EventHandler<IInspectable>>) -> Result<i64> {
        // A real command keeps the handler. This one answers at once.
        handler.ok()?.Invoke(None, None)?;
        Ok(7)
    }

    fn RemoveCanExecuteChanged(&self, token: i64) -> Result<()> {
        self.removed.store(token, SeqCst);
        Ok(())
    }

    fn CanExecute(&self, parameter: Ref<IInspectable>) -> Result<bool> {
        Ok(parameter.is_null())
    }

    fn Execute(&self, _parameter: Ref<IInspectable>) -> Result<()> {
        self.executed.fetch_add(1, SeqCst);
        Ok(())
    }
}

#[test]
fn a_rust_type_is_an_interface_that_windows_calls() -> Result<()> {
    let counting = ComObject::new(Counting::default());
    let command: ICommand = counting.to_interface();
    assert!(command.CanExecute(None)?);
    command.Execute(None)?;
    command.Execute(None)?;
    assert_eq!(counting.executed.load(SeqCst), 2);

    // An event of the interface: adding a handler returns what takes it away.
    let heard = Arc::new(AtomicU32::new(0));
    let hears = heard.clone();
    let revoker = command.CanExecuteChanged(move |_, _| {
        hears.fetch_add(1, SeqCst);
    })?;
    assert_eq!(heard.load(SeqCst), 1);
    assert_eq!(counting.removed.load(SeqCst), 0);
    drop(revoker);
    assert_eq!(counting.removed.load(SeqCst), 7);
    Ok(())
}

/// An application as every WinUI program has one: a Rust type that derives
/// from `Application` and overrides what Windows calls at launch.
#[implement(IApplicationOverrides, Compose = true)]
struct Launching(Arc<AtomicU32>);

impl IApplicationOverrides_Impl for Launching_Impl {
    fn OnLaunched(&self, _arguments: Ref<LaunchActivatedEventArgs>) -> Result<()> {
        self.0.fetch_add(1, SeqCst);
        Ok(())
    }
}

/// Compiled, and not run: see the top of this file.
#[allow(dead_code)]
fn a_rust_type_derives_from_a_class(launched: Arc<AtomicU32>) -> Result<Application> {
    let application = Application::compose(Launching(launched))?;
    // The class calls what the Rust type overrides.
    application.OnLaunched(None)?;
    Ok(application)
}
