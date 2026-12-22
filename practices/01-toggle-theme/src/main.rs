use std::fmt::Display;

use gpui::{
    AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, QuitMode, Render,
    Rgba, StatefulInteractiveElement, Styled, TaskExt, Window, WindowOptions, div, px, rgb, size,
    white,
};
use gpui_platform::application;

fn bg_theme(theme: &Theme) -> Rgba {
    match theme {
        Theme::DARK => rgb(0x0a0a0a),
        Theme::LIGHT => rgb(0xffffff),
    }
}

#[derive(PartialEq)]
enum Theme {
    DARK,
    LIGHT,
}

impl Display for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LIGHT => write!(f, "light"),
            Self::DARK => write!(f, "dark"),
        }
    }
}

struct Root {
    theme: Theme,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(bg_theme(&self.theme))
            .text_center()
            .text_xl()
            .text_color(rgb(if self.theme == Theme::LIGHT {
                0x0a0a0a
            } else {
                0xffffff
            }))
            .child(format!("current theme: {}", self.theme))
            .child(
                div()
                    .id("toggle-button")
                    .py_1()
                    .px_3()
                    .text_center()
                    .w_full()
                    .max_w_2_4()
                    .rounded(px(8.0))
                    .cursor_pointer()
                    .bg(rgb(0xfb872b))
                    .text_color(white())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.theme = if this.theme == Theme::LIGHT {
                            Theme::DARK
                        } else {
                            Theme::LIGHT
                        };
                        cx.notify();
                    }))
                    .child("toggle"),
            )
    }
}

fn main() {
    application().with_quit_mode(QuitMode::Default).run(|cx| {
        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);

        cx.open_window(
            WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| Root {
                    theme: Theme::LIGHT,
                })
            },
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
