//! Wheel, trackpad and finger gestures as the browser gets them: CDP mouse-wheel and touch events
//! at an element's centre (008 US3–US5).

use chromiumoxide::cdp::browser_protocol::emulation::SetTouchEmulationEnabledParams;
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchMouseEventParams, DispatchMouseEventType, DispatchTouchEventParams,
    DispatchTouchEventType, TouchPoint,
};

use chromiumoxide::cdp::browser_protocol::input::DispatchTouchEventReturns;
use chromiumoxide::types::MethodId;
use chromiumoxide::{Command, Method};
use serde::Serialize;

use super::Tab;

/// A touch end, which must send an empty `touchPoints` that the generated type leaves out.
#[derive(Debug, Serialize)]
struct LiftFingers {
    r#type: &'static str,
    #[serde(rename = "touchPoints")]
    touch_points: [u8; 0],
}

impl Default for LiftFingers {
    fn default() -> Self {
        Self {
            r#type: "touchEnd",
            touch_points: [],
        }
    }
}

impl Method for LiftFingers {
    fn identifier(&self) -> MethodId {
        "Input.dispatchTouchEvent".into()
    }
}

impl Command for LiftFingers {
    type Response = DispatchTouchEventReturns;
}

/// Shift, as CDP's modifier bit field has it.
pub const SHIFT: i64 = 8;

impl Tab {
    /// Where `el`'s centre is in the viewport, without scrolling to it.
    pub async fn centre(&self, el: &str) -> (f64, f64) {
        let at = self
            .js(format!(
                "(e => {{ const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }})({el})"
            ))
            .await;
        (at[0].as_f64().unwrap(), at[1].as_f64().unwrap())
    }

    /// Scrolls `el` to the middle, after the page has put its own scroll position back (a frame
    /// after it renders), and waits until that is painted: until then a wheel or a finger lands on
    /// what was at that point before.
    pub async fn bring_to_centre(&self, el: &str) {
        self.js(format!(
            "(async () => {{
                const frames = () => new Promise(done =>
                    requestAnimationFrame(() => requestAnimationFrame(done)));
                await frames();
                {el}.scrollIntoView({{ block: 'center' }});
                await frames();
            }})()"
        ))
        .await;
    }

    /// One wheel step of `dx`, `dy` pixels at `(x, y)`.
    pub async fn wheel(&self, (x, y): (f64, f64), dx: f64, dy: f64, modifiers: i64) {
        let ev = DispatchMouseEventParams::builder()
            .r#type(DispatchMouseEventType::MouseWheel)
            .x(x)
            .y(y)
            .delta_x(dx)
            .delta_y(dy)
            .modifiers(modifiers)
            .build()
            .unwrap();
        self.page.execute(ev).await.expect("wheel");
    }

    /// Lets the page take up to two fingers.
    pub async fn touch_screen(&self) {
        let mut on = SetTouchEmulationEnabledParams::new(true);
        on.max_touch_points = Some(2);
        self.page.execute(on).await.expect("touch emulation");
    }

    /// Fingers moved from `from` to `to` in `steps` moves: down, the moves, then up.
    pub async fn drag_fingers(&self, from: &[(f64, f64)], to: &[(f64, f64)], steps: u32) {
        let at = |i: u32| {
            let t = f64::from(i) / f64::from(steps);
            from.iter()
                .zip(to)
                .enumerate()
                .map(|(id, (a, b))| {
                    TouchPoint::builder()
                        .x(a.0 + (b.0 - a.0) * t)
                        .y(a.1 + (b.1 - a.1) * t)
                        .id(id as f64)
                        .build()
                        .unwrap()
                })
                .collect::<Vec<_>>()
        };
        self.touch(DispatchTouchEventType::TouchStart, at(0)).await;
        for i in 1..=steps {
            self.touch(DispatchTouchEventType::TouchMove, at(i)).await;
            tokio::time::sleep(std::time::Duration::from_millis(16)).await;
        }
        self.page
            .execute(LiftFingers::default())
            .await
            .expect("touch end");
    }

    async fn touch(&self, kind: DispatchTouchEventType, points: Vec<TouchPoint>) {
        let ev = DispatchTouchEventParams {
            r#type: kind,
            touch_points: points,
            modifiers: None,
            timestamp: None,
        };
        self.page.execute(ev).await.expect("touch");
    }
}
