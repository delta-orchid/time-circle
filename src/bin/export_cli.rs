use std::env;
use std::fs;
use std::path::Path;
use serde::Deserialize;
use time_circle::theory::{Progression, FormPreset, PitchClass, mutate_progression, mutate_turnaround};
use time_circle::arranger::{
    ArrangerSettings, ChordInstrument, ChordCompingStyle, BassInstrument, BassStyle,
    DrumBeatPreset, DrumKit, PercussionInstrument
};
use time_circle::midi_export::export_smf_file;

#[derive(Deserialize, Debug)]
struct ExportConfig {
    key: String,
    preset: String,
    bpm: f32,
    swing_ratio: f32,
    choruses: usize,
    #[serde(default = "default_chord_style")]
    chord_style: String,
    #[serde(default = "default_bass_style")]
    bass_style: String,
    #[serde(default = "default_drum_preset")]
    drum_preset: String,
    #[serde(default = "default_drum_kit")]
    drum_kit: String,
    #[serde(default)]
    spice: Option<f32>,
    #[serde(default)]
    turnaround: bool,
    output_path: String,
}

fn default_chord_style() -> String { "CharlestonSyncopated".to_string() }
fn default_bass_style() -> String { "WalkingBass".to_string() }
fn default_drum_preset() -> String { "JazzBluesSwing".to_string() }
fn default_drum_kit() -> String { "JazzKit".to_string() }

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: export_cli <config_json_path_or_string>");
        std::process::exit(1);
    }

    let input = &args[1];
    let config: ExportConfig = if Path::new(input).exists() {
        let content = fs::read_to_string(input)?;
        serde_json::from_str(&content)?
    } else {
        serde_json::from_str(input)?
    };

    let key = PitchClass::from_name(&config.key)
        .ok_or_else(|| format!("Invalid key name: {}", config.key))?;

    let preset = FormPreset::from_identifier_or_name(&config.preset)
        .ok_or_else(|| format!("Invalid form preset: {}", config.preset))?;

    let mut prog = Progression::new_preset(key, preset);

    if let Some(spice) = config.spice {
        if spice > 0.0 {
            mutate_progression(&mut prog, spice);
        }
    }

    if config.turnaround {
        mutate_turnaround(&mut prog);
    }

    let chord_style = match config.chord_style.as_str() {
        "FreddieGreenFour" => ChordCompingStyle::FreddieGreenFour,
        "ChicagoShuffleChops" => ChordCompingStyle::ChicagoShuffleChops,
        "SustainedPads" => ChordCompingStyle::SustainedPads,
        _ => ChordCompingStyle::CharlestonSyncopated,
    };

    let bass_style = match config.bass_style.as_str() {
        "RootFifthTwoFeel" | "TwoFeel" => BassStyle::RootFifthTwoFeel,
        "ShuffleBoogie" => BassStyle::ShuffleBoogie,
        _ => BassStyle::WalkingBass,
    };

    let drum_preset = match config.drum_preset.as_str() {
        "ChicagoShuffle" => DrumBeatPreset::ChicagoShuffle,
        "Slow12_8Blues" => DrumBeatPreset::Slow12_8Blues,
        _ => DrumBeatPreset::JazzBluesSwing,
    };

    let drum_kit = match config.drum_kit.as_str() {
        "BrushKit" | "JazzBrushes" => DrumKit::JazzBrushes,
        _ => DrumKit::StandardAcoustic,
    };

    let settings = ArrangerSettings {
        chord_instrument: ChordInstrument::GrandPiano,
        chord_style,
        chord_volume: 0.85,
        chord_enabled: true,

        bass_instrument: BassInstrument::UprightBass,
        bass_style,
        bass_volume: 0.90,
        bass_enabled: true,

        drum_preset,
        drum_kit,
        percussion_inst: PercussionInstrument::None,
        percussion_volume: 0.0,
        drum_volume: 0.85,
        drum_enabled: true,
        turnaround_drum_fill: true,

        swing_ratio: config.swing_ratio,
        bpm: config.bpm,
    };

    if let Some(parent) = Path::new(&config.output_path).parent() {
        fs::create_dir_all(parent)?;
    }

    export_smf_file(&config.output_path, &prog, &settings, config.choruses)?;
    println!("SUCCESS: {}", config.output_path);

    Ok(())
}
