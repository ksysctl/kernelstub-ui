//! Checks that the desktop entry, metainfo and icon agree on the app ID.

const ID: &str = "io.github.ksysctl.KernelstubUi";

#[test]
fn desktop_entry_matches_the_id_and_runs_as_the_user() {
    let desktop = include_str!("../resources/io.github.ksysctl.KernelstubUi.desktop");
    assert!(desktop.lines().any(|l| l == format!("Icon={ID}")));
    assert!(desktop.lines().any(|l| l == "Exec=kernelstub-ui"));
    assert!(!desktop.contains("pkexec"));
}

#[test]
fn metainfo_matches_the_id_and_launcher() {
    let xml = include_str!("../resources/io.github.ksysctl.KernelstubUi.metainfo.xml");
    assert!(xml.contains(&format!("<id>{ID}</id>")));
    assert!(xml.contains(&format!(
        "<launchable type=\"desktop-id\">{ID}.desktop</launchable>"
    )));
}

#[test]
fn window_uses_the_same_id() {
    assert!(include_str!("../src/app/window.rs").contains(ID));
}
