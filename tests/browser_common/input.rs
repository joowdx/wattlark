//! Typing and clicking as a person does: real key and mouse events through CDP, aimed at an
//! element given as a JS expression (`q` and `button` build the common ones).

use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
    InsertTextParams, MouseButton,
};

use super::{Tab, WAIT};

/// The first element matching `selector`, as a JS expression.
pub fn q(selector: &str) -> String {
    format!("document.querySelector({selector:?})")
}

/// The button in `scope` whose text or accessible label is `label`.
pub fn button(scope: &str, label: &str) -> String {
    format!(
        "[...document.querySelectorAll({:?})].find(b => b.textContent.trim() === {label:?} || b.getAttribute('aria-label') === {label:?})",
        format!("{scope} button")
    )
}

impl Tab {
    async fn press(&self, key: &str, vk: i64, text: Option<&str>, shift: bool) {
        for kind in [DispatchKeyEventType::KeyDown, DispatchKeyEventType::KeyUp] {
            let mut ev = DispatchKeyEventParams::builder()
                .r#type(kind.clone())
                .key(key)
                .code(key)
                .windows_virtual_key_code(vk)
                .native_virtual_key_code(vk)
                .modifiers(if shift { 8 } else { 0 });
            if let (DispatchKeyEventType::KeyDown, Some(t)) = (kind, text) {
                ev = ev.text(t);
            }
            self.page.execute(ev.build().unwrap()).await.expect("key");
        }
    }

    pub async fn enter(&self) {
        self.press("Enter", 13, Some("\r"), false).await;
    }

    pub async fn escape(&self) {
        self.press("Escape", 27, None, false).await;
    }

    pub async fn tab_on(&self) {
        self.press("Tab", 9, None, false).await;
    }

    pub async fn arrow_right(&self) {
        self.press("ArrowRight", 39, None, false).await;
    }

    pub async fn arrow_down(&self) {
        self.press("ArrowDown", 40, None, false).await;
    }

    pub async fn plus(&self) {
        self.press("+", 187, Some("+"), false).await;
    }

    pub async fn space(&self) {
        self.press(" ", 32, Some(" "), false).await;
    }

    /// Types into whatever has the focus.
    pub async fn type_keys(&self, text: &str) {
        self.page
            .execute(InsertTextParams::new(text))
            .await
            .expect("type");
    }

    /// Tabs (Shift+Tabs when `el` comes earlier) until `el` has the focus.
    pub async fn tab_to(&self, el: &str) {
        self.must(format!("({el}) != null"), "nothing to tab to")
            .await;
        let at = format!("document.activeElement === ({el})");
        let behind = format!(
            "Boolean(document.activeElement && (({el}).compareDocumentPosition(document.activeElement) & Node.DOCUMENT_POSITION_FOLLOWING))"
        );
        for _ in 0..80 {
            if self.js(&at).await == true {
                return;
            }
            let back = self.js(&behind).await == true;
            self.press("Tab", 9, None, back).await;
        }
        let focus = self
            .js("document.activeElement?.outerHTML.slice(0, 200)")
            .await;
        panic!("could not Tab to {el}; at {focus}");
    }

    /// Focuses the field, selects what is in it and types `text` over it.
    pub async fn fill(&self, selector: &str, text: &str) {
        let el = q(selector);
        self.must(format!("{el} !== null"), "no field").await;
        self.js(format!("(e => {{ e.focus(); e.select(); }})({el})"))
            .await;
        self.type_keys(text).await;
    }

    /// Leaves the field empty.
    pub async fn clear(&self, selector: &str) {
        self.fill(selector, "x").await;
        self.press("Backspace", 8, None, false).await;
        self.must(format!("{}.value === ''", q(selector)), "not empty")
            .await;
    }

    /// Chooses a file in the file input `el`, as the person does in the window of the system.
    pub async fn choose_file(&self, el: &str, name: &str, mime: &str, bytes: &[u8]) {
        self.js(format!(
            "(() => {{ const files = new DataTransfer();
               files.items.add(new File([new Uint8Array({})], {name:?}, {{ type: {mime:?} }}));
               {el}.files = files.files;
               {el}.dispatchEvent(new Event('change', {{ bubbles: true }})); }})()",
            serde_json::json!(bytes)
        ))
        .await;
    }

    pub async fn click(&self, el: &str) {
        self.clicks(el, 1).await;
    }

    /// Two clicks at the speed of a double-click.
    pub async fn double_click(&self, el: &str) {
        self.clicks(el, 2).await;
    }

    async fn clicks(&self, el: &str, times: i64) {
        // A dialog or list still sliding in, or one still closing over the page, would take the
        // click elsewhere.
        let ready = format!(
            "(e => e != null && getComputedStyle(e).pointerEvents !== 'none'
               && !document.getAnimations().some(a => a.playState === 'running' && a.effect?.target?.contains?.(e)))({el})"
        );
        if self.wait_for(ready, WAIT).await.is_none() {
            panic!("nothing to click: {el}");
        }
        self.bring_to_centre(el).await;
        self.press_at(self.centre(el).await, times).await;
    }

    /// Moves the mouse over `el`, without a click.
    pub async fn point_at(&self, el: &str) {
        self.bring_to_centre(el).await;
        let (x, y) = self.centre(el).await;
        let ev = DispatchMouseEventParams::builder()
            .r#type(DispatchMouseEventType::MouseMoved)
            .x(x)
            .y(y)
            .build()
            .unwrap();
        self.page.execute(ev).await.expect("mouse");
        self.must(format!("{el}.matches(':hover')"), "the mouse is not on it")
            .await;
    }

    /// Presses the mouse at this point of the window, whatever is there.
    pub(super) async fn press_at(&self, (x, y): (f64, f64), times: i64) {
        for count in 1..=times {
            for kind in [
                DispatchMouseEventType::MousePressed,
                DispatchMouseEventType::MouseReleased,
            ] {
                let ev = DispatchMouseEventParams::builder()
                    .r#type(kind)
                    .x(x)
                    .y(y)
                    .button(MouseButton::Left)
                    .click_count(count)
                    .build()
                    .unwrap();
                self.page.execute(ev).await.expect("mouse");
            }
        }
    }

    /// Opens the select `#id` and clicks the option whose text holds `label`.
    pub async fn choose(&self, id: &str, label: &str) {
        self.click(&q(&format!("#{id}"))).await;
        let option = format!(
            "[...document.querySelectorAll('[role=option]')].find(o => o.textContent.includes({label:?}))"
        );
        self.click(&option).await;
        let shown = format!("document.getElementById({id:?}).textContent.includes({label:?})");
        self.must(shown, &format!("{label} not chosen in #{id}"))
            .await;
        // The list gives the focus back when it is gone, after its closing movement.
        self.must(
            "document.querySelector('[role=listbox]') === null",
            "the list stays",
        )
        .await;
    }

    /// Holds every write request for `ms` and lists it in `window.__writes`, as on a slow shop
    /// network.
    pub async fn hold_writes(&self, ms: u64) {
        self.js(format!(
            "(() => {{
              window.__writes = [];
              const open = XMLHttpRequest.prototype.open, send = XMLHttpRequest.prototype.send;
              XMLHttpRequest.prototype.open = function (method, url) {{
                this.__write = method.toUpperCase() !== 'GET' ? method.toUpperCase() + ' ' + new URL(url, location.href).pathname : null;
                return open.apply(this, arguments);
              }};
              XMLHttpRequest.prototype.send = function () {{
                if (!this.__write) return send.apply(this, arguments);
                window.__writes.push(this.__write);
                const args = arguments;
                setTimeout(() => send.apply(this, args), {ms});
              }};
            }})()"
        ))
        .await;
    }
}
