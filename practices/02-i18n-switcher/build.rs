fn main() {
    // `i18n!` embeds the locale files at compile time, but cargo doesn't know that.
    // Without this, editing a .yaml alone would not trigger a rebuild.
    println!("cargo:rerun-if-changed=locales");
}
