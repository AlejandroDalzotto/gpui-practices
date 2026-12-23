## What I've learned while writing the practice _**toggle-theme**_

### How a gpui app starts

Every gpui app apparently starts by the `application()` function imported from gpui_platform. It selects the implementation for the operating system (on Windows, Win32) and creates the GPUI application on top of it. `run()` starts the event loop and gives an App context to the startup closure. In this initial closure, the examples usually define the window's options such as dimensions, the titlebar, bounds, and a large etc.

### How to style the UI

gpui chaining methods are pretty similar, if not the same, as the tailwind utility classes. Here, everything begins with a `div()`; whether it will result in a button, textarea, or a card element is up to the developer.

### How to manage basic states

My first attempt of writing a state was like this:

```rs

/// The `theme` state lives in the root Element.
struct Root {
  theme: Theme,
}

/// Element with the `on_click` handler.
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
```

### How to compose an app by separate tiny pieces into reusable components

Before:

```rs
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
```

The old Root view hold the main UI and the toggle button ([cb31276](https://github.com/AlejandroDalzotto/gpui-practices/commit/cb312763c6df064a694458b469bc51794259ac2d)).

After:

```rs
impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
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
            .child(ToggleThemeButton::new(cx.listener(|this, _, _, cx| {
                this.theme = if this.theme == Theme::LIGHT {
                    Theme::DARK
                } else {
                    Theme::LIGHT
                };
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
```

Now the `ToggleThemeButton` is a reusable component by implementing the trait `RenderOnce` and `#[derive(IntoElement)]` in the struct declaration. Here, the button receives the `on_click` handler as a value in the struct through the implemented `new()` function ([bc9ff00](https://github.com/AlejandroDalzotto/gpui-practices/commit/bc9ff00f5b8524822f452620d129d7170667791b)).

#### Why it works

- `cx.listener` gives the click handler access to the view (`this`), so it can change its state.
- `cx.notify()` tells GPUI the view changed and must be rendered again. Without it, the state changes but the UI may not update.
- `Render` is for views: entities that keep state between renders.
- `RenderOnce` is for components: built from plain data, rendered, and dropped.
