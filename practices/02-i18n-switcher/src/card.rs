use gpui::{
    App, Div, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px, rgb, white,
};
use rust_i18n::t;

const INK: u32 = 0x12303A;
const MUTED: u32 = 0x5B737B;
const ACCENT: u32 = 0xfb872b;

/// Data that is the same in every language. Anything that has to be translated
/// lives in `locales/` and is looked up while rendering.
#[derive(Clone)]
pub struct BoardingPass {
    pub passenger: SharedString,
    pub flight: SharedString,
    pub origin_code: SharedString,
    pub destination_code: SharedString,
    pub boarding_time: SharedString,
    pub gate: SharedString,
    pub seat: SharedString,
}

#[derive(IntoElement)]
pub struct Card {
    pass: BoardingPass,
}

impl Card {
    pub fn new(pass: BoardingPass) -> Self {
        Self { pass }
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let pass = self.pass;

        div()
            .flex()
            .flex_col()
            .rounded_lg()
            .bg(white())
            .text_color(rgb(INK))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .px_6()
                    .py_2()
                    // The parent's rounded corners do not clip its children.
                    .rounded_t_lg()
                    .bg(rgb(ACCENT))
                    .font_weight(FontWeight::BOLD)
                    .child(t!("ticket.title"))
                    .child(t!("ticket.class")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_6()
                    .px_6()
                    .py_4()
                    .child(airport(pass.origin_code, t!("ticket.origin")))
                    .child(
                        div()
                            .flex_1()
                            .border_t_2()
                            .border_dashed()
                            .border_color(rgb(ACCENT)),
                    )
                    .child(airport(pass.destination_code, t!("ticket.destination")).text_right()),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap_4()
                    .mx_6()
                    .py_4()
                    .border_t_1()
                    .border_color(rgb(0xD5DEE1))
                    .child(field(t!("ticket.passenger"), pass.passenger))
                    .child(field(t!("ticket.flight"), pass.flight))
                    .child(field(t!("ticket.date"), t!("ticket.date_value")))
                    .child(field(t!("ticket.boarding"), pass.boarding_time))
                    .child(field(t!("ticket.gate"), pass.gate))
                    .child(field(t!("ticket.seat"), pass.seat)),
            )
    }
}

fn airport(code: SharedString, city: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .text_size(px(36.0))
                .line_height(px(40.0))
                .font_weight(FontWeight::BOLD)
                .child(code),
        )
        .child(div().text_sm().text_color(rgb(MUTED)).child(city.into()))
}

fn field(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_col()
        .child(div().text_xs().text_color(rgb(MUTED)).child(label.into()))
        .child(div().font_weight(FontWeight::BOLD).child(value.into()))
}
