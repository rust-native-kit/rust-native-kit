//! An event of a WinRT object for a closure that holds the state of a
//! screen. The object here is a command that Rust implements, so the test
//! needs Windows and nothing of the Windows App SDK at run time.
#![cfg(windows)]
#![allow(non_snake_case)]

use rnkit_windows::{Local, on_event, sdk};
use sdk::{
    Microsoft::UI::Xaml::Input::{ICommand, ICommand_Impl},
    Windows::Foundation::EventHandler,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering::SeqCst},
};
use windows_core::{ComObject, IInspectable, Interface, Ref, Result, implement};

/// A command that tells its handlers whenever it is executed.
///
/// Windows may call an object from any thread, so what a Rust type holds
/// must be `Send` and `Sync`. A reference to an interface is neither. A
/// `Local` holds what stays on the thread of the window.
#[implement(ICommand)]
struct Telling {
    handlers: Local<RefCell<Vec<EventHandler<IInspectable>>>>,
    removed: AtomicU32,
}

impl Default for Telling {
    fn default() -> Self {
        Self {
            handlers: Local::new(RefCell::default()),
            removed: AtomicU32::new(0),
        }
    }
}

impl ICommand_Impl for Telling_Impl {
    fn CanExecuteChanged(&self, handler: Ref<EventHandler<IInspectable>>) -> Result<i64> {
        let owner = self.handlers.get();
        let mut handlers = owner.borrow_mut();
        handlers.push(handler.ok()?.clone());
        Ok(handlers.len() as i64)
    }

    fn RemoveCanExecuteChanged(&self, _token: i64) -> Result<()> {
        self.removed.fetch_add(1, SeqCst);
        Ok(())
    }

    fn CanExecute(&self, _parameter: Ref<IInspectable>) -> Result<bool> {
        Ok(true)
    }

    fn Execute(&self, parameter: Ref<IInspectable>) -> Result<()> {
        // No borrow is held while a handler runs.
        let handlers = self.handlers.get().borrow().clone();
        for handler in handlers {
            handler.Invoke(None, parameter.as_ref())?;
        }
        Ok(())
    }
}

#[test]
fn a_closure_with_the_state_of_a_screen_hears_an_event() -> Result<()> {
    let telling = ComObject::new(Telling::default());
    let command: ICommand = telling.to_interface();
    // Like the state of a screen, this stays on its thread.
    let heard = Rc::new(Cell::new(0));
    let hears = heard.clone();
    on_event(
        &command,
        ICommand::CanExecuteChanged,
        move |command, argument| {
            // The handler gets the object it was added to, and what the event carries.
            assert!(command.CanExecute(None).unwrap());
            hears.set(hears.get() + if argument.is_some() { 10 } else { 1 });
        },
    )?;
    command.Execute(None)?;
    assert_eq!(heard.get(), 1);
    command.Execute(&command.cast::<IInspectable>()?)?;
    assert_eq!(heard.get(), 11);

    // The handler stays for as long as its object lives, and no longer: the
    // object owns the closure, and the closure does not hold the object.
    assert_eq!(telling.removed.load(SeqCst), 0);
    assert_eq!(Rc::strong_count(&heard), 2);
    drop(command);
    drop(telling);
    assert_eq!(Rc::strong_count(&heard), 1);
    Ok(())
}

#[test]
fn a_handler_added_by_hand_holds_state_through_a_local() -> Result<()> {
    let command: ICommand = Telling::default().into();
    let heard = Rc::new(Cell::new(0));
    let hears = Local::new(heard.clone());
    let revoker = command.CanExecuteChanged(move |_, _| {
        let heard = hears.get();
        heard.set(heard.get() + 1);
    })?;
    command.Execute(None)?;
    assert_eq!(heard.get(), 1);
    // Dropping what the event returned takes the handler away.
    drop(revoker);
    let telling = command.cast_object::<Telling>()?;
    assert_eq!(telling.removed.load(SeqCst), 1);
    Ok(())
}
