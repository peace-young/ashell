use std::time::Duration;

use gpui::{
    App, ClipboardItem, ElementId, IntoElement, Rems, RenderOnce, SharedString, Styled as _,
    Window, prelude::FluentBuilder as _, rems,
};
use gpui_component::{
    IconName, Sizable as _, Size,
    button::{Button, ButtonVariants as _},
};

/// Shared application button size, matching the SFTP panel header controls.
pub(crate) const APP_BUTTON_SIZE: Size = Size::Small;

pub(crate) fn pointer_button(id: impl Into<ElementId>) -> Button {
    Button::new(id).with_size(APP_BUTTON_SIZE).cursor_pointer()
}

/// Keep intentionally compact text readable when a view uses relative sizes.
pub(crate) fn ui_rems(size: f32) -> Rems {
    rems(size.max(0.85))
}

#[derive(IntoElement)]
pub(crate) struct PointerClipboard {
    id: ElementId,
    value: SharedString,
    tooltip: Option<SharedString>,
}

impl PointerClipboard {
    pub(crate) fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: SharedString::default(),
            tooltip: None,
        }
    }

    pub(crate) fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub(crate) fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}

impl RenderOnce for PointerClipboard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ClipboardState::default());
        let copied = state.read(cx).copied;

        pointer_button(self.id)
            .icon(if copied {
                IconName::Check
            } else {
                IconName::Copy
            })
            .ghost()
            .small()
            .when_some(self.tooltip, |this, tooltip| this.tooltip(tooltip))
            .when(!copied, |this| {
                let state = state.clone();
                let value = self.value.clone();
                this.on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                    state.update(cx, |state, cx| {
                        state.copied = true;
                        cx.notify();
                    });

                    let state = state.clone();
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
                        state.update(cx, |state, cx| {
                            state.copied = false;
                            cx.notify();
                        });
                    })
                    .detach();
                })
            })
    }
}

#[derive(Default)]
struct ClipboardState {
    copied: bool,
}
