//! Version numbers of the apps. They follow semantic versioning; a short form such as `1.6` counts as `1.6.0`.

use semver::Version;

/// Parses `1.6.0`, `v1.6.0` and `1.6`.
pub fn parse(text: &str) -> Option<Version> {
    let text = text.trim().trim_start_matches('v');
    if let Ok(version) = Version::parse(text) {
        return Some(version);
    }
    // `1.6` and `2`: pad with zeros, but only when what is there is plain digits and dots.
    let plain = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit() || c == '.');
    let parts = text.split('.').count();
    if plain && parts < 3 {
        let padded = format!("{text}{}", ".0".repeat(3 - parts));
        return Version::parse(&padded).ok();
    }
    None
}

/// Whether `available` is a newer version than `installed`. Texts that are no versions count as newer when they differ, so an
/// odd installed version still gets offered the current one; an odd available version is never offered.
pub fn is_newer(available: &str, installed: &str) -> bool {
    match (parse(available), parse(installed)) {
        (Some(available), Some(installed)) => available > installed,
        (None, _) => false,
        (Some(_), None) => available.trim() != installed.trim(),
    }
}

#[cfg(test)]
mod tests {
    use super::{is_newer, parse};

    #[test]
    fn a_higher_version_is_newer_and_an_equal_or_lower_one_is_not() {
        assert!(is_newer("1.1.0", "1.0.0"));
        assert!(is_newer("1.10.0", "1.9.0"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("0.9.0", "1.0.0"));
    }

    #[test]
    fn a_release_is_newer_than_its_own_prerelease() {
        assert!(is_newer("1.0.0", "1.0.0-rc.1"));
        assert!(!is_newer("1.0.0-rc.1", "1.0.0"));
    }

    #[test]
    fn a_leading_v_and_a_short_form_are_understood() {
        assert_eq!(parse("v1.6.0"), parse("1.6.0"));
        assert_eq!(parse("1.6"), parse("1.6.0"));
        assert_eq!(parse("2"), parse("2.0.0"));
        assert!(parse("").is_none());
        assert!(parse("abc").is_none());
    }

    #[test]
    fn an_installed_version_that_is_no_version_is_offered_the_current_one() {
        assert!(is_newer("1.0.0", "unknown"));
        assert!(!is_newer("unknown", "1.0.0"));
        assert!(!is_newer("not-a-version", "not-a-version"));
    }
}
