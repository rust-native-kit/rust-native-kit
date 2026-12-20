//! WinUI timelines own each animated channel. Layout translation remains
//! separate from the centered RenderTransform used for visual adjustments.
use rnkit_renderer::{Animation, Curve, Motion, MotionProbe, MotionProperty as P, MotionReader};
use rnkit_windows_sdk::{
    Microsoft::UI::Xaml::{
        DependencyObject, Duration, DurationType, FrameworkElement,
        Media::{
            Animation::{
                BackEase, CubicEase, DiscreteDoubleKeyFrame, DoubleAnimation,
                DoubleAnimationUsingKeyFrames, EasingDoubleKeyFrame, EasingFunctionBase,
                EasingMode, FillBehavior, KeyTime, Storyboard,
            },
            CompositeTransform,
        },
    },
    Windows::Foundation::Point,
};
use windows_core::{HSTRING, Interface, Result};
use windows_time::TimeSpan;

#[derive(Default)]
pub(super) struct Surface {
    transform: Option<CompositeTransform>,
    stories: Vec<(P, Storyboard)>,
    readers: Vec<MotionReader>,
}

fn time(ms: u32) -> TimeSpan {
    TimeSpan {
        duration: i64::from(ms) * 10_000,
    }
}
pub(super) fn add(
    story: &Storyboard,
    object: &DependencyObject,
    key: &str,
    start: f64,
    end: f64,
    rule: Animation,
) -> Result<()> {
    if rule.curve() == Curve::Bezier {
        use rnkit_windows_sdk::Microsoft::UI::Xaml::Media::Animation::LinearDoubleKeyFrame;
        // WinUI KeySpline restricts the y coordinates. Sample once when creating
        // the native storyboard to support overshoot without a timer in Rust.
        let tween = DoubleAnimationUsingKeyFrames::new()?;
        tween.SetFillBehavior(FillBehavior::Stop)?;
        let frames = tween.KeyFrames()?;
        let steps = rule.duration().div_ceil(8).clamp(1, 240);
        let frame = |at: u32, value: f64| -> Result<()> {
            let f = LinearDoubleKeyFrame::new()?;
            f.SetKeyTime(KeyTime { TimeSpan: time(at) })?;
            f.SetValue2(value)?;
            frames.Append(&f)
        };
        if rule.delay() > 0 {
            frame(0, start)?;
        }
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            frame(
                rule.delay()
                    .saturating_add((rule.duration() as f32 * t).round() as u32),
                start + (end - start) * f64::from(rule.sample(t)),
            )?;
        }
        Storyboard::SetTarget(&tween, object)?;
        Storyboard::SetTargetProperty(&tween, &HSTRING::from(key))?;
        return story.Children()?.Append(&tween);
    }
    let easing: Option<EasingFunctionBase> = match rule.curve() {
        Curve::Linear => None,
        Curve::Spring => {
            let ease = BackEase::new()?;
            ease.SetAmplitude(0.5)?;
            ease.SetEasingMode(EasingMode::EaseOut)?;
            Some(ease.cast()?)
        }
        curve => {
            let ease = CubicEase::new()?;
            ease.SetEasingMode(match curve {
                Curve::EaseIn => EasingMode::EaseIn,
                Curve::EaseOut => EasingMode::EaseOut,
                _ => EasingMode::EaseInOut,
            })?;
            Some(ease.cast()?)
        }
    };
    if rule.delay() > 0 {
        // BeginTime on a tween exposes the already updated base value during
        // the delay. Hold the sampled start in the timeline from time zero.
        let tween = DoubleAnimationUsingKeyFrames::new()?;
        tween.SetFillBehavior(FillBehavior::Stop)?;
        let frames = tween.KeyFrames()?;
        for ms in [0, rule.delay()] {
            let frame = DiscreteDoubleKeyFrame::new()?;
            frame.SetKeyTime(KeyTime { TimeSpan: time(ms) })?;
            frame.SetValue2(start)?;
            frames.Append(&frame)?;
        }
        let last = EasingDoubleKeyFrame::new()?;
        last.SetKeyTime(KeyTime {
            TimeSpan: time(rule.delay().saturating_add(rule.duration())),
        })?;
        last.SetValue2(end)?;
        if let Some(easing) = easing.as_ref() {
            last.SetEasingFunction(easing)?;
        }
        frames.Append(&last)?;
        Storyboard::SetTarget(&tween, object)?;
        Storyboard::SetTargetProperty(&tween, &HSTRING::from(key))?;
        return story.Children()?.Append(&tween);
    }
    let tween = DoubleAnimation::new()?;
    tween.SetFrom(Some(start))?;
    tween.SetTo(Some(end))?;
    tween.SetDuration(Duration {
        Type: DurationType::TimeSpan,
        TimeSpan: time(rule.duration()),
    })?;
    tween.SetFillBehavior(FillBehavior::Stop)?;
    if let Some(easing) = easing.as_ref() {
        tween.SetEasingFunction(easing)?;
    }
    Storyboard::SetTarget(&tween, object)?;
    Storyboard::SetTargetProperty(&tween, &HSTRING::from(key))?;
    story.Children()?.Append(&tween)
}
impl Surface {
    pub fn bind(&mut self, view: &FrameworkElement, probe: MotionProbe) {
        let view = view.clone();
        let transform = self.transform.clone();
        self.readers.push(probe.attach(move || {
            let value = match probe.property {
                P::Opacity => view.Opacity(),
                P::Scale => transform.as_ref()?.ScaleX(),
                P::OffsetX => transform.as_ref()?.TranslateX(),
                P::OffsetY => transform.as_ref()?.TranslateY(),
                P::Rotation => transform.as_ref()?.Rotation(),
            };
            value.ok().map(|x| x as f32)
        }));
    }

    pub fn apply(&mut self, view: &FrameworkElement, m: Motion) -> Result<()> {
        let p = m.property;
        if p != P::Opacity && self.transform.is_none() {
            let t = CompositeTransform::new()?;
            view.SetRenderTransformOrigin(Point { X: 0.5, Y: 0.5 })?;
            view.SetRenderTransform(&t)?;
            self.transform = Some(t);
        }
        // Read the displayed value before stopping only this channel's timeline.
        let start = match p {
            P::Opacity => view.Opacity()?,
            P::Scale => self.transform.as_ref().unwrap().ScaleX()?,
            P::Rotation => self.transform.as_ref().unwrap().Rotation()?,
            P::OffsetX => self.transform.as_ref().unwrap().TranslateX()?,
            P::OffsetY => self.transform.as_ref().unwrap().TranslateY()?,
        };
        if let Some(i) = self.stories.iter().position(|(property, _)| *property == p) {
            self.stories.swap_remove(i).1.Stop()?;
        }
        let target = f64::from(m.target);
        let keys: &[&str] = match p {
            P::Opacity => {
                view.SetOpacity(target)?;
                &["Opacity"]
            }
            P::Scale => {
                let t = self.transform.as_ref().unwrap();
                t.SetScaleX(target)?;
                t.SetScaleY(target)?;
                &["ScaleX", "ScaleY"]
            }
            P::Rotation => {
                self.transform.as_ref().unwrap().SetRotation(target)?;
                &["Rotation"]
            }
            P::OffsetX => {
                self.transform.as_ref().unwrap().SetTranslateX(target)?;
                &["TranslateX"]
            }
            P::OffsetY => {
                self.transform.as_ref().unwrap().SetTranslateY(target)?;
                &["TranslateY"]
            }
        };
        if m.animation.is_instant() || start == target {
            return Ok(());
        }
        let object = if p == P::Opacity {
            view.cast::<DependencyObject>()?
        } else {
            self.transform
                .as_ref()
                .unwrap()
                .cast::<DependencyObject>()?
        };
        let story = Storyboard::new()?;
        for name in keys {
            add(&story, &object, name, start, target, m.animation)?;
        }
        story.Begin()?;
        self.stories.push((p, story));
        Ok(())
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        for (_, s) in self.stories.drain(..) {
            let _ = s.Stop();
        }
    }
}
