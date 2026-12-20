//! Plain-language descriptions of common kernel options.

use crate::fl;

/// Explains an option such as `quiet` or `loglevel=0`, if it is a known one.
pub fn describe(option: &str) -> Option<String> {
    let (key, value) = match option.split_once('=') {
        Some((key, value)) => (key, Some(value)),
        None => (option, None),
    };
    // The kernel treats dashes and underscores in names as the same character.
    let key = key.replace('-', "_");

    Some(match (key.as_str(), value) {
        ("quiet", None) => fl!("describe-quiet"),
        ("splash", None) => fl!("describe-splash"),
        ("ro", None) => fl!("describe-ro"),
        ("rw", None) => fl!("describe-rw"),
        ("nomodeset", None) => fl!("describe-nomodeset"),
        ("root", _) => fl!("describe-root"),
        ("initrd", _) => fl!("describe-initrd"),
        ("resume", _) => fl!("describe-resume"),
        ("loglevel", _) => fl!("describe-loglevel"),
        ("systemd.show_status", _) => fl!("describe-show-status"),
        ("nvidia_drm.modeset", Some("1" | "y" | "Y")) => fl!("describe-nvidia-modeset-on"),
        ("nvidia_drm.modeset", _) => fl!("describe-nvidia-modeset"),
        ("mem_sleep_default", _) => fl!("describe-mem-sleep"),
        ("intel_iommu" | "amd_iommu" | "iommu", _) => fl!("describe-iommu"),
        ("mitigations", Some("off")) => fl!("describe-mitigations-off"),
        ("mitigations", _) => fl!("describe-mitigations"),
        _ => return None,
    })
}
