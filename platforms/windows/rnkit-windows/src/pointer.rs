//! Pointer sampling is shared by ordinary groups and vector surfaces.
use crate::Local;
use rnkit_platform::{
    GestureTimer, PointerBatch, PointerEvent, PointerKind as Kind, PointerPhase as Phase,
};
use rnkit_windows_sdk::Microsoft::UI::{
    Input::{PointerDeviceType, PointerPoint},
    Xaml::{
        Controls::{Panel, SwapChainPanel},
        DispatcherTimer, FrameworkElement,
        Input::{ManipulationModes, PointerRoutedEventArgs},
        Media::SolidColorBrush,
    },
};
use rnkit_windows_sdk::Windows::UI::Color;
use std::rc::Rc;
use windows_core::{EventRevoker, Interface, Result};

pub(super) type Input = Rc<dyn Fn(u64, PointerBatch)>;

fn sample(point: &PointerPoint, mut phase: Phase) -> Result<PointerEvent> {
    let xy = point.Position()?;
    let props = point.Properties()?;
    let kind = match point.PointerDeviceType()? {
        PointerDeviceType::Pen if props.IsEraser()? => Kind::Eraser,
        PointerDeviceType::Pen => Kind::Pen,
        PointerDeviceType::Mouse | PointerDeviceType::Touchpad => Kind::Mouse,
        PointerDeviceType::Touch => Kind::Touch,
        _ => Kind::Unknown,
    };
    let in_contact = point.IsInContact()?;
    let buttons = u32::from(props.IsLeftButtonPressed()?)
        | (u32::from(props.IsRightButtonPressed()?) << 1)
        | (u32::from(props.IsMiddleButtonPressed()?) << 2);
    if phase == Phase::Move && !in_contact && buttons == 0 {
        phase = Phase::Hover;
    }
    let mut e = PointerEvent::new(
        point.PointerId()?.into(),
        kind,
        phase,
        xy.X,
        xy.Y,
        point.Timestamp()? as f64 / 1000.,
    )
    .with_buttons(if in_contact && buttons == 0 {
        1
    } else {
        buttons
    });
    if matches!(kind, Kind::Pen | Kind::Eraser) {
        e = e
            .with_pressure(props.Pressure()?)
            .with_tilt(props.XTilt()?, props.YTilt()?);
    }
    Ok(e)
}
fn deliver(
    surface: &FrameworkElement,
    args: &PointerRoutedEventArgs,
    phase: Phase,
    id: u64,
    send: &Input,
    capture: bool,
) -> Result<()> {
    if phase == Phase::Down {
        let _ = surface.CapturePointer(&args.Pointer()?);
    }
    if phase == Phase::Move {
        let points = args.GetIntermediatePoints(surface)?;
        let n = points.Size()?;
        if n > 1 {
            let mut out = Vec::with_capacity(n as usize);
            for i in (0..n).rev() {
                out.push(sample(&points.GetAt(i)?, phase)?);
            }
            // Some pointing devices return chronological rather than newest first.
            if out.first().unwrap().timestamp_ms > out.last().unwrap().timestamp_ms {
                out.reverse()
            }
            send(id, out.into());
            return Ok(());
        }
    }
    let current = sample(&args.GetCurrentPoint(surface)?, phase)?;
    if capture && matches!(phase, Phase::Down | Phase::Up) {
        args.SetHandled(true)?;
    }
    send(id, current.into());
    Ok(())
}

pub(super) fn bind(
    surface: &FrameworkElement,
    id: u64,
    send: &Input,
    capture: bool,
) -> Result<Vec<EventRevoker>> {
    // Empty layout panels need a transparent brush to receive hits.
    // SwapChainPanel already has a composition surface and WinUI rejects
    // setting its Background, including a fully transparent brush.
    if let Ok(panel) = surface.cast::<Panel>()
        && surface.cast::<SwapChainPanel>().is_err()
        && panel.Background().is_err()
    {
        panel.SetBackground(&SolidColorBrush::CreateInstanceWithColor(Color {
            A: 0,
            R: 0,
            G: 0,
            B: 0,
        })?)?;
    }
    if capture {
        surface.SetManipulationMode(ManipulationModes::None)?
    }
    let mut events = Vec::with_capacity(5);
    macro_rules! bind {
        ($api:ident,$phase:ident) => {
            let handler = Local::new(send.clone());
            events.push(surface.$api(move |sender, args| {
                if let Some(send) = handler.try_get()
                    && let Some(sender) = sender.as_ref()
                    && let Ok(surface) = sender.cast::<FrameworkElement>()
                    && let Some(args) = args.as_ref()
                {
                    let _ = deliver(&surface, args, Phase::$phase, id, &send, capture);
                }
            })?);
        };
    }
    bind!(PointerPressed, Down);
    bind!(PointerMoved, Move);
    bind!(PointerReleased, Up);
    bind!(PointerCanceled, Cancel);
    bind!(PointerCaptureLost, Cancel);

    Ok(events)
}

pub(super) struct Timer {
    clock: DispatcherTimer,
    _ticket: EventRevoker,
}
impl Timer {
    pub fn schedule(id: u64, send: &Input, timer: GestureTimer) -> Result<Self> {
        let send = send.clone();
        Self::once(timer.after_ms, move || {
            send(id, PointerBatch::Timer(timer.token))
        })
    }
    pub fn once(ms: u32, tick: impl Fn() + 'static) -> Result<Self> {
        let clock = DispatcherTimer::new()?;
        let mut duration = clock.Interval()?;
        duration.duration = i64::from(ms) * 10_000;
        clock.SetInterval(duration)?;
        let handler = Local::new(tick);
        let ticket = clock.Tick(move |sender, _| {
            if let Some(clock) = sender
                .as_ref()
                .and_then(|o| o.cast::<DispatcherTimer>().ok())
            {
                let _ = clock.Stop();
            }
            if let Some(tick) = handler.try_get() {
                tick()
            }
        })?;
        clock.Start()?;
        Ok(Self {
            clock,
            _ticket: ticket,
        })
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        let _ = self.clock.Stop();
    }
}
