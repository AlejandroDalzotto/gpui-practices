use std::fmt::Display;

use gpui::{
    App, AppContext, Bounds, ClickEvent, Context, InteractiveElement, IntoElement, ParentElement,
    QuitMode, Render, RenderOnce, Rgba, StatefulInteractiveElement, Styled, TaskExt, Window,
    WindowOptions, div, px, rgb, size, white,
};
use gpui_platform::application;

#[derive(Clone, Copy)]
enum Theme {
    Dark,
    Light,
}

impl Theme {
    fn toggled(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    fn background(self) -> Rgba {
        match self {
            Self::Dark => rgb(0x0a0a0a),
            Self::Light => rgb(0xffffff),
        }
    }

    fn foreground(self) -> Rgba {
        match self {
            Self::Dark => rgb(0xffffff),
            Self::Light => rgb(0x0a0a0a),
        }
    }
}

impl Display for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Light => write!(f, "light"),
            Self::Dark => write!(f, "dark"),
        }
    }
}

struct Root {
    theme: Theme,
}

impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(self.theme.background())
            .text_center()
            .text_xl()
            .text_color(self.theme.foreground())
            .child(format!("current theme: {}", self.theme))
            .child(ToggleThemeButton::new(cx.listener(|this, _, _, cx| {
                this.theme = this.theme.toggled();
                cx.notify();
            })))
    }
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
struct ToggleThemeButton {
    on_click: ClickHandler,
}

impl ToggleThemeButton {
    fn new(on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self {
            on_click: Box::new(on_click),
        }
    }
}

impl RenderOnce for ToggleThemeButton {
    fn render(self, _window: &mut Window, _cx: &mut gpui::App) -> impl IntoElement {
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
            .on_click(self.on_click)
            .child("toggle")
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
                    theme: Theme::Light,
                })
            },
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
