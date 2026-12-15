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
    /// Virtual key that opens and closes the list: F1 to F24.
    pub key: u8,
    /// Modifier bits for the open/close key: Ctrl=1, Shift=2, Alt=4.
    pub key_modifiers: u8,
    /// Physical-device controller chord that toggles the overlay; zero disables the shortcut.
    pub controller_toggle: u16,
    /// `auto` detects native supported Sony HID devices; XInput falls back to Xbox glyphs.
    pub controller_glyphs: ControllerGlyphs,
    /// Best-effort IAT isolation for supported runtime input calls while the overlay is open.
    pub input_isolation: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControllerGlyphs {
    #[default]
    Auto,
    Xbox,
    PlayStation,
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
            key_modifiers: 0,
            controller_toggle: 0x0302,
            controller_glyphs: ControllerGlyphs::Auto,
            input_isolation: true,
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
; key: F1-F24, e.g. F4, Ctrl+F4, or Ctrl+Shift+F12
key = F4
; controller_toggle: one-controller chord; needs at least two buttons; set to off to disable
controller_toggle = LB+RB+DPadDown
; controller_glyphs: auto (native Sony HID detection, Xbox fallback), xbox, or ps
controller_glyphs = auto
; input_isolation: on blocks supported runtime IAT input paths while the overlay is open; off disables it
input_isolation = on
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
            "key" => {
                if let Some((key, modifiers)) = hotkey(v) {
                    c.key = key;
                    c.key_modifiers = modifiers;
                }
            }
            "controller_toggle" => {
                c.controller_toggle = controller_chord(v).unwrap_or(c.controller_toggle)
            }
            "controller_glyphs" => {
                c.controller_glyphs = match v.to_ascii_lowercase().as_str() {
                    "auto" => ControllerGlyphs::Auto,
                    "xbox" => ControllerGlyphs::Xbox,
                    "ps" | "playstation" => ControllerGlyphs::PlayStation,
                    _ => c.controller_glyphs,
                }
            }
            "input_isolation" => c.input_isolation = on(v).unwrap_or(c.input_isolation),
            _ => {}
        }
    }
    c
}

/// A key plus optional Ctrl/Shift/Alt modifiers. Unknown or repeated components fail closed.
pub fn hotkey(value: &str) -> Option<(u8, u8)> {
    if value.split('+').any(|part| part.trim().is_empty()) {
        return None;
    }
    let mut key = None;
    let mut modifiers = 0;
    for part in value.split('+').map(str::trim) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" if modifiers & 1 == 0 => modifiers |= 1,
            "shift" if modifiers & 2 == 0 => modifiers |= 2,
            "alt" if modifiers & 4 == 0 => modifiers |= 4,
            _ if key.is_none() => key = Some(key_code(part)?),
            _ => return None,
        }
    }
    Some((key?, modifiers))
}

/// `F1`..`F24` to the corresponding Windows virtual key.
pub fn key_code(name: &str) -> Option<u8> {
    let n: u8 = name.trim().strip_prefix(['F', 'f'])?.parse().ok()?;
    (1..=24).contains(&n).then(|| 0x6F + n)
}

/// The name shown for a key from `key_code`.
pub fn key_name(vk: u8) -> String {
    format!("F{}", vk - 0x6F)
}

pub fn hotkey_name(vk: u8, modifiers: u8) -> String {
    let mut out = String::new();
    for (bit, name) in [(1, "Ctrl"), (2, "Shift"), (4, "Alt")] {
        if modifiers & bit != 0 {
            if !out.is_empty() {
                out.push('+');
            }
            out.push_str(name);
        }
    }
    if !out.is_empty() {
        out.push('+');
    }
    out.push_str(&key_name(vk));
    out
}

pub fn controller_chord(value: &str) -> Option<u16> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("off") || value.eq_ignore_ascii_case("none") {
        return Some(0);
    }
    if value.split('+').any(|part| part.trim().is_empty()) {
        return None;
    }
    let mut chord = 0u16;
    let mut count = 0;
    for part in value.split('+').map(str::trim) {
        let bit = match part.to_ascii_lowercase().as_str() {
            "up" | "dpadup" | "d-pad-up" => 0x0001,
            "down" | "dpaddown" | "d-pad-down" => 0x0002,
            "left" | "dpadleft" | "d-pad-left" => 0x0004,
            "right" | "dpadright" | "d-pad-right" => 0x0008,
            "lb" | "l1" => 0x0100,
            "rb" | "r1" => 0x0200,
            "back" | "view" | "select" => 0x0020,
            "start" | "menu" | "options" => 0x0010,
            "a" | "cross" => 0x1000,
            "b" | "circle" => 0x2000,
            "x" | "square" => 0x4000,
            "y" | "triangle" => 0x8000,
            _ => return None,
        };
        if chord & bit != 0 {
            return None;
        }
        chord |= bit;
        count += 1;
    }
    (count >= 2).then_some(chord)
}

pub fn controller_chord_name(chord: u16) -> String {
    if chord == 0 {
        return "Off".into();
    }
    [
        (0x0100, "LB"),
        (0x0200, "RB"),
        (0x0001, "D-pad Up"),
        (0x0002, "D-pad Down"),
        (0x0004, "D-pad Left"),
        (0x0008, "D-pad Right"),
        (0x0020, "View"),
        (0x0010, "Start"),
        (0x1000, "A"),
        (0x2000, "B"),
        (0x4000, "X"),
        (0x8000, "Y"),
    ]
    .into_iter()
    .filter_map(|(bit, name)| (chord & bit != 0).then_some(name))
    .collect::<Vec<_>>()
    .join(" + ")
}

/// A chord edge is valid only when all buttons are down on the same XInput device.
pub fn pad_chord_pressed(current: &[u16; 4], previous: &[u16; 4], mask: u16) -> bool {
    (0..4).any(|i| current[i] & mask == mask && previous[i] & mask != mask)
}

pub fn pad_new_button(current: &[u16; 4], previous: &[u16; 4]) -> bool {
    (0..4).any(|i| current[i] & !previous[i] != 0)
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
        assert_eq!(parse("key = F13").key, 0x7C);
        assert_eq!(parse("key = F25").key, 0x73);
        assert_eq!(key_name(0x70), "F1");
        assert_eq!(hotkey("Ctrl+Shift+F12"), Some((0x7B, 3)));
        assert_eq!(hotkey("Alt+F24"), Some((0x87, 4)));
        assert_eq!(hotkey("Ctrl+Ctrl+F4"), None);
        assert_eq!(hotkey("Ctrl++F4"), None);
        assert_eq!(parse("key=Ctrl+Shift+F12").key_modifiers, 3);
        assert_eq!(parse("key=Ctrl+Shift+F12").key, 0x7B);
        assert_eq!(hotkey_name(0x7B, 3), "Ctrl+Shift+F12");
    }

    #[test]
    fn controller_chords_are_validated_and_named() {
        assert_eq!(controller_chord("LB+RB+DPadDown"), Some(0x0302));
        assert_eq!(controller_chord_name(0x0302), "LB + RB + D-pad Down");
        assert_eq!(controller_chord("off"), Some(0));
        assert_eq!(controller_chord("LB"), None);
        assert_eq!(controller_chord("LB+LB"), None);
        assert_eq!(controller_chord("LB++RB"), None);
        let c = parse("controller_toggle=off\ncontroller_glyphs=ps");
        assert_eq!(c.controller_toggle, 0);
        assert_eq!(c.controller_glyphs, ControllerGlyphs::PlayStation);
        assert!(c.input_isolation);
        assert!(!parse("input_isolation=off").input_isolation);
        assert!(parse("input_isolation=invalid").input_isolation);
    }

    #[test]
    fn controller_chord_cannot_be_assembled_from_two_devices() {
        let current = [0x0100, 0x0202, 0, 0];
        let previous = [0, 0, 0, 0];
        assert!(!pad_chord_pressed(&current, &previous, 0x0302));
        let current = [0x0302, 0, 0, 0];
        assert!(pad_chord_pressed(&current, &previous, 0x0302));
        assert!(pad_new_button(&current, &previous));
        assert!(!pad_new_button(&current, &current));
    }
}
