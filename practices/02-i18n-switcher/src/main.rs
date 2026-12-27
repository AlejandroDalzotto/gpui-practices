use std::borrow::Cow;

use gpui::{
    AppContext, Bounds, Context, FontWeight, IntoElement, ParentElement, QuitMode, Render,
    SharedString, Styled, TaskExt, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    prelude::FluentBuilder, px, rgb, size, svg, text, white,
};
use gpui_platform::application;
use rust_i18n::t;

use crate::{
    card::{BoardingPass, Card},
    dropdown::{DropdownButton, DropdownCard},
};

mod card;
mod dropdown;

rust_i18n::i18n!("locales", fallback = "es");

const DEFAULT_LANG: &str = "en";
const AIRLINE: &str = "Aerolínea Benteveo";

struct Root {
    font_family: SharedString,
    is_dropdown_open: bool,
    minutes_to_departure: u32,
    pass: BoardingPass,
}

impl Root {
    fn new() -> Self {
        Self {
            font_family: "Segoe UI".into(),
            is_dropdown_open: false,
            minutes_to_departure: 45,
            pass: BoardingPass {
                passenger: "Lucía".into(),
                flight: "BV 1432".into(),
                origin_code: "EZE".into(),
                destination_code: "MAD".into(),
                boarding_time: "18:20".into(),
                gate: "B12".into(),
                seat: "14A".into(),
            },
        }
    }

    fn select_lang(&mut self, lang: &str, cx: &mut Context<Self>) {
        rust_i18n::set_locale(lang);
        self.is_dropdown_open = false;
        cx.notify();
    }

    fn render_lang_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .child(DropdownButton::new(
                t!("language"),
                cx.listener(|this, _, _, cx| {
                    this.is_dropdown_open = !this.is_dropdown_open;
                    cx.notify();
                }),
            ))
            .when(self.is_dropdown_open, |this| {
                // One language per file in `locales/`, so adding a file adds an option.
                let langs = rust_i18n::available_locales!()
                    .into_iter()
                    .map(SharedString::from)
                    .collect();

                this.child(
                    div()
                        .absolute()
                        .top_full()
                        .right_0()
                        .mt_1()
                        .child(DropdownCard::new(
                            langs,
                            rust_i18n::locale().to_string(),
                            cx.listener(|this, lang: &SharedString, _, cx| {
                                this.select_lang(lang, cx);
                            }),
                            cx.listener(|this, _, _, cx| {
                                this.is_dropdown_open = false;
                                cx.notify();
                            }),
                        )),
                )
            })
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .font_family(self.font_family.clone())
            .size_full()
            .bg(rgb(0x0F4C5C))
            .text_color(white())
            .p(px(32.0))
            .flex()
            .flex_col()
            .items_stretch()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    // The brand name is the same in every language.
                    .children([
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .font_weight(FontWeight::BOLD)
                            .child(
                                svg()
                                    .data(include_bytes!("../assets/icons/airplane.svg"))
                                    .size_6()
                                    .text_color(rgb(0xFF8A66)),
                            )
                            .child(text!(AIRLINE)),
                        div().child(self.render_lang_dropdown(cx)),
                    ]),
            )
            .child(
                div()
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_2xl()
                            .child(t!("greeting", name = self.pass.passenger)),
                    )
                    .child(t!("departure", minutes = self.minutes_to_departure)),
            )
            .child(Card::new(self.pass.clone()))
            .child(div().text_sm().child(t!("notice")))
    }
}

fn main() {
    rust_i18n::set_locale(DEFAULT_LANG);

    application().with_quit_mode(QuitMode::Default).run(|cx| {
        let fonts = vec![
            Cow::Borrowed(
                &include_bytes!("../assets/fonts/segoe-ui-full-preview-pack/segoe-ui/segoe-ui.ttf")
                    [..],
            ),
            Cow::Borrowed(
                &include_bytes!(
                    "../assets/fonts/segoe-ui-full-preview-pack/segoe-ui-bold/segoe-ui-bold.ttf"
                )[..],
            ),
        ];
        cx.text_system()
            .add_fonts(fonts)
            .expect("the bundled fonts should be valid");

        let bounds = Bounds::centered(None, size(px(760.0), px(480.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(AIRLINE.into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Root::new()),
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    /// The `%{name}` placeholders in a message, sorted.
    fn placeholders(message: &str) -> Vec<String> {
        let mut found: Vec<_> = message
            .split("%{")
            .skip(1)
            .filter_map(|rest| rest.split_once('}'))
            .map(|(name, _)| name.to_string())
            .collect();
        found.sort();
        found
    }

    fn messages(locale: &str) -> BTreeMap<String, Vec<String>> {
        crate::_rust_i18n_backend()
            .messages_for_locale(locale)
            .expect("the locale should exist")
            .into_iter()
            .map(|(key, message)| (key.into_owned(), placeholders(&message)))
            .collect()
    }

    /// A missing key silently falls back to Spanish at runtime, so catch it here.
    #[test]
    fn locales_have_the_same_keys_and_placeholders() {
        let expected = messages("es");
        assert!(expected.contains_key("greeting"));

        for locale in rust_i18n::available_locales!() {
            assert_eq!(messages(&locale), expected, "`{locale}` differs from `es`");
        }
    }
}
