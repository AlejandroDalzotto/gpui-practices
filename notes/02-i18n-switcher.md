## What I've learned while writing the practice _**i18n-switcher**_

### Vary UI elements

svgs, dropdowns, cards, and how to leave them in a separate file outside `main.rs`.

### Custom fonts

```rs
/// within `run()`.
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
```

As far as I understand, `Cow` is an enum that holds either borrowed or owned data. `add_fonts` takes it so it can accept both. Here we use `Cow::Borrowed` because `include_bytes!` gives a `&'static` reference to bytes embedded in the executable, so we don't need to clone them to call it.

### How to handle different languages using `rust-i18n`

The important parts are setting:

```rs
rust_i18n::i18n!("locales", fallback = "es");
```

below the `use` statements, and settingthe default language in the first line within `main()`:

```rs
rust_i18n::set_locale(DEFAULT_LANG);
```

### Conditional rendering using `when()`

```rs
.when(is_selected, |this| this.font_weight(FontWeight::BOLD))
```

---

Many of the remaining functionalities and complex interactions I couldn't complete were solved by Claude in this iteration. I think I get the main idea of creating apps with GPUI and how the state flow works overall. This is just my second project. I probably will be working without AI on the next one. There's still a lot about Rust that I don't fully understand, but I'm sure I'll get better with time and practice.
