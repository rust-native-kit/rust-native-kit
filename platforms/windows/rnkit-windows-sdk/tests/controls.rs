//! Keep downstream access to the complete projection additive, even when
//! the kit's own adapter requested just its host controls.
#![cfg(windows)]
#[cfg(any(feature = "_rnkit_controls", feature = "_rnkit_peers"))]
use windows_core::Result;

#[cfg(any(feature = "_rnkit_controls", feature = "UI_Xaml_Controls"))]
#[test]
fn host_controls_have_their_normal_types() {
    use rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::{Button, UIElementCollection};
    use rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::{
        ContentDialogClosingEventArgs, Primitives::RangeBaseValueChangedEventArgs,
    };
    let _: fn(&ContentDialogClosingEventArgs, bool) -> Result<()> =
        ContentDialogClosingEventArgs::SetCancel;
    let _: fn(&RangeBaseValueChangedEventArgs) -> Result<f64> =
        RangeBaseValueChangedEventArgs::NewValue;
    let _: fn() -> Result<Button> = Button::new;
    let _: fn(&UIElementCollection) -> Result<u32> = UIElementCollection::Size;
}

#[cfg(feature = "UI_Xaml_Controls")]
#[test]
fn public_controls_include_classes_the_host_never_constructs() {
    use rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::TimePicker;
    let _: fn(&TimePicker) -> Result<i32> = TimePicker::MinuteIncrement;
}

#[cfg(feature = "UI_Xaml_Controls_Primitives")]
#[test]
fn public_primitives_retain_range_methods() {
    use rnkit_windows_sdk::Microsoft::UI::Xaml::Controls::Primitives::RangeBase;
    let _: fn(&RangeBase) -> Result<f64> = RangeBase::Minimum;
}

#[cfg(feature = "UI_Xaml_Automation_Peers")]
#[test]
fn public_peers_keep_their_inherited_methods() {
    use rnkit_windows_sdk::Microsoft::UI::Xaml::Automation::Peers::{
        AutomationPeer, ButtonAutomationPeer,
    };
    let _: fn(&ButtonAutomationPeer) -> Result<AutomationPeer> = ButtonAutomationPeer::EventsSource;
}
