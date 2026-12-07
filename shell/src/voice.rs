//! Call audio. The modem hands the call to the ADSP (CS voice); q6voice
//! routes it to the codec on SLIMBUS_0 and takes the mic back from it. The
//! voice front end only runs while its PCM is open, so cheip-voice holds the
//! playback and capture streams open for the length of the call.

use std::process::{Child, Command};
use std::sync::Mutex;

static HOLDER: Mutex<Option<Child>> = Mutex::new(None);

const COMMON: &[(&str, &str)] = &[
    // DSP: voice to the codec port, codec port to voice
    ("SLIMBUS_0_RX Voice Mixer CS-Voice", "1"),
    ("CS-Voice Capture Mixer SLIMBUS_0_TX", "1"),
    // Codec: the SLIMbus channels of AIF1, both ways
    ("SLIM RX1 MUX", "AIF1_PB"),
    ("SLIM RX2 MUX", "AIF1_PB"),
    ("AIF1_CAP Mixer SLIM TX1", "1"),
    ("AIF1_CAP Mixer SLIM TX2", "1"),
    ("SLIM TX1 MUX", "DEC1"),
    ("SLIM TX2 MUX", "DEC2"),
    ("RX1 Digital Volume", "84"),
    ("RX2 Digital Volume", "84"),
    ("DEC1 Volume", "84"),
    ("DEC2 Volume", "84"),
    ("ADC1 Volume", "6"),
];

const MIC_ON: &[(&str, &str)] = &[("DEC1 MUX", "ADC1"), ("DEC2 MUX", "ADC1")];
const MIC_OFF: &[(&str, &str)] = &[("DEC1 MUX", "ZERO"), ("DEC2 MUX", "ZERO")];

const EARPIECE_ON: &[(&str, &str)] = &[
    ("RX1 MIX1 INP1", "RX1"),
    ("RX1 MIX1 INP2", "RX2"),
    ("CLASS_H_DSM MUX", "RX_HPHL"),
    ("DAC1 Switch", "1"),
];
const EARPIECE_OFF: &[(&str, &str)] = &[("DAC1 Switch", "0"), ("RX1 MIX1 INP1", "ZERO"), ("RX1 MIX1 INP2", "ZERO")];

const SPEAKER_ON: &[(&str, &str)] = &[
    ("RX3 MIX1 INP1", "RX1"),
    ("RX3 MIX1 INP2", "RX2"),
    ("RX3 Digital Volume", "78"),
    ("CLASS_H_DSM MUX", "RX_SPKR"),
    ("SPK DRV Volume", "7"),
    ("SPK DAC Switch", "1"),
];
const SPEAKER_OFF: &[(&str, &str)] = &[("SPK DAC Switch", "0"), ("RX3 MIX1 INP1", "ZERO"), ("RX3 MIX1 INP2", "ZERO")];

const STOP: &[(&str, &str)] = &[
    ("SLIMBUS_0_RX Voice Mixer CS-Voice", "0"),
    ("CS-Voice Capture Mixer SLIMBUS_0_TX", "0"),
];

const BERYLLIUM_VOICE_ON: &[(&str, &str)] = &[
    ("QUAT_MI2S_RX Voice Mixer VoiceMMode1", "1"),
    ("VoiceMMode1 Capture Mixer SLIMBUS_0_TX", "1"),
    ("AIF1_CAP Mixer SLIM TX7", "1"),
    ("CDC_IF TX7 MUX", "DEC7"),
    ("ADC MUX7", "AMIC"),
    ("AMIC MUX7", "ADC3"),
    ("DEC7 Volume", "84"),
    ("ADC3 Volume", "16"),
];
const BERYLLIUM_MIC_ON: &[(&str, &str)] = &[("ADC MUX7", "AMIC"), ("AMIC MUX7", "ADC3")];
const BERYLLIUM_MIC_OFF: &[(&str, &str)] = &[("AMIC MUX7", "ZERO"), ("ADC MUX7", "ZERO")];

#[derive(Clone, Copy, PartialEq, Eq)]
enum VoiceKind {
    CsVoice,
    VoiceMMode,
}

fn voice_info_from(list: &str) -> Option<(u32, u32, VoiceKind)> {
    let (line, kind) = list
        .lines()
        .find_map(|l| {
            if l.contains("CS-Voice") {
                Some((l, VoiceKind::CsVoice))
            } else if l.contains("VoiceMMode1") {
                Some((l, VoiceKind::VoiceMMode))
            } else {
                None
            }
        })?;
    let (c, d) = line.split(':').next()?.trim().split_once('-')?;
    Some((c.parse().ok()?, d.parse().ok()?, kind))
}

/// Card and device of the voice front end, from /proc/asound/pcm
/// ("00-04: CS-Voice (*) :  : playback 1 : capture 1" or "00-04: VoiceMMode1 (*) :  : playback 1 : capture 1")
pub fn voice_pcm(list: &str) -> Option<(u32, u32)> {
    voice_info_from(list).map(|(c, d, _)| (c, d))
}

fn cset(card: u32, list: &[(&str, &str)]) {
    // one amixer for the whole list (stdin batch), so a route change is quick
    let mut script = String::new();
    for (name, val) in list {
        script.push_str(&format!("cset name='{name}' {val}\n"));
    }
    if let Ok(mut child) = Command::new("amixer")
        .args(["-q", "-c", &card.to_string(), "-s"])
        .stdin(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            let _ = stdin.write_all(script.as_bytes());
        }
        let _ = child.wait();
    }
}

fn pcm() -> Option<(u32, u32, VoiceKind)> {
    voice_info_from(&std::fs::read_to_string("/proc/asound/pcm").ok()?)
}

fn pa_route(speaker: bool) {
    let profile = if speaker {
        "Voice Call (Headphones, Mic, Speaker)"
    } else {
        "Voice Call (Earpiece, Headphones, Mic)"
    };
    let _ = Command::new("pactl")
        .args(["set-card-profile", "alsa_card.platform-sound", profile])
        .stderr(std::process::Stdio::null())
        .status();
}

fn pa_mute(on: bool) {
    let _ = Command::new("pactl")
        .args(["set-source-mute", "@DEFAULT_SOURCE@", if on { "1" } else { "0" }])
        .stderr(std::process::Stdio::null())
        .status();
}

/// Call audio on, through the earpiece or the loudspeaker. Safe to call again.
pub fn start(speaker: bool) {
    let Some((card, dev, kind)) = pcm() else {
        pa_route(speaker);
        return;
    };
    let mut h = HOLDER.lock().unwrap();
    if let Some(c) = h.as_mut() {
        if matches!(c.try_wait(), Ok(None)) {
            drop(h);
            route(speaker);
            return;
        }
    }
    match kind {
        VoiceKind::CsVoice => {
            cset(card, COMMON);
            cset(card, MIC_ON);
            cset(card, if speaker { EARPIECE_OFF } else { SPEAKER_OFF });
            cset(card, if speaker { SPEAKER_ON } else { EARPIECE_ON });
        }
        VoiceKind::VoiceMMode => {
            pa_route(speaker);
            pa_mute(false);
            cset(card, BERYLLIUM_VOICE_ON);
        }
    }
    *h = Command::new("/usr/libexec/cheip-voice").arg(format!("hw:{card},{dev}")).spawn().ok();
}

/// Earpiece or loudspeaker during the call
pub fn route(speaker: bool) {
    let Some((card, _, kind)) = pcm() else {
        pa_route(speaker);
        return;
    };
    match kind {
        VoiceKind::CsVoice => {
            if speaker {
                cset(card, EARPIECE_OFF);
                cset(card, SPEAKER_ON);
            } else {
                cset(card, SPEAKER_OFF);
                cset(card, EARPIECE_ON);
            }
        }
        VoiceKind::VoiceMMode => {
            pa_route(speaker);
            cset(card, BERYLLIUM_VOICE_ON);
        }
    }
}

pub fn mute(on: bool) {
    let Some((card, _, kind)) = pcm() else {
        pa_mute(on);
        return;
    };
    match kind {
        VoiceKind::CsVoice => cset(card, if on { MIC_OFF } else { MIC_ON }),
        VoiceKind::VoiceMMode => {
            pa_mute(on);
            cset(card, if on { BERYLLIUM_MIC_OFF } else { BERYLLIUM_MIC_ON });
        }
    }
}

pub fn stop() {
    if let Some(mut c) = HOLDER.lock().unwrap().take() {
        let _ = c.kill();
        let _ = c.wait();
    }
    let Some((card, _, kind)) = pcm() else {
        pa_mute(false);
        pa_route(true);
        return;
    };
    match kind {
        VoiceKind::CsVoice => {
            cset(card, STOP);
            cset(card, EARPIECE_OFF);
            cset(card, SPEAKER_OFF);
            cset(card, MIC_OFF);
        }
        VoiceKind::VoiceMMode => {
            pa_mute(false);
            pa_route(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_voice_pcm() {
        let l = "00-00: MultiMedia1 (*) :  : playback 1\n00-01: MultiMedia2 (*) :  : capture 1\n00-04: CS-Voice (*) :  : playback 1 : capture 1\n";
        assert_eq!(voice_pcm(l), Some((0, 4)));
        let b = "00-00: MultiMedia1 (*) :  : playback 1 : capture 1\n00-04: VoiceMMode1 (*) :  : playback 1 : capture 1\n";
        assert_eq!(voice_pcm(b), Some((0, 4)));
        assert_eq!(voice_pcm("00-00: MultiMedia1 (*) :  : playback 1\n"), None);
    }
}
