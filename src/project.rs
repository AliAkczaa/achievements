//! Project identity, credits, and license notices shown in the overlay.

/// Display version derived from the Cargo package version, with the UI's customary prefix.
pub const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
pub const UPSTREAM_VERSION: &str = "2.1.0";
/// Displayed as a plain link. The mod does not connect to it.
pub const PROJECT_GITHUB_URL: &str = "https://github.com/AliAkczaa/achievements";

pub const MIT_LICENSE: &str = include_str!("../LICENSE");
pub const THIRD_PARTY_NOTICES: &str = include_str!("../THIRD_PARTY_NOTICES.txt");

pub struct CreditsText {
    pub about_tab: &'static str,
    pub project: &'static str,
    pub developer: &'static str,
    pub subtitle: &'static str,
    pub version: &'static str,
    pub based_title: &'static str,
    pub based_lines: &'static [&'static str],
    pub thanks_title: &'static str,
    pub thanks_lines: &'static [&'static str],
    pub fan_message: &'static str,
    pub disclaimer: &'static str,
    pub license_label: &'static str,
    pub licenses: &'static str,
    pub licenses_title: &'static str,
    pub back: &'static str,
    pub scroll: &'static str,
}

static EN: CreditsText = CreditsText {
    about_tab: "About",
    project: "GTA VI Achievements Enhanced",
    developer: "Developed by MowMiAli",
    subtitle: "An enhanced achievement experience for GTA VI.",
    version: "Version",
    based_title: "Original project",
    based_lines: &[
        "Sumo1433 — Original author of larp-achievements",
        "https://github.com/Sumo1433/larp-achievements",
    ],
    thanks_title: "Special thanks",
    thanks_lines: &[
        "alonesch — ViceTrack",
        "https://github.com/alonesch/ViceTrack",
        "LARP City — Developers & contributors",
        "https://github.com/larpcity/larp",
        "zorde23 & Amzi-01 — Achievement-related LARP proposals",
        "https://github.com/larpcity/larp/pull/3313",
        "https://github.com/larpcity/larp/pull/4686",
        "GTABase — Achievement artwork",
        "https://www.gtabase.com/",
    ],
    fan_message: "Made by a fan, for the fans.",
    disclaimer: "Unofficial community project. Not affiliated with Rockstar Games, Take-Two Interactive or Microsoft.",
    license_label: "MIT License",
    licenses: "View license notices",
    licenses_title: "License notices",
    back: "Back",
    scroll: "Scroll",
};

static PL: CreditsText = CreditsText {
    about_tab: "O projekcie",
    project: "GTA VI Achievements Enhanced",
    developer: "Rozwijany przez MowMiAli",
    subtitle: "Rozszerzone osiągnięcia do GTA VI.",
    version: "Wersja",
    based_title: "Oryginalny projekt",
    based_lines: &[
        "Sumo1433 — Oryginalny autor larp-achievements",
        "https://github.com/Sumo1433/larp-achievements",
    ],
    thanks_title: "Podziękowania",
    thanks_lines: &[
        "alonesch — ViceTrack",
        "https://github.com/alonesch/ViceTrack",
        "LARP City — Twórcy i współtwórcy",
        "https://github.com/larpcity/larp",
        "zorde23 i Amzi-01 — Propozycje LARP dotyczące osiągnięć",
        "https://github.com/larpcity/larp/pull/3313",
        "https://github.com/larpcity/larp/pull/4686",
        "GTABase — Grafiki osiągnięć",
        "https://www.gtabase.com/",
    ],
    fan_message: "Stworzone przez fana, dla fanów.",
    disclaimer: "Nieoficjalny projekt społecznościowy. Niezwiązany z Rockstar Games, Take-Two Interactive ani Microsoft.",
    license_label: "Licencja MIT",
    licenses: "Zobacz informacje licencyjne",
    licenses_title: "Informacje licencyjne",
    back: "Wróć",
    scroll: "Przewiń",
};

pub fn credits(polish: bool) -> &'static CreditsText {
    if polish {
        &PL
    } else {
        &EN
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_project_identity_and_credits_are_current() {
        assert_eq!(VERSION, "v1.0.0-beta.1");
        assert_eq!(
            PROJECT_GITHUB_URL,
            "https://github.com/AliAkczaa/achievements"
        );
        assert_eq!(credits(false).developer, "Developed by MowMiAli");
        assert_eq!(credits(true).developer, "Rozwijany przez MowMiAli");
        assert!(credits(false).based_lines[0].contains("Sumo1433"));
        assert!(credits(false)
            .thanks_lines
            .iter()
            .any(|line| line.contains("zorde23 & Amzi-01")));
        assert!(!credits(false)
            .thanks_lines
            .iter()
            .any(|line| line.contains("runtime")));
    }
}
