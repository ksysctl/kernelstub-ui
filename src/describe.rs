//! Plain-language descriptions of common kernel options.

/// Explains an option such as `quiet` or `loglevel=0`, if it is a known one.
pub fn describe(option: &str) -> Option<&'static str> {
    let (key, value) = match option.split_once('=') {
        Some((key, value)) => (key, Some(value)),
        None => (option, None),
    };
    // The kernel treats dashes and underscores in names as the same character.
    let key = key.replace('-', "_");

    Some(match (key.as_str(), value) {
        ("quiet", None) => "Hides most kernel messages while starting up",
        ("splash", None) => "Shows a graphical splash screen while starting up",
        ("ro", None) => "Mounts the system disk read-only at first, so it can be checked safely",
        ("rw", None) => "Mounts the system disk writable from the start",
        ("nomodeset", None) => "Uses basic graphics only; helps when the screen stays black",
        ("root", _) => "The disk that holds your system. Startup fails if this is wrong",
        ("initrd", _) => "The startup image loaded together with the kernel",
        ("resume", _) => "Where the system restores from after hibernation",
        ("loglevel", _) => "How many kernel messages appear on screen, from 0 (fewest) to 7 (most)",
        ("systemd.show_status", _) => "Whether service status messages appear while starting up",
        ("nvidia_drm.modeset", Some("1" | "y" | "Y")) => {
            "Lets the NVIDIA driver manage the display, which Wayland needs"
        }
        ("nvidia_drm.modeset", _) => "Whether the NVIDIA driver manages the display",
        ("mem_sleep_default", _) => "Which sleep mode is used when the computer suspends",
        ("intel_iommu" | "amd_iommu" | "iommu", _) => {
            "Device isolation, used to pass hardware to virtual machines"
        }
        ("mitigations", Some("off")) => "Turns off processor security protections for more speed",
        ("mitigations", _) => "Controls processor security protections",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::describe;

    #[test]
    fn dashes_and_underscores_are_equivalent() {
        assert!(describe("nvidia-drm.modeset=1").is_some());
        assert_eq!(
            describe("nvidia-drm.modeset=1"),
            describe("nvidia_drm.modeset=1")
        );
    }

    #[test]
    fn unknown_options_are_not_guessed() {
        assert_eq!(describe("made.up=1"), None);
    }
}
