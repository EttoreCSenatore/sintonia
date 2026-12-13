//! Per-channel parametric EQ (Sonar-style): model, presets, AutoEq
//! import/export and the frequency response used to draw the curve.

use serde::{Deserialize, Serialize};

pub const BAND_COUNT: usize = 10;
pub const SAMPLE_RATE: f64 = 48_000.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterKind {
    Peaking,
    LowShelf,
    HighShelf,
    LowPass,
    HighPass,
    Notch,
}

impl FilterKind {
    pub const ALL: [FilterKind; 6] = [
        FilterKind::Peaking,
        FilterKind::LowShelf,
        FilterKind::HighShelf,
        FilterKind::LowPass,
        FilterKind::HighPass,
        FilterKind::Notch,
    ];

    /// PipeWire filter-chain builtin plugin label.
    pub fn plugin(self) -> &'static str {
        match self {
            FilterKind::Peaking => "bq_peaking",
            FilterKind::LowShelf => "bq_lowshelf",
            FilterKind::HighShelf => "bq_highshelf",
            FilterKind::LowPass => "bq_lowpass",
            FilterKind::HighPass => "bq_highpass",
            FilterKind::Notch => "bq_notch",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            FilterKind::Peaking => "Peak",
            FilterKind::LowShelf => "Low shelf",
            FilterKind::HighShelf => "High shelf",
            FilterKind::LowPass => "Low pass",
            FilterKind::HighPass => "High pass",
            FilterKind::Notch => "Notch",
        }
    }

    pub fn uses_gain(self) -> bool {
        matches!(
            self,
            FilterKind::Peaking | FilterKind::LowShelf | FilterKind::HighShelf
        )
    }

    /// AutoEq / Equalizer APO filter code.
    fn code(self) -> &'static str {
        match self {
            FilterKind::Peaking => "PK",
            FilterKind::LowShelf => "LSC",
            FilterKind::HighShelf => "HSC",
            FilterKind::LowPass => "LPQ",
            FilterKind::HighPass => "HPQ",
            FilterKind::Notch => "NO",
        }
    }

    fn from_code(code: &str) -> Option<FilterKind> {
        Some(match code.to_ascii_uppercase().as_str() {
            "PK" | "PEQ" => FilterKind::Peaking,
            "LS" | "LSC" | "LSQ" => FilterKind::LowShelf,
            "HS" | "HSC" | "HSQ" => FilterKind::HighShelf,
            "LP" | "LPQ" => FilterKind::LowPass,
            "HP" | "HPQ" => FilterKind::HighPass,
            "NO" => FilterKind::Notch,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub enabled: bool,
    pub kind: FilterKind,
    /// Centre/corner frequency in Hz, 20..=20000.
    pub freq: f32,
    /// Gain in dB, -20..=20 (peak and shelves only).
    pub gain: f32,
    /// Quality factor, 0.1..=10.
    pub q: f32,
}

impl Band {
    pub fn peak(freq: f32, gain: f32, q: f32) -> Self {
        Band {
            enabled: true,
            kind: FilterKind::Peaking,
            freq,
            gain,
            q,
        }
    }

    fn with(kind: FilterKind, freq: f32, gain: f32, q: f32) -> Self {
        Band {
            enabled: true,
            kind,
            freq,
            gain,
            q,
        }
    }

    fn clamp(mut self) -> Self {
        self.freq = self.freq.clamp(20.0, 20_000.0);
        self.gain = self.gain.clamp(-20.0, 20.0);
        self.q = self.q.clamp(0.1, 10.0);
        self
    }

    /// What actually runs: a disabled band is a transparent 0 dB peak.
    pub fn effective(&self, eq_on: bool) -> Band {
        if self.enabled && eq_on {
            self.clamp()
        } else {
            Band {
                gain: 0.0,
                kind: FilterKind::Peaking,
                ..self.clamp()
            }
        }
    }
}

/// Default (unused) band frequencies, spread over the audible range.
pub const DEFAULT_FREQS: [f32; BAND_COUNT] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChannelEq {
    pub enabled: bool,
    /// Gain before the filters, dB (negative leaves headroom for boosts).
    pub preamp: f32,
    pub bands: Vec<Band>,
}

impl Default for ChannelEq {
    fn default() -> Self {
        ChannelEq {
            enabled: true,
            preamp: 0.0,
            bands: DEFAULT_FREQS
                .iter()
                .map(|f| Band {
                    enabled: false,
                    ..Band::peak(*f, 0.0, 1.0)
                })
                .collect(),
        }
    }
}

impl ChannelEq {
    /// Always exactly BAND_COUNT bands (pads with unused bands).
    pub fn normalized(mut self) -> Self {
        self.bands.truncate(BAND_COUNT);
        let used = self.bands.len();
        for f in &DEFAULT_FREQS[used..] {
            self.bands.push(Band {
                enabled: false,
                ..Band::peak(*f, 0.0, 1.0)
            });
        }
        self.preamp = self.preamp.clamp(-30.0, 12.0);
        self
    }

    pub fn effective_bands(&self) -> Vec<Band> {
        self.bands
            .iter()
            .map(|b| b.effective(self.enabled))
            .collect()
    }

    /// Filter types in order: changing these needs a rebuilt graph.
    pub fn structure(&self) -> Vec<FilterKind> {
        self.effective_bands().iter().map(|b| b.kind).collect()
    }

    pub fn effective_preamp(&self) -> f32 {
        if self.enabled { self.preamp } else { 0.0 }
    }

    pub fn is_flat(&self) -> bool {
        self.effective_preamp() == 0.0
            && self
                .effective_bands()
                .iter()
                .all(|b| b.gain == 0.0 && b.kind == FilterKind::Peaking)
    }

    /// Combined response in dB at `freq` Hz (what the curve shows).
    pub fn response_db(&self, freq: f64) -> f64 {
        let w = 2.0 * std::f64::consts::PI * freq / SAMPLE_RATE;
        self.effective_preamp() as f64
            + self
                .effective_bands()
                .iter()
                .map(|b| biquad_db(b, w))
                .sum::<f64>()
    }

    /// Parse AutoEq / Equalizer APO "ParametricEQ.txt" text.
    pub fn from_autoeq(text: &str) -> Result<ChannelEq, String> {
        let mut eq = ChannelEq {
            enabled: true,
            preamp: 0.0,
            bands: Vec::new(),
        };
        let mut skipped = 0;
        for line in text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let words: Vec<&str> = line.split_whitespace().collect();
            if words[0].eq_ignore_ascii_case("preamp:") {
                eq.preamp = words
                    .get(1)
                    .and_then(|v| v.parse().ok())
                    .ok_or("bad Preamp line")?;
                continue;
            }
            if !words[0].eq_ignore_ascii_case("filter")
                && !words[0].to_ascii_lowercase().starts_with("filter")
            {
                continue;
            }
            // Filter 1: ON PK Fc 105 Hz Gain 7.0 dB Q 0.70
            let on = words.iter().any(|w| w.eq_ignore_ascii_case("ON"));
            let kind = words.iter().find_map(|w| FilterKind::from_code(w));
            let value_after = |key: &str| -> Option<f32> {
                let i = words.iter().position(|w| w.eq_ignore_ascii_case(key))?;
                words.get(i + 1)?.parse().ok()
            };
            let (Some(kind), Some(freq)) = (kind, value_after("Fc")) else {
                skipped += 1;
                continue;
            };
            if eq.bands.len() == BAND_COUNT {
                return Err(format!(
                    "more than {BAND_COUNT} filters; Sintonia has {BAND_COUNT} bands per channel"
                ));
            }
            let gain = value_after("Gain").unwrap_or(0.0);
            let q = value_after("Q").unwrap_or(0.707);
            eq.bands.push(
                Band {
                    enabled: on,
                    ..Band::with(kind, freq, gain, q)
                }
                .clamp(),
            );
        }
        if eq.bands.is_empty() {
            return Err(if skipped > 0 {
                "no supported filters found".into()
            } else {
                "no filters found".into()
            });
        }
        Ok(eq.normalized())
    }

    pub fn to_autoeq(&self) -> String {
        let mut out = format!("Preamp: {:.1} dB\n", self.preamp);
        for (i, b) in self.bands.iter().enumerate() {
            out += &format!(
                "Filter {}: {} {} Fc {:.0} Hz Gain {:.1} dB Q {:.2}\n",
                i + 1,
                if b.enabled { "ON" } else { "OFF" },
                b.kind.code(),
                b.freq,
                b.gain,
                b.q
            );
        }
        out
    }
}

/// RBJ cookbook biquad magnitude in dB at normalized angular frequency `w`.
fn biquad_db(b: &Band, w: f64) -> f64 {
    let (f0, gain, q) = (b.freq as f64, b.gain as f64, b.q as f64);
    let a = 10f64.powf(gain / 40.0);
    let w0 = 2.0 * std::f64::consts::PI * f0 / SAMPLE_RATE;
    let (sn, cs) = w0.sin_cos();
    let alpha = sn / (2.0 * q);
    let (b0, b1, b2, a0, a1, a2) = match b.kind {
        FilterKind::Peaking => (
            1.0 + alpha * a,
            -2.0 * cs,
            1.0 - alpha * a,
            1.0 + alpha / a,
            -2.0 * cs,
            1.0 - alpha / a,
        ),
        FilterKind::LowShelf => {
            let k = 2.0 * a.sqrt() * alpha;
            (
                a * ((a + 1.0) - (a - 1.0) * cs + k),
                2.0 * a * ((a - 1.0) - (a + 1.0) * cs),
                a * ((a + 1.0) - (a - 1.0) * cs - k),
                (a + 1.0) + (a - 1.0) * cs + k,
                -2.0 * ((a - 1.0) + (a + 1.0) * cs),
                (a + 1.0) + (a - 1.0) * cs - k,
            )
        }
        FilterKind::HighShelf => {
            let k = 2.0 * a.sqrt() * alpha;
            (
                a * ((a + 1.0) + (a - 1.0) * cs + k),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * cs),
                a * ((a + 1.0) + (a - 1.0) * cs - k),
                (a + 1.0) - (a - 1.0) * cs + k,
                2.0 * ((a - 1.0) - (a + 1.0) * cs),
                (a + 1.0) - (a - 1.0) * cs - k,
            )
        }
        FilterKind::LowPass => (
            (1.0 - cs) / 2.0,
            1.0 - cs,
            (1.0 - cs) / 2.0,
            1.0 + alpha,
            -2.0 * cs,
            1.0 - alpha,
        ),
        FilterKind::HighPass => (
            (1.0 + cs) / 2.0,
            -(1.0 + cs),
            (1.0 + cs) / 2.0,
            1.0 + alpha,
            -2.0 * cs,
            1.0 - alpha,
        ),
        FilterKind::Notch => (1.0, -2.0 * cs, 1.0, 1.0 + alpha, -2.0 * cs, 1.0 - alpha),
    };
    // |H(e^jw)| with z^-1 = e^-jw
    let (c1, s1, c2, s2) = (w.cos(), w.sin(), (2.0 * w).cos(), (2.0 * w).sin());
    let num = (b0 + b1 * c1 + b2 * c2).powi(2) + (b1 * s1 + b2 * s2).powi(2);
    let den = (a0 + a1 * c1 + a2 * c2).powi(2) + (a1 * s1 + a2 * s2).powi(2);
    10.0 * (num / den).max(1e-20).log10()
}

/// AutoEq correction for the Arctis Nova 7 (Rtings measurement, B&K 5128
/// target). From github.com/jaakkopasanen/AutoEq, MIT licence.
pub const NOVA7_AUTOEQ: &str = "Preamp: -4.9 dB
Filter 1: ON LSC Fc 105 Hz Gain -3.0 dB Q 0.70
Filter 2: ON PK Fc 142 Hz Gain -5.7 dB Q 0.93
Filter 3: ON PK Fc 331 Hz Gain 5.8 dB Q 1.51
Filter 4: ON PK Fc 9150 Hz Gain -4.9 dB Q 0.89
Filter 5: ON PK Fc 4496 Hz Gain 6.1 dB Q 2.79
Filter 6: ON HSC Fc 10000 Hz Gain 4.7 dB Q 0.70
Filter 7: ON PK Fc 9662 Hz Gain -2.3 dB Q 2.50
Filter 8: ON PK Fc 1814 Hz Gain 1.2 dB Q 2.37
Filter 9: ON PK Fc 650 Hz Gain -1.3 dB Q 3.63
Filter 10: ON PK Fc 57 Hz Gain 1.0 dB Q 4.43
";

/// Built-in presets, shown for every channel.
pub fn builtin_presets() -> Vec<(&'static str, ChannelEq)> {
    use FilterKind::*;
    let eq = |preamp: f32, bands: Vec<Band>| {
        ChannelEq {
            enabled: true,
            preamp,
            bands,
        }
        .normalized()
    };
    vec![
        ("Flat", ChannelEq::default()),
        (
            "Nova 7 correction (AutoEq)",
            ChannelEq::from_autoeq(NOVA7_AUTOEQ).expect("bundled preset"),
        ),
        (
            "Bass boost",
            eq(-5.0, vec![Band::with(LowShelf, 105.0, 6.0, 0.7)]),
        ),
        (
            "Footsteps (FPS)",
            eq(
                -5.0,
                vec![
                    Band::with(LowShelf, 120.0, -4.0, 0.7),
                    Band::peak(2000.0, 3.0, 1.0),
                    Band::peak(4000.0, 5.0, 1.2),
                    Band::peak(6500.0, 2.0, 1.4),
                    Band::with(HighShelf, 10000.0, -2.0, 0.7),
                ],
            ),
        ),
        (
            "Immersion",
            eq(
                -4.0,
                vec![
                    Band::with(LowShelf, 80.0, 4.0, 0.7),
                    Band::peak(3000.0, -1.0, 1.0),
                    Band::with(HighShelf, 10000.0, 3.0, 0.7),
                ],
            ),
        ),
        (
            "Voice clarity",
            eq(
                -4.0,
                vec![
                    Band::with(HighPass, 100.0, 0.0, 0.7),
                    Band::peak(250.0, -2.0, 1.0),
                    Band::peak(3000.0, 4.0, 1.0),
                    Band::peak(5000.0, 2.0, 1.2),
                    Band::with(LowPass, 12000.0, 0.0, 0.7),
                ],
            ),
        ),
        (
            "Music (V-shape)",
            eq(
                -4.0,
                vec![
                    Band::with(LowShelf, 100.0, 4.0, 0.7),
                    Band::peak(1000.0, -2.0, 0.8),
                    Band::with(HighShelf, 8000.0, 3.0, 0.7),
                ],
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bundled_autoeq_profile() {
        let eq = ChannelEq::from_autoeq(NOVA7_AUTOEQ).unwrap();
        assert_eq!(eq.preamp, -4.9);
        assert_eq!(eq.bands.len(), BAND_COUNT);
        assert_eq!(
            eq.bands[0],
            Band::with(FilterKind::LowShelf, 105.0, -3.0, 0.7)
        );
        assert_eq!(eq.bands[5].kind, FilterKind::HighShelf);
        // Round trip through the text format.
        assert_eq!(ChannelEq::from_autoeq(&eq.to_autoeq()).unwrap(), eq);
    }

    #[test]
    fn rejects_garbage_and_too_many_filters() {
        assert!(ChannelEq::from_autoeq("hello").is_err());
        let many: String = (1..=11)
            .map(|i| format!("Filter {i}: ON PK Fc 1000 Hz Gain 1 dB Q 1\n"))
            .collect();
        assert!(ChannelEq::from_autoeq(&many).is_err());
    }

    #[test]
    fn response_matches_filter_gains() {
        let mut eq = ChannelEq::default();
        assert!(eq.is_flat());
        assert!(eq.response_db(1000.0).abs() < 1e-9);
        eq.bands[5] = Band::peak(1000.0, 6.0, 1.0);
        assert!((eq.response_db(1000.0) - 6.0).abs() < 0.01);
        assert!(eq.response_db(100.0).abs() < 0.5);
        eq.preamp = -3.0;
        assert!((eq.response_db(1000.0) - 3.0).abs() < 0.01);
        // Turning the EQ off makes it transparent, and every band a peak.
        eq.enabled = false;
        assert!(eq.is_flat() && eq.structure().iter().all(|k| *k == FilterKind::Peaking));
    }

    #[test]
    fn presets_are_full_and_sane() {
        for (name, eq) in builtin_presets() {
            assert_eq!(eq.bands.len(), BAND_COUNT, "{name}");
            let peak = (20..20000)
                .step_by(50)
                .map(|f| eq.response_db(f as f64))
                .fold(f64::MIN, f64::max);
            assert!(peak < 6.5, "{name} boosts {peak:.1} dB: lower its preamp");
        }
    }
}
