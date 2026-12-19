//! Accessible multi-band equalizer settings (Tibor's proposal,
//! accepted 2026-12-18 as its own slice after subtitles).
//!
//! One settings value drives both built-in engines: libVLC's
//! native 10-band equalizer and MPV's `af` lavfi equalizer
//! chain. The band frequencies are libVLC's, so a curve means
//! the same thing under either engine and in the Python
//! edition, which persists the identical config object.
//!
//! Gains are whole decibels in the UI (a slider step a screen
//! reader can announce exactly), clamped to libVLC's
//! -20..=+20 dB range. Presets are defined here, once, rather
//! than read from libVLC, so MPV-only users get the same
//! presets and the two engines can never disagree about what
//! "Rock" means.

/// The ten band centre frequencies in hertz, libVLC's set.
pub const BAND_FREQUENCIES_HZ: [u32; 10] = [
    60, 170, 310, 600, 1_000, 3_000, 6_000, 12_000, 14_000, 16_000,
];

/// libVLC's gain range, in decibels.
pub const MIN_GAIN_DB: f32 = -20.0;
/// libVLC's gain range, in decibels.
pub const MAX_GAIN_DB: f32 = 20.0;

/// The config key both editions persist under.
pub const CONFIG_KEY: &str = "equalizer";

/// One named curve: preamp plus ten band gains, whole dB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub name: &'static str,
    pub preamp_db: f32,
    pub bands_db: [f32; 10],
}

/// The preset list, in dialog order. "Custom" is not a preset:
/// it is what the settings call themselves after a slider
/// moves away from every curve below.
pub const PRESETS: &[Preset] = &[
    Preset {
        name: "Flat",
        preamp_db: 0.0,
        bands_db: [0.0; 10],
    },
    Preset {
        name: "Bass boost",
        preamp_db: -2.0,
        bands_db: [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    },
    Preset {
        name: "Treble boost",
        preamp_db: -2.0,
        bands_db: [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 4.0, 5.0, 6.0],
    },
    Preset {
        name: "Vocal clarity",
        preamp_db: 0.0,
        bands_db: [-2.0, -1.0, 0.0, 2.0, 4.0, 4.0, 3.0, 1.0, 0.0, -1.0],
    },
    Preset {
        name: "Classical",
        preamp_db: 0.0,
        bands_db: [4.0, 3.0, 2.0, 1.0, 0.0, 0.0, 1.0, 2.0, 3.0, 4.0],
    },
    Preset {
        name: "Rock",
        preamp_db: -1.0,
        bands_db: [5.0, 4.0, 2.0, 0.0, -1.0, 1.0, 3.0, 4.0, 4.0, 5.0],
    },
    Preset {
        name: "Pop",
        preamp_db: -1.0,
        bands_db: [3.0, 2.0, 1.0, 2.0, 3.0, 2.0, 1.0, 2.0, 3.0, 3.0],
    },
    Preset {
        name: "Dance",
        preamp_db: -2.0,
        bands_db: [6.0, 5.0, 3.0, 1.0, 0.0, 1.0, 2.0, 4.0, 4.0, 4.0],
    },
    Preset {
        name: "Soft",
        preamp_db: 0.0,
        bands_db: [2.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0, 1.0, 0.0, 0.0],
    },
    Preset {
        name: "Headphones",
        preamp_db: -1.0,
        bands_db: [4.0, 3.0, 2.0, 1.0, 0.0, 1.0, 2.0, 3.0, 3.0, 4.0],
    },
];

/// The name settings carry when no preset matches.
pub const CUSTOM_PRESET: &str = "Custom";

fn clamp_gain(value: f32) -> f32 {
    if value.is_finite() {
        // Whole decibels only, everywhere: the sliders, the
        // persisted config and the MPV filter string all carry
        // the same integer gains, so a hand-edited fractional
        // value rounds instead of leaking into a filter graph.
        value.round().clamp(MIN_GAIN_DB, MAX_GAIN_DB)
    } else {
        0.0
    }
}

/// The persisted equalizer state. Disabled by default: a fresh
/// install sounds exactly as it did before this feature.
#[derive(Clone, Debug, PartialEq)]
pub struct EqualizerSettings {
    pub enabled: bool,
    pub preset: String,
    pub preamp_db: f32,
    pub bands_db: [f32; 10],
}

impl Default for EqualizerSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: "Flat".to_string(),
            preamp_db: 0.0,
            bands_db: [0.0; 10],
        }
    }
}

impl EqualizerSettings {
    /// Settings for one preset, keeping the enabled flag.
    #[must_use]
    pub fn from_preset(&self, preset: &Preset) -> Self {
        Self {
            enabled: self.enabled,
            preset: preset.name.to_string(),
            preamp_db: preset.preamp_db,
            bands_db: preset.bands_db,
        }
    }

    /// Whether the curve would change the sound at all. A flat
    /// enabled curve is applied as "no equalizer" by both
    /// engines, so it costs nothing and cannot clip.
    #[must_use]
    pub fn is_flat(&self) -> bool {
        self.preamp_db == 0.0 && self.bands_db.iter().all(|gain| *gain == 0.0)
    }

    /// Whether an engine should actually insert the filter.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.enabled && !self.is_flat()
    }

    /// Re-derive the preset name from the curve: the matching
    /// preset's name, or "Custom". Called after any slider
    /// move so the announced preset never lies. Exact float
    /// comparison is the point: gains are whole decibels.
    #[allow(clippy::float_cmp)]
    pub fn refresh_preset_name(&mut self) {
        self.preset = PRESETS
            .iter()
            .find(|preset| preset.preamp_db == self.preamp_db && preset.bands_db == self.bands_db)
            .map_or_else(
                || CUSTOM_PRESET.to_string(),
                |preset| preset.name.to_string(),
            );
    }

    /// Clamp every gain into libVLC's range as whole
    /// decibels; non-finite values (a hand-edited config)
    /// become 0 rather than poisoning the audio chain. The
    /// preset name is re-derived from the curve, so a stale
    /// or hand-edited name can never announce a preset the
    /// sliders do not show.
    pub fn sanitize(&mut self) {
        self.preamp_db = clamp_gain(self.preamp_db);
        for gain in &mut self.bands_db {
            *gain = clamp_gain(*gain);
        }
        self.refresh_preset_name();
    }

    /// Read the settings from the config value, tolerating a
    /// missing key, a partial object, wrong types and a short
    /// or long band list (missing bands read as 0 dB). The
    /// Python edition writes the identical shape.
    #[must_use]
    pub fn from_config_value(value: Option<&serde_json::Value>) -> Self {
        let mut settings = Self::default();
        let Some(object) = value.and_then(serde_json::Value::as_object) else {
            return settings;
        };
        if let Some(enabled) = object.get("enabled").and_then(serde_json::Value::as_bool) {
            settings.enabled = enabled;
        }
        if let Some(preset) = object.get("preset").and_then(serde_json::Value::as_str) {
            settings.preset = preset.to_string();
        }
        if let Some(preamp) = object.get("preamp_db").and_then(serde_json::Value::as_f64) {
            #[allow(clippy::cast_possible_truncation)] // clamped right after
            {
                settings.preamp_db = preamp as f32;
            }
        }
        if let Some(bands) = object.get("bands_db").and_then(serde_json::Value::as_array) {
            for (slot, gain) in settings.bands_db.iter_mut().zip(bands.iter()) {
                if let Some(gain) = gain.as_f64() {
                    #[allow(clippy::cast_possible_truncation)] // clamped right after
                    {
                        *slot = gain as f32;
                    }
                }
            }
        }
        settings.sanitize();
        settings
    }

    /// The config object both editions persist.
    #[must_use]
    pub fn to_config_value(&self) -> serde_json::Value {
        serde_json::json!({
            "enabled": self.enabled,
            "preset": self.preset,
            "preamp_db": self.preamp_db,
            "bands_db": self.bands_db,
        })
    }

    /// The MPV `af` property value for these settings: an
    /// empty string clears the chain (disabled or flat), else
    /// a lavfi graph of one peaking filter per non-zero band,
    /// preceded by the preamp as a volume filter. One octave
    /// width matches libVLC's band spacing closely enough
    /// that a curve sounds like itself under either engine.
    #[must_use]
    pub fn mpv_filter(&self) -> String {
        // Sanitize a copy first: the filter string is built
        // only from clamped whole-decibel gains, whatever the
        // caller handed in.
        let mut settings = self.clone();
        settings.sanitize();
        let settings = &settings;
        if !settings.is_active() {
            return String::new();
        }
        let mut filters: Vec<String> = Vec::new();
        if settings.preamp_db != 0.0 {
            filters.push(format!("volume={}dB", format_gain(settings.preamp_db)));
        }
        for (frequency, gain) in BAND_FREQUENCIES_HZ.iter().zip(settings.bands_db.iter()) {
            if *gain != 0.0 {
                filters.push(format!(
                    "equalizer=f={frequency}:width_type=o:width=1:g={}",
                    format_gain(*gain)
                ));
            }
        }
        format!("lavfi=[{}]", filters.join(","))
    }
}

/// A sanitized gain is a whole number of decibels and prints
/// as one: no decimal point, never scientific notation for
/// MPV's filter parser to reject.
fn format_gain(gain: f32) -> String {
    format!("{gain:.0}")
}

/// A band's spoken label: "60 Hz", "1 kHz", "16 kHz".
#[must_use]
pub fn band_label(frequency_hz: u32) -> String {
    if frequency_hz >= 1_000 && frequency_hz.is_multiple_of(1_000) {
        format!("{} kHz", frequency_hz / 1_000)
    } else {
        format!("{frequency_hz} Hz")
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // whole-decibel gains compare exactly
mod tests {
    use super::*;

    #[test]
    fn default_is_disabled_and_flat() {
        let settings = EqualizerSettings::default();
        assert!(!settings.enabled);
        assert!(settings.is_flat());
        assert!(!settings.is_active());
        assert_eq!(settings.mpv_filter(), "");
    }

    #[test]
    fn config_round_trip_preserves_the_curve() {
        let mut settings = EqualizerSettings::default().from_preset(&PRESETS[5]);
        settings.enabled = true;
        let restored = EqualizerSettings::from_config_value(Some(&settings.to_config_value()));
        assert_eq!(restored, settings);
    }

    #[test]
    fn malformed_config_reads_as_safe_defaults() {
        assert_eq!(
            EqualizerSettings::from_config_value(None),
            EqualizerSettings::default()
        );
        let partial = serde_json::json!({"enabled": true, "bands_db": [30, "loud", -5]});
        let settings = EqualizerSettings::from_config_value(Some(&partial));
        assert!(settings.enabled);
        assert_eq!(settings.bands_db[0], MAX_GAIN_DB);
        assert_eq!(settings.bands_db[1], 0.0);
        assert_eq!(settings.bands_db[2], -5.0);
        assert_eq!(settings.bands_db[9], 0.0);
        assert_eq!(settings.preset, CUSTOM_PRESET);
    }

    #[test]
    fn preset_name_follows_the_curve() {
        let mut settings = EqualizerSettings::default().from_preset(&PRESETS[1]);
        settings.refresh_preset_name();
        assert_eq!(settings.preset, "Bass boost");
        settings.bands_db[0] += 1.0;
        settings.refresh_preset_name();
        assert_eq!(settings.preset, CUSTOM_PRESET);
    }

    #[test]
    fn mpv_filter_carries_preamp_and_nonzero_bands_only() {
        let mut settings = EqualizerSettings::default().from_preset(&PRESETS[1]);
        settings.enabled = true;
        assert_eq!(
            settings.mpv_filter(),
            "lavfi=[volume=-2dB,\
             equalizer=f=60:width_type=o:width=1:g=6,\
             equalizer=f=170:width_type=o:width=1:g=5,\
             equalizer=f=310:width_type=o:width=1:g=4,\
             equalizer=f=600:width_type=o:width=1:g=2]"
        );
        settings.enabled = false;
        assert_eq!(settings.mpv_filter(), "");
    }

    #[test]
    fn fractional_and_lying_config_is_normalized() {
        let value = serde_json::json!({
            "enabled": true,
            "preset": "Rock",
            "preamp_db": 2.6,
            "bands_db": [0.4, -0.5, 99, -99],
        });
        let settings = EqualizerSettings::from_config_value(Some(&value));
        assert_eq!(settings.preamp_db, 3.0);
        assert_eq!(settings.bands_db[0], 0.0);
        assert_eq!(settings.bands_db[1], -1.0);
        assert_eq!(settings.bands_db[2], MAX_GAIN_DB);
        assert_eq!(settings.bands_db[3], MIN_GAIN_DB);
        // The curve is not Rock, so the name must not say Rock.
        assert_eq!(settings.preset, CUSTOM_PRESET);
        assert!(settings.mpv_filter().contains("volume=3dB"));
    }

    #[test]
    fn band_labels_are_spoken_friendly() {
        assert_eq!(band_label(60), "60 Hz");
        assert_eq!(band_label(1_000), "1 kHz");
        assert_eq!(band_label(16_000), "16 kHz");
    }
}
