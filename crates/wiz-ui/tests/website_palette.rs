//! Workspace integration check for the shared websites and the DesignWiz package.

use egui::Color32;
use wiz_ui::Product;

fn assert_token(css: &str, name: &str, color: Color32) {
    let token = format!(
        "--wiz-chrome-{name}: #{:02x}{:02x}{:02x};",
        color.r(),
        color.g(),
        color.b()
    );
    assert!(css.contains(&token), "missing {token}");
}

fn check_stylesheet(css: &str) {
    for product in Product::ALL {
        let selector = format!(".wiz-chrome[data-wiz-product=\"{}\"] {{", product.key());
        let block = css
            .split_once(&selector)
            .unwrap_or_else(|| panic!("{} missing from stylesheet", product.key()))
            .1
            .split_once('}')
            .unwrap()
            .0;
        let palette = product.palette();
        assert_token(block, "bg", palette.bg);
        assert_token(block, "raised", palette.panel);
        assert_token(block, "line", palette.line);
        assert_token(block, "muted", palette.muted);
        assert_token(block, "accent", palette.accent);
        assert_token(css, "text", palette.text);
        assert_token(css, "ink", palette.ink);
    }
}

#[test]
fn palettes_match_the_website_stylesheet() {
    check_stylesheet(include_str!("../../../presentation/wiz-shell.css"));
}

#[test]
fn palettes_match_the_designwiz_package() {
    check_stylesheet(include_str!(
        "../../../presentation/designwiz/designwiz.css"
    ));
}
