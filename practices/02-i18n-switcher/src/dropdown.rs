use std::rc::Rc;

use gpui::{
    Anchor, App, ClickEvent, FontWeight, InteractiveElement, IntoElement, MouseDownEvent,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, anchored,
    deferred, div, prelude::FluentBuilder, px, rgb, svg, white,
};
use rust_i18n::t;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type DismissHandler = Box<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;
// `Rc` instead of `Box` because every option in the list needs its own copy.
type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct DropdownButton {
    label: SharedString,
    on_click: ClickHandler,
}

impl DropdownButton {
    pub fn new(
        label: impl Into<SharedString>,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for DropdownButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id("dropdown")
            .py_1()
            .px_3()
            .rounded(px(8.0))
            .cursor_pointer()
            .bg(rgb(0xfb872b))
            .text_color(rgb(0x12303A))
            .hover(|style| style.bg(rgb(0xfc9d52)))
            .on_click(self.on_click)
            .flex()
            .items_center()
            .gap_x_2()
            .child(
                svg()
                    .data(include_bytes!("../assets/icons/translate.svg"))
                    .size_6()
                    .text_color(rgb(0x12303A)),
            )
            .child(self.label)
    }
}

/// The floating list of languages. It is anchored by its top right corner to
/// wherever its parent places it.
#[derive(IntoElement)]
pub struct DropdownCard {
    langs: Vec<SharedString>,
    selected: SharedString,
    on_select: SelectHandler,
    on_dismiss: DismissHandler,
}

impl DropdownCard {
    pub fn new(
        langs: Vec<SharedString>,
        selected: impl Into<SharedString>,
        on_select: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
        on_dismiss: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            langs,
            selected: selected.into(),
            on_select: Rc::new(on_select),
            on_dismiss: Box::new(on_dismiss),
        }
    }
}

impl RenderOnce for DropdownCard {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            langs,
            selected,
            on_select,
            on_dismiss,
        } = self;

        let options = langs.into_iter().map(move |lang| {
            let is_selected = lang == selected;
            let on_select = on_select.clone();

            div()
                .id(lang.clone())
                .px_3()
                .py_1()
                .rounded_md()
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0xE8EEF0)))
                .when(is_selected, |this| this.font_weight(FontWeight::BOLD))
                // Each language is listed by its own name, whatever the current locale is.
                .child(t!("language", locale = &lang))
                .on_click(move |_, window, cx| on_select(&lang, window, cx))
        });

        // `deferred` paints the list after everything else, so it floats above the card.
        deferred(
            anchored()
                .anchor(Anchor::TopRight)
                .snap_to_window_with_margin(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .p_1()
                        .min_w(px(140.0))
                        .rounded_lg()
                        .shadow_lg()
                        .bg(white())
                        .text_color(rgb(0x12303A))
                        .occlude()
                        .on_mouse_down_out(move |event, window, cx| {
                            on_dismiss(event, window, cx);
                            // Otherwise pressing the dropdown button would close the list
                            // here and then open it again with its own click.
                            cx.stop_propagation();
                        })
                        .children(options),
                ),
        )
    }
}
