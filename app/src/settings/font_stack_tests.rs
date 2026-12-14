use super::*;

#[test]
fn monospace_candidates_match_vscode_defaults() {
    assert_eq!(
        monospace_candidates(Os::Mac),
        ["Menlo", "Monaco", "Courier New", "monospace"]
    );
    assert_eq!(
        monospace_candidates(Os::Windows),
        ["Consolas", "Courier New", "monospace"]
    );
    assert_eq!(
        monospace_candidates(Os::Linux),
        ["Droid Sans Mono", "monospace"]
    );
}

#[test]
fn ui_candidates_match_vscode_defaults() {
    assert_eq!(
        ui_candidates(Os::Mac),
        ["-apple-system", "SF Pro Text", "Helvetica Neue"]
    );
    assert_eq!(ui_candidates(Os::Windows), ["Segoe UI"]);
    assert_eq!(
        ui_candidates(Os::Linux),
        ["system-ui", "Ubuntu", "Droid Sans", "sans-serif"]
    );
}

#[test]
fn pick_first_available_skips_missing_fonts() {
    let candidates = ["Consolas", "Courier New", "monospace"];
    assert_eq!(
        pick_first_available(&candidates, |name| name != "Consolas"),
        Some("Courier New")
    );
    assert_eq!(
        pick_first_available(&candidates, |_| true),
        Some("Consolas")
    );
    assert_eq!(pick_first_available(&candidates, |_| false), None);
}

#[test]
fn default_monospace_name_is_first_candidate() {
    assert_eq!(
        default_monospace_font_name(),
        monospace_candidates(Os::current())[0]
    );
}
