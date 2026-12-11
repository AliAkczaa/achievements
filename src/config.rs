//! `config.ini` in the data folder. Written with the defaults on first start, so the player
//! sees what can be changed.

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// `auto` or a language tag (`ru`, `uk`, `en`...).
    pub language: String,
    /// Show names of hidden achievements before they are unlocked.
    pub reveal_hidden: bool,
    pub sound: bool,
    /// Playback amplitude multiplier, 0.0 (silent) to 1.0.
    pub sound_volume: f32,
    /// Size of the toast and the list, 0.6 to 2.0 times the default.
    pub scale: f32,
    /// Seconds the toast stays on screen.
    pub toast_seconds: f32,
    /// Virtual key that opens and closes the list: F1 to F12.
    pub key: u8,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            language: "auto".into(),
            reveal_hidden: false,
            sound: true,
            sound_volume: 0.65,
            scale: 1.0,
            toast_seconds: 7.0,
            key: 0x73,
        }
    }
}

pub const DEFAULT_TEXT: &str = "\
; GTA VI Achievements Enhanced
; language: auto (Windows' language, else English) or ru, uk, en, de, fr, es, it, pl, pt-BR, tr, zh-CN, zh-TW
language = auto
; hidden: hide (names of hidden achievements stay secret until unlocked) or show
hidden = hide
; sound: on or off
sound = on
; sound_volume: amplitude from 0.0 to 1.0
sound_volume = 0.65
; scale: size of the toast and the list, 0.6 to 2.0
scale = 1.0
; toast_seconds: how long the toast stays, 2 to 15
toast_seconds = 7.0
; key: opens and closes the list, F1 to F12 (larp takes F6, F7, F8, F9, F10)
key = F4
";

fn on(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "1" | "on" | "yes" | "true" | "show" => Some(true),
        "0" | "off" | "no" | "false" | "hide" => Some(false),
        _ => None,
    }
}

pub fn parse(text: &str) -> Config {
    let mut c = Config::default();
    for line in text.lines() {
        let line = line.split([';', '#']).next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
        match k.as_str() {
            "language" if !v.is_empty() => c.language = v.to_string(),
            "hidden" => c.reveal_hidden = on(v).unwrap_or(c.reveal_hidden),
            "sound" => c.sound = on(v).unwrap_or(c.sound),
            "sound_volume" => {
                c.sound_volume = v
                    .parse::<f32>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .map_or(c.sound_volume, |x| x.clamp(0.0, 1.0))
            }
            "scale" => {
                c.scale = v
                    .parse::<f32>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .map_or(c.scale, |x| x.clamp(0.6, 2.0))
            }
            "toast_seconds" => {
                c.toast_seconds = v
                    .parse::<f32>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .map_or(c.toast_seconds, |x| x.clamp(2.0, 15.0))
            }
            "key" => c.key = key_code(v).unwrap_or(c.key),
            _ => {}
        }
    }
    c
}

/// `F1`..`F12` to its virtual key.
pub fn key_code(name: &str) -> Option<u8> {
    let n: u8 = name.trim().strip_prefix(['F', 'f'])?.parse().ok()?;
    (1..=12).contains(&n).then(|| 0x6F + n)
}

/// The name shown for a key from `key_code`.
pub fn key_name(vk: u8) -> String {
    format!("F{}", vk - 0x6F)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip() {
        assert_eq!(parse(DEFAULT_TEXT), Config::default());
    }

    #[test]
    fn values() {
        let c = parse("language = uk\nhidden=show ; comment\nsound = off\nsound_volume = 3.0\nscale = 9\ntoast_seconds = nope\n[x]\n");
        assert_eq!(c.language, "uk");
        assert!(c.reveal_hidden && !c.sound);
        assert_eq!(c.sound_volume, 1.0);
        assert_eq!(c.scale, 2.0);
        assert_eq!(c.toast_seconds, 7.0);
        assert_eq!(c.key, 0x73);
        assert_eq!(parse("key = f7").key, 0x76);
        assert_eq!(parse("key = F13").key, 0x73);
        assert_eq!(key_name(0x70), "F1");
    }
}
