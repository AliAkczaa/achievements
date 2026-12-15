//! Project identity, credits, and license notices shown in the overlay.

/// Display version derived from the Cargo package version, with the UI's customary prefix.
pub const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
pub const UPSTREAM_VERSION: &str = "2.1.0";
/// Full address is preserved in the license-notice view; the About hero uses a short label.
pub const PROJECT_GITHUB_URL: &str = "https://github.com/AliAkczaa/gta-vi-achievements-enhanced";
pub const PROJECT_GITHUB_LABEL: &str = "github.com/AliAkczaa/gta-vi-achievements-enhanced";

pub const MIT_LICENSE: &str = include_str!("../LICENSE");
pub const THIRD_PARTY_NOTICES: &str = include_str!("../THIRD_PARTY_NOTICES.txt");

#[derive(Clone, Copy)]
pub struct CreditsText {
    pub about_tab: &'static str,
    pub project: &'static str,
    pub slogan: &'static str,
    pub subtitle: &'static str,
    pub version: &'static str,
    pub developer_title: &'static str,
    pub developer_lines: [&'static str; 2],
    pub original_title: &'static str,
    pub original_line: &'static str,
    pub sources_title: &'static str,
    pub sources_lines: [&'static str; 5],
    pub extra_info: &'static str,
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
    slogan: "More than just achievements.",
    subtitle: "Achievements, 249 statistics and 18 wanted-level counters, plus 100% tracking.",
    version: "Version",
    developer_title: "Developer & Maintainer",
    developer_lines: [
        "MowMiAli",
        PROJECT_GITHUB_LABEL,
    ],
    original_title: "Original Project",
    original_line: "Based on SumoNoir Achievements by Sumo1433 (SumoNoir).",
    sources_title: "Research & Data Sources",
    sources_lines: [
        "Kerosene",
        "Save Garage",
        "GTA VI Hash Database",
        "LARP Launcher",
        "GTA VI Explorer",
    ],
    extra_info: "Full credits and source notes are available in the project repository.",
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
    slogan: "Więcej niż same osiągnięcia.",
    subtitle: "Osiągnięcia, 249 statystyk, 18 liczników poziomu pościgu i śledzenie 100%.",
    version: "Wersja",
    developer_title: "Autor i opiekun projektu",
    developer_lines: [
        "MowMiAli",
        PROJECT_GITHUB_LABEL,
    ],
    original_title: "Projekt źródłowy",
    original_line: "Na podstawie SumoNoir Achievements autorstwa Sumo1433 (SumoNoir).",
    sources_title: "Źródła badań i danych",
    sources_lines: [
        "Kerosene",
        "Save Garage",
        "GTA VI Hash Database",
        "LARP Launcher",
        "GTA VI Explorer",
    ],
    extra_info: "Pełna lista autorów i źródeł jest dostępna w repozytorium.",
    disclaimer: "Nieoficjalny projekt społecznościowy. Niezwiązany z Rockstar Games, Take-Two Interactive ani Microsoft.",
    license_label: "Licencja MIT",
    licenses: "Zobacz informacje licencyjne",
    licenses_title: "Informacje licencyjne",
    back: "Wróć",
    scroll: "Przewiń",
};

pub fn credits(lang: crate::i18n::Lang) -> CreditsText {
    use crate::i18n::Lang;
    if lang == Lang::Pl {
        return PL;
    }
    if lang == Lang::En {
        return EN;
    }
    let t = |key, fallback| crate::i18n::localized_text(lang, key).unwrap_or(fallback);
    CreditsText {
        about_tab: t("credits_about_tab", EN.about_tab),
        project: EN.project,
        slogan: t("credits_slogan", EN.slogan),
        subtitle: t("credits_subtitle", EN.subtitle),
        version: t("credits_version", EN.version),
        developer_title: t("credits_developer_title", EN.developer_title),
        developer_lines: [
            t("credits_developer_name", EN.developer_lines[0]),
            PROJECT_GITHUB_LABEL,
        ],
        original_title: t("credits_original_title", EN.original_title),
        original_line: t("credits_original_line", EN.original_line),
        sources_title: t("credits_sources_title", EN.sources_title),
        sources_lines: [
            "Kerosene",
            "Save Garage",
            "GTA VI Hash Database",
            "LARP Launcher",
            "GTA VI Explorer",
        ],
        extra_info: t("credits_extra_info", EN.extra_info),
        disclaimer: t("credits_disclaimer", EN.disclaimer),
        license_label: t("credits_license_label", EN.license_label),
        licenses: t("credits_licenses", EN.licenses),
        licenses_title: t("credits_licenses_title", EN.licenses_title),
        back: t("credits_back", EN.back),
        scroll: t("credits_scroll", EN.scroll),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_identity_and_credits_are_current() {
        assert_eq!(VERSION, "v3.1.0");
        assert_eq!(
            PROJECT_GITHUB_URL,
            "https://github.com/AliAkczaa/gta-vi-achievements-enhanced"
        );
        assert_eq!(
            credits(crate::i18n::Lang::En).project,
            "GTA VI Achievements Enhanced"
        );
        assert_eq!(
            credits(crate::i18n::Lang::En).slogan,
            "More than just achievements."
        );
        assert!(credits(crate::i18n::Lang::En)
            .original_line
            .contains("Sumo1433"));
        assert!(credits(crate::i18n::Lang::En).developer_lines[0].contains("MowMiAli"));
    }

    #[test]
    fn about_text_is_available_for_all_configured_languages() {
        for lang in crate::i18n::ALL {
            let text = credits(lang);
            assert!(!text.about_tab.is_empty() && !text.developer_title.is_empty());
            assert!(!text.slogan.is_empty() && !text.subtitle.is_empty());
            assert!(!text.original_line.is_empty() && !text.extra_info.is_empty());
            assert!(!text.disclaimer.is_empty());
            assert!(text.developer_lines.iter().all(|line| !line.is_empty()));
            assert!(text.developer_lines[0].contains("MowMiAli"));
            assert!(text.original_line.contains("Sumo1433"));
            assert_eq!(text.sources_lines.len(), 5);
            assert_eq!(text.sources_lines[0], "Kerosene");
            assert_eq!(text.sources_lines[4], "GTA VI Explorer");
        }
    }

    #[test]
    fn full_credit_addresses_remain_available_in_license_notices() {
        let notices = format!("{}\n{}", MIT_LICENSE, THIRD_PARTY_NOTICES);
        for url in [
            "https://github.com/Sumo1433/larp-achievements",
            "https://github.com/Sumo1433/SumoNoir-Achievements",
            "https://github.com/alonesch/ViceTrack",
            "https://github.com/larpcity/larp",
            "https://github.com/larpcity/larp/pull/3313",
            "https://github.com/larpcity/larp/pull/4686",
            "https://www.gtabase.com/",
        ] {
            assert!(notices.contains(url), "missing full credit URL: {url}");
        }
    }
}
