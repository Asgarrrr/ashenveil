use super::*;

const LOCK: &str = "[[package]]\nname = \"wasm-bindgen-macro\"\nversion = \"0.2.131\"\n\n\
                        [[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.130\"\n";

#[test]
fn locked_version_is_the_one_of_the_named_package() {
    assert_eq!(locked_version(LOCK, "wasm-bindgen"), Some("0.2.130"));
    assert_eq!(locked_version(LOCK, "wasm-bindgen-shared"), None);
}

#[test]
fn cli_of_the_locked_version_is_accepted() {
    require_pinned_cli("0.2.130", "wasm-bindgen 0.2.130\n").unwrap();
}

#[test]
fn cli_of_another_version_is_refused_with_its_install_command() {
    let error = require_pinned_cli("0.2.130", "wasm-bindgen 0.2.131\n").unwrap_err();
    assert!(
        error.contains("cargo install --locked wasm-bindgen-cli --version 0.2.130"),
        "{error}"
    );
}

#[test]
fn missing_cli_is_refused() {
    assert!(require_pinned_cli("0.2.130", "").is_err());
}
