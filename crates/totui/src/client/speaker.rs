//! The desktop client's loudspeaker: SDL's own audio, with a mixer of a few lines, so that no further library is needed.
//!
//! The device is opened at the first sound. Where there is none, or it fails, the game goes on in silence and says so once.

use std::sync::Arc;

use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};

use super::music::Piece;
use super::sound::SoundCue;
use crate::sounds::Pcm;

const RATE: i32 = 44_100;
/// So many are heard at once, as in the original (`0x59490b`); a new one waits for nobody and is left out.
const VOICES: usize = 5;
/// The sum never gets louder than this: it is turned down at once, and up again within about a third of a second.
const CEILING: f32 = 0.95;
const RECOVERY: f32 = 0.000_2;

struct Voice {
    pcm: Arc<Pcm>,
    /// Frames of the device until it begins.
    wait: u64,
    /// Where in the sound it is, in frames of its own.
    at: f64,
    /// It begins again at its end, until it is taken away.
    again: bool,
}

/// A piece of music, decoded as it plays.
struct Playing {
    reader: nanomp3::Reader<std::io::Cursor<Vec<u8>>, f32>,
    stereo: bool,
    /// Decoded and not yet played, and how much of it is.
    block: Vec<f32>,
    used: usize,
    /// The frames before and after the moment, and how far it is between them.
    around: [[f32; 2]; 2],
    part: f64,
    step: f64,
    gain: f32,
    over: bool,
}

impl Playing {
    fn new(bytes: Vec<u8>, rate: f64) -> Option<Self> {
        let reader = nanomp3::Reader::<_, f32>::new(std::io::Cursor::new(bytes)).ok()?;
        let own = reader.sample_rate();
        (8000..=96_000).contains(&own).then(|| Self {
            stereo: reader.channels() == Some(nanomp3::Channels::Stereo),
            reader,
            block: Vec::new(),
            used: 0,
            around: [[0.; 2]; 2],
            part: 1.,
            step: f64::from(own) / rate,
            gain: 0.,
            over: false,
        })
    }

    fn sample(&mut self) -> Option<f32> {
        if self.used == self.block.len() {
            self.block.resize(2304, 0.);
            let read = self.reader.read(&mut self.block).unwrap_or(0);
            self.block.truncate(read);
            self.used = 0;
        }
        let sample = self.block.get(self.used).copied()?;
        self.used += 1;
        Some(sample)
    }

    fn add_to(&mut self, out: &mut [f32]) {
        for pair in out.as_chunks_mut::<2>().0 {
            while self.part >= 1. {
                self.part -= 1.;
                let left = self.sample();
                let right = if self.stereo { self.sample() } else { left };
                let (Some(left), Some(right)) = (left, right) else {
                    self.over = true;
                    return;
                };
                self.around = [self.around[1], [left, right]];
            }
            let part = self.part as f32;
            for (c, out) in pair.iter_mut().enumerate() {
                let [here, next] = [self.around[0][c], self.around[1][c]];
                *out += (here + (next - here) * part) * self.gain;
            }
            self.part += self.step;
        }
    }
}

struct Mixer {
    music: Option<Playing>,
    voices: Vec<Voice>,
    gain: f32,
    /// How far the sum is turned down just now, 1 for not at all.
    held: f32,
    /// Frames of the device in a second.
    rate: f64,
}

impl Mixer {
    fn add(&mut self, pcm: Arc<Pcm>, after: u32) {
        if self.voices.iter().filter(|v| !v.again).count() < VOICES {
            self.voice(pcm, after, false);
        }
    }

    fn voice(&mut self, pcm: Arc<Pcm>, after: u32, again: bool) {
        let wait = (f64::from(after) / 1000. * self.rate) as u64;
        self.voices.push(Voice {
            pcm,
            wait,
            at: 0.,
            again,
        });
    }
}

impl AudioCallback for Mixer {
    type Channel = f32;

    /// Two channels in turn.
    fn callback(&mut self, out: &mut [f32]) {
        out.fill(0.);
        for voice in &mut self.voices {
            let channels = usize::from(voice.pcm.channels);
            let samples = &voice.pcm.samples;
            let last = samples.len() / channels;
            let step = f64::from(voice.pcm.rate) / self.rate;
            for pair in out.as_chunks_mut::<2>().0 {
                if voice.wait > 0 {
                    voice.wait -= 1;
                    continue;
                }
                if voice.again && voice.at >= last as f64 {
                    voice.at -= last as f64;
                }
                let frame = voice.at as usize;
                if frame >= last {
                    break;
                }
                let part = (voice.at - frame as f64) as f32;
                for (c, out) in pair.iter_mut().enumerate() {
                    let c = c.min(channels - 1);
                    let sample = |frame: usize| f32::from(samples[frame * channels + c]) / 32768.;
                    let here = sample(frame);
                    let next = sample((frame + 1).min(last - 1));
                    *out += (here + (next - here) * part) * self.gain;
                }
                voice.at += step;
            }
        }
        if let Some(music) = self.music.as_mut().filter(|m| !m.over) {
            music.add_to(out);
        }
        for pair in out.as_chunks_mut::<2>().0 {
            let peak = pair[0].abs().max(pair[1].abs());
            self.held += (1. - self.held) * RECOVERY;
            if peak * self.held > CEILING {
                self.held = CEILING / peak;
            }
            pair.iter_mut().for_each(|sample| *sample *= self.held);
        }
        self.voices.retain(|v| {
            v.again || (v.at as usize) < v.pcm.samples.len() / usize::from(v.pcm.channels)
        });
    }
}

pub(super) struct Speaker {
    sdl: sdl2::Sdl,
    device: Option<AudioDevice<Mixer>>,
    failed: bool,
    heard: u64,
    /// The number of what goes on and on.
    drums: Option<u64>,
    /// The number of the piece that plays.
    piece: Option<u64>,
}

impl Speaker {
    pub(super) fn new(sdl: &sdl2::Sdl) -> Self {
        Self {
            sdl: sdl.clone(),
            device: None,
            failed: false,
            heard: 0,
            drums: None,
            piece: None,
        }
    }

    fn open(&self) -> Result<AudioDevice<Mixer>, String> {
        let wanted = AudioSpecDesired {
            freq: Some(RATE),
            channels: Some(2),
            samples: Some(1024),
        };
        let audio = self.sdl.audio()?;
        let device = audio.open_playback(None, &wanted, |spec| Mixer {
            music: None,
            voices: Vec::new(),
            gain: 0.,
            held: 1.,
            rate: f64::from(spec.freq.max(1)),
        })?;
        device.resume();
        Ok(device)
    }

    /// Plays the cues above the last one heard. The first time that it cannot, it says why.
    pub(super) fn hear(
        &mut self,
        cues: &[SoundCue],
        drums: Option<&SoundCue>,
        volume: u8,
        mut sound: impl FnMut(&str) -> Option<Arc<Pcm>>,
    ) -> Option<String> {
        let heard = self.heard;
        self.heard = cues.iter().map(|c| c.serial).fold(heard, u64::max);
        // Whoever asks for the test sound has perhaps mended something.
        let again = |c: &SoundCue| c.serial > heard && c.name == super::sound::TONE;
        if self.failed && !cues.iter().any(again) {
            return None;
        }
        self.failed = false;
        let gain = (f32::from(volume) / 10.).powi(2);
        let fresh = cues.iter().filter(|c| c.serial > heard && volume > 0);
        let fresh: Vec<_> = fresh
            .filter_map(|c| Some((sound(&c.name)?, c.after)))
            .collect();
        let drums = drums.filter(|_| volume > 0);
        let change = drums.map(|d| d.serial) != self.drums;
        let drums = drums.filter(|_| change);
        let beat = drums.and_then(|d| Some((sound(&d.name)?, d.after)));
        if self.device.is_none() {
            if fresh.is_empty() && beat.is_none() {
                return None;
            }
            match self.open() {
                Ok(device) => self.device = Some(device),
                Err(why) => {
                    self.failed = true;
                    return Some(advice(&why, std::path::Path::new("/mnt/wslg").exists()));
                }
            }
        }
        let mut mixer = self.device.as_mut()?.lock();
        mixer.gain = gain;
        if change {
            self.drums = drums.map(|d| d.serial);
            mixer.voices.retain(|v| !v.again);
            if let Some((pcm, after)) = beat {
                mixer.voice(pcm, after, true);
            }
        }
        for (pcm, after) in fresh {
            mixer.add(pcm, after);
        }
        None
    }
}

impl Speaker {
    /// Plays the piece that the client names. Gives back its number when it is over, with `true` if it could not be played; or
    /// why nothing can be heard.
    pub(super) fn music(
        &mut self,
        piece: Option<&Piece>,
        volume: u8,
        bytes: impl FnOnce(&str) -> Option<Vec<u8>>,
    ) -> Option<Result<(u64, bool), String>> {
        let piece = piece.filter(|_| volume > 0 && !self.failed);
        if self.device.is_none() {
            piece?;
            match self.open() {
                Ok(device) => self.device = Some(device),
                Err(why) => {
                    self.failed = true;
                    let wsl = std::path::Path::new("/mnt/wslg").exists();
                    return Some(Err(advice(&why, wsl)));
                }
            }
        }
        let new = piece.map(|p| p.serial) != self.piece;
        // Read before the device is held up.
        let bytes = piece.filter(|_| new).and_then(|p| bytes(&p.name));
        let mut mixer = self.device.as_mut()?.lock();
        if new {
            self.piece = piece.map(|p| p.serial);
            let rate = mixer.rate;
            mixer.music = bytes.and_then(|bytes| Playing::new(bytes, rate));
        }
        let serial = self.piece?;
        match &mut mixer.music {
            None => Some(Ok((serial, true))),
            Some(music) => {
                music.gain = (f32::from(volume) / 10.).powi(2);
                music.over.then_some(Ok((serial, false)))
            }
        }
    }
}

/// What the person can do about it. `wsl`: Linux within Windows, where sound goes through a PulseAudio server of Windows'.
fn advice(why: &str, wsl: bool) -> String {
    let why = why.trim().trim_end_matches('.');
    if wsl {
        format!("No sound ({why}). Try: sudo apt install libpulse0, then \"wsl --shutdown\" in Windows; or the browser version.")
    } else {
        format!("No sound ({why}). Game > Game Options has a test sound, which tries again.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mixer() -> Mixer {
        Mixer {
            music: None,
            voices: Vec::new(),
            gain: 1.,
            held: 1.,
            rate: 44_100.,
        }
    }

    fn pcm(rate: u32, channels: u16, samples: &[i16]) -> Arc<Pcm> {
        Arc::new(Pcm {
            rate,
            channels,
            samples: samples.to_vec(),
        })
    }

    #[test]
    fn sounds_are_brought_to_the_devices_rate_and_added_up() {
        let mut m = mixer();
        // Half the rate: each sample lasts two frames, with one between.
        m.add(pcm(22_050, 1, &[16_384, 0]), 0);
        m.add(pcm(44_100, 2, &[8192, -8192]), 0);
        let mut out = [9.; 12];
        m.callback(&mut out);
        assert_eq!(out[..4], [0.75, 0.25, 0.25, 0.25]);
        assert_eq!(out[4..], [0.; 8]);
        assert!(m.voices.is_empty(), "both are over");
    }

    #[test]
    fn five_loud_ones_stay_below_the_ceiling_and_the_sixth_is_left_out() {
        let mut m = mixer();
        for _ in 0..12 {
            m.add(pcm(44_100, 1, &[-32_768; 4]), 0);
        }
        assert_eq!(m.voices.len(), VOICES);
        let mut out = [0.; 4];
        m.callback(&mut out);
        let peak = |out: &[f32]| out.iter().fold(0f32, |p, s| p.max(s.abs()));
        assert!((0.94..=CEILING + 1e-6).contains(&peak(&out)), "{out:?}");
        assert_eq!(m.voices.len(), VOICES, "they go on at the next call");
        m.callback(&mut out);
        assert!(m.voices.is_empty());
        // One that is not loud is as it was again, a while later.
        m.callback(&mut vec![0.; 200_000]);
        m.add(pcm(44_100, 1, &[16_384; 2]), 0);
        m.callback(&mut out);
        assert!((peak(&out) - 0.5).abs() < 0.001, "{out:?}");
    }

    #[test]
    fn drums_go_on_beside_the_five_until_they_are_taken_away() {
        let mut m = mixer();
        m.voice(pcm(44_100, 1, &[8192, 16_384, 0]), 0, true);
        for _ in 0..6 {
            m.add(pcm(44_100, 1, &[0; 2]), 0);
        }
        assert_eq!(m.voices.len(), VOICES + 1);
        let mut out = [0.; 14];
        m.callback(&mut out);
        let left: Vec<f32> = out.iter().step_by(2).copied().collect();
        assert_eq!(left, [0.25, 0.5, 0., 0.25, 0.5, 0., 0.25]);
        assert_eq!(m.voices.len(), 1);
    }

    /// A quarter of a second of 440 Hz, made for this test.
    #[test]
    fn a_piece_is_brought_to_the_devices_rate_and_ends() {
        let tone = include_bytes!("tests/data/tone.mp3").to_vec();
        let mut m = mixer();
        let mut music = Playing::new(tone.clone(), m.rate).unwrap();
        music.gain = 0.5;
        m.music = Some(music);
        let mut out = vec![0.; 2 * 44_100];
        m.callback(&mut out);
        assert!(m.music.as_ref().unwrap().over);
        let left: Vec<f32> = out.iter().step_by(2).copied().collect();
        let heard = left.iter().rposition(|s| s.abs() > 0.01).unwrap();
        assert!(
            (10_000..=12_500).contains(&heard),
            "a quarter of a second: {heard}"
        );
        let middle = &left[2205..2205 + 4410];
        let turns = middle
            .windows(2)
            .filter(|w| w[0] < 0. && w[1] >= 0.)
            .count();
        assert!((43..=45).contains(&turns), "440 Hz: {turns} in a tenth");
        let right: Vec<f32> = out.iter().skip(1).step_by(2).copied().collect();
        assert_eq!(left, right, "one channel on both sides");
        // The sum with the sounds has the same ceiling.
        let mut music = Playing::new(tone.clone(), m.rate).unwrap();
        music.gain = 20.;
        m.music = Some(music);
        m.callback(&mut out);
        assert!(out.iter().all(|s| s.abs() <= CEILING + 1e-6));
        for bad in [Vec::new(), b"no music at all".to_vec(), vec![0xFF; 5000]] {
            assert!(Playing::new(bad, 44_100.).is_none_or(|mut p| {
                p.add_to(&mut vec![0.; 200_000]);
                p.over
            }));
        }
        // A file cut short, or spoilt in the middle, comes to an end as well.
        let mut spoilt = tone;
        spoilt[700..900].fill(0x55);
        spoilt.truncate(1200);
        let mut music = Playing::new(spoilt, 44_100.).unwrap();
        music.add_to(&mut vec![0.; 200_000]);
        assert!(music.over);
    }

    #[test]
    fn the_advice_names_what_wsl_needs() {
        let said = advice("dsp: No such audio device.", true);
        assert!(said.starts_with("No sound (dsp: No such audio device). Try: sudo apt"));
        assert!(said.len() <= 160 && !advice("x", false).contains("apt"));
    }

    #[test]
    fn one_can_wait_across_calls() {
        let mut m = mixer();
        m.add(pcm(44_100, 1, &[16_384]), 1);
        let mut out = vec![0.; 80];
        m.callback(&mut out);
        assert!(out.iter().all(|s| *s == 0.));
        m.callback(&mut out);
        let at = out.iter().position(|s| *s != 0.);
        assert_eq!(at, Some((44 - 40) * 2), "after one thousandth of a second");
    }
}
