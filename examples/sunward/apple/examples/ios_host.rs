//! Mobile RNKit host for apple/Host.swift. Swift owns the display clock.
#![cfg(target_os = "ios")]
use rnkit_gallery::model::{Board, Mode};
use rnkit_game::Session;
use rnkit_game::apple::FrameDriver;
use rust_native::{Host, ios::UIKit, prelude::*};
use std::{cell::RefCell, ffi::c_void, time::Instant};
struct Mounted {
    host: Host<UIKit>,
    driver: FrameDriver,
}
thread_local! {
    static VIEWS: RefCell<[Option<Mounted>;2]> = const {RefCell::new([None,None])};
}
#[unsafe(no_mangle)]
pub extern "C" fn game_open(index: usize) -> *const c_void {
    VIEWS.with(|views| {
        let mut views = views.borrow_mut();
        let Some(slot) = views.get_mut(index) else {
            return std::ptr::null();
        };
        if slot.is_some() {
            return std::ptr::null();
        }
        let host = Host::new(UIKit::new);
        let driver = FrameDriver::default();
        let mode = if index == 0 {
            Mode::Harbor
        } else {
            Mode::Grove
        };
        host.mount(
            driver
                .view(move |app| rnkit_gallery::install(app, mode))
                .fill(),
        );
        let root = host.with_runtime(|ui| std::ptr::from_ref(ui.renderer().root()).cast());
        *slot = Some(Mounted { host, driver });
        root
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn game_frame(index: usize) -> u64 {
    let driver = VIEWS.with(|views| {
        views
            .borrow()
            .get(index)?
            .as_ref()
            .map(|v| v.driver.clone())
    });
    driver
        .and_then(|d| {
            d.frame(Instant::now(), |world| {
                world.resource::<Session<Board>>().ticks
            })
        })
        .unwrap_or_default()
}
#[unsafe(no_mangle)]
pub extern "C" fn game_suspend(index: usize) {
    VIEWS.with(|views| {
        if let Some(Some(v)) = views.borrow().get(index) {
            v.driver.suspend();
        }
    });
}
#[unsafe(no_mangle)]
pub extern "C" fn game_close(index: usize) {
    let view = VIEWS.with(|views| views.borrow_mut().get_mut(index).and_then(Option::take));
    if let Some(view) = view {
        view.host.close();
    }
}
