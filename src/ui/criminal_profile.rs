//! Read-only presentation of the two PlayerCharacter fields. See CREDITS.md for research sources.
use super::{
    fitted_font_size, stat_text, Align, Canvas, Lang, Rgba, CARD_TOP, COMPLETE_GREEN, GOLD, GREY,
    LINE, PANEL_BOTTOM, WHITE,
};

pub(super) const HEIGHT: f32 = 148.0;
const BOUNDS: [f32; 5] = [-100., -71., -41., -11., 10.];
const BANDS: [(&str, Rgba); 4] = [
    ("stats.profile.psycho", Rgba::hex(0xf4777d)),
    ("stats.profile.violent", Rgba::hex(0xf4a060)),
    ("stats.profile.hardened", GOLD),
    ("stats.profile.professional", COMPLETE_GREEN),
];
const OVERRIDE: (&str, Rgba) = ("stats.profile.irredeemable", Rgba::hex(0xe9a1f7));

#[derive(Clone, Debug, Default)]
pub(super) struct Profile {
    score: Option<f32>,
    condition: Option<u32>,
}

impl Profile {
    pub(super) fn consume(&mut self, value: &crate::game_stats::Value) -> bool {
        match value.key {
            "stats.criminal_profile_score" => {
                self.score = value
                    .exact
                    .parse::<f32>()
                    .ok()
                    .filter(|score| (BOUNDS[0]..=BOUNDS[4]).contains(score))
            }
            "stats.criminal_profile_level" => self.condition = value.exact.parse().ok(),
            _ => return false,
        }
        true
    }

    pub(super) fn present(&self) -> bool {
        self.score.is_some() || self.condition.is_some()
    }

    fn tier(&self) -> Option<(&'static str, Rgba)> {
        match self.condition {
            Some(3) => Some(OVERRIDE),
            Some(0) => {
                let score = self.score?;
                let band = BOUNDS[1..].iter().position(|&max| score <= max)?;
                Some(BANDS[band])
            }
            // Unverified conditions and missing data must not imply a normal profile.
            _ => None,
        }
    }

    pub(super) fn draw(&self, c: &mut Canvas, lang: Lang, x: f32, y: f32, w: f32, s: f32) {
        super::section_title(c, lang, "stats.section.criminal_profile", x, y, w, s);
        let y = y + 23. * s;
        c.rrect(x, y, w, 114. * s, 10. * s, CARD_TOP);
        c.rrect_line(x, y, w, 114. * s, 10. * s, s, LINE);
        let left = x + 17. * s;
        let width = w - 34. * s;
        let tier = self.tier();
        let (name, color) = tier
            .map(|(key, col)| (stat_text(lang, key), col))
            .unwrap_or(("—", GREY));
        c.text(
            name,
            left,
            y + 6. * s,
            width * 0.49,
            29. * s,
            19. * s,
            700,
            color,
            Align::Left,
        );
        let score = self
            .score
            .map(|v| {
                let text = v.to_string();
                if matches!(lang, Lang::En | Lang::ZhCn | Lang::ZhTw) {
                    text
                } else {
                    text.replace('.', ",")
                }
            })
            .unwrap_or_else(|| "—".into());
        let points = format!(
            "{}   {score}",
            stat_text(lang, "stats.criminal_profile_score")
        );
        c.text(
            &points,
            left + width * 0.5,
            y + 6. * s,
            width * 0.5,
            29. * s,
            fitted_font_size(&points, width * 0.5, 15. * s, 10. * s, 600),
            600,
            WHITE,
            Align::Right,
        );
        let pos = |v: f32| left + width * (v - BOUNDS[0]) / (BOUNDS[4] - BOUNDS[0]);
        let bar_y = y + 55. * s;
        for (i, (key, col)) in BANDS.iter().enumerate() {
            let start = pos(BOUNDS[i]);
            let len = pos(BOUNDS[i + 1]) - start;
            let label = stat_text(lang, key);
            let active = tier.is_some_and(|(active_key, _)| active_key == *key);
            c.rrect(
                start + s,
                bar_y,
                len - 2. * s,
                8. * s,
                3. * s,
                col.a(if active { 1. } else { 0.64 }),
            );
            c.text(
                label,
                start,
                y + 81. * s,
                len,
                23. * s,
                fitted_font_size(label, len - 6. * s, 12.5 * s, 9. * s, 600),
                600,
                if active { *col } else { GREY },
                Align::Center,
            );
        }
        for (index, tick) in ["-100", "-71", "-41", "-11", "+10"].iter().enumerate() {
            let tx = pos(BOUNDS[index]);
            let offset = match index {
                0 => 0.,
                4 => 40.,
                _ => 20.,
            };
            c.text(
                tick,
                tx - offset * s,
                y + 34. * s,
                40. * s,
                17. * s,
                11. * s,
                600,
                GREY,
                match index {
                    0 => Align::Left,
                    4 => Align::Right,
                    _ => Align::Center,
                },
            );
        }
        if let Some(value) = self.score {
            let cx = pos(value);
            c.circle(cx, bar_y + 4. * s, 8. * s, PANEL_BOTTOM);
            c.circle(cx, bar_y + 4. * s, 5.5 * s, WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_boundaries_and_reported_characters() {
        for (score, band) in [
            (-100., 0),
            (-71., 0),
            (-70.999, 1),
            (-41., 1),
            (-40.999, 2),
            (-31.225, 2),
            (-22.5, 2),
            (-11., 2),
            (-10.999, 3),
            (10., 3),
        ] {
            let p = Profile {
                score: Some(score),
                condition: Some(0),
            };
            assert_eq!(p.tier(), Some(BANDS[band]), "{score}");
        }
    }
    #[test]
    fn condition_precedes_score_and_unknown_stays_unknown() {
        for score in [Some(-100.), Some(-31.225), Some(10.), None] {
            assert_eq!(
                Profile {
                    score,
                    condition: Some(3)
                }
                .tier(),
                Some(OVERRIDE)
            );
            for condition in [None, Some(1), Some(2), Some(4)] {
                assert_eq!(Profile { score, condition }.tier(), None);
            }
        }
        assert_eq!(
            Profile {
                score: None,
                condition: Some(0)
            }
            .tier(),
            None
        );
        assert!(!Profile::default().present());
    }
    #[test]
    fn separate_character_rows_are_classified_before_display_rounding() {
        use crate::game_stats::{Category, Owner, Snapshot, Unit, Value};
        let mut snapshot = Snapshot {
            slot: "fixture".into(),
            title: String::new(),
            source: String::new(),
            saved_at_unix: 1,
            story_progress_percent: 0.0,
            overall_completion_percent: None,
            stale: false,
            generation: 1,
            active_slot_confirmed: false,
            values: Vec::new(),
            completion_counters: Vec::new(),
        };
        for (owner, score, condition) in
            [(Owner::Jason, "-10.999", "0"), (Owner::Lucia, "-22.5", "3")]
        {
            for (key, unit, value_type, exact) in [
                (
                    "stats.criminal_profile_level",
                    Unit::Count,
                    "u32",
                    condition,
                ),
                ("stats.criminal_profile_score", Unit::Score, "float", score),
            ] {
                snapshot.values.push(Value {
                    key,
                    owner,
                    category: Category::Combat,
                    unit,
                    value_type,
                    exact: exact.into(),
                    item_index: None,
                });
            }
        }
        let profile = |owner| {
            super::super::statistics_model(Lang::Pl, Some(&snapshot), owner, Category::Development)
                .profile
        };
        assert_eq!(profile(Owner::Jason).tier(), Some(BANDS[3]));
        assert_eq!(profile(Owner::Lucia).tier(), Some(OVERRIDE));
        assert!(!profile(Owner::General).present());
    }

    #[test]
    fn localized_bands_are_distinct_and_fit() {
        for lang in crate::i18n::ALL {
            let mut names = std::collections::HashSet::new();
            for (i, (key, _)) in BANDS.iter().chain([&OVERRIDE]).enumerate() {
                let name = crate::i18n::extended_text(lang, key).unwrap();
                assert!(!name.is_empty() && names.insert(name));
                for s in [1.0, 1.333] {
                    let width = if i < 4 {
                        (864. * (BOUNDS[i + 1] - BOUNDS[i]) / 110. - 6.) * s
                    } else {
                        420. * s
                    };
                    let px = if i < 4 {
                        fitted_font_size(name, width, 12.5 * s, 9. * s, 600)
                    } else {
                        19. * s
                    };
                    assert!(
                        crate::text::width(name, px, if i < 4 { 600 } else { 700 }) <= width,
                        "{name}"
                    );
                }
            }
        }
    }
}
