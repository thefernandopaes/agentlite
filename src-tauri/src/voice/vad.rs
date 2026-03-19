#![allow(dead_code)]
/// Energy-based Voice Activity Detection.
/// Analyzes audio samples to detect speech vs silence.

const SILENCE_THRESHOLD: f32 = 0.02;
const SPEECH_THRESHOLD: f32 = 0.04;
const SILENCE_DURATION_MS: u64 = 2000;
const MIN_SPEECH_DURATION_MS: u64 = 300;

#[derive(Debug, Clone, PartialEq)]
pub enum VadState {
    Silence,
    Speech,
}

pub struct VoiceActivityDetector {
    state: VadState,
    silence_start_ms: u64,
    speech_start_ms: u64,
    current_time_ms: u64,
    sample_rate: u32,
}

impl VoiceActivityDetector {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            state: VadState::Silence,
            silence_start_ms: 0,
            speech_start_ms: 0,
            current_time_ms: 0,
            sample_rate,
        }
    }

    /// Process a chunk of audio samples (f32, mono, normalized -1..1).
    /// Returns true if speech just ended (indicating we should stop recording).
    pub fn process_chunk(&mut self, samples: &[f32]) -> bool {
        let chunk_duration_ms = (samples.len() as u64 * 1000) / self.sample_rate as u64;
        self.current_time_ms += chunk_duration_ms;

        let energy = calculate_rms(samples);

        match self.state {
            VadState::Silence => {
                if energy > SPEECH_THRESHOLD {
                    self.state = VadState::Speech;
                    self.speech_start_ms = self.current_time_ms;
                }
                false
            }
            VadState::Speech => {
                if energy < SILENCE_THRESHOLD {
                    if self.silence_start_ms == 0 {
                        self.silence_start_ms = self.current_time_ms;
                    }

                    let silence_duration = self.current_time_ms - self.silence_start_ms;
                    let speech_duration = self.current_time_ms - self.speech_start_ms;

                    if silence_duration >= SILENCE_DURATION_MS
                        && speech_duration >= MIN_SPEECH_DURATION_MS
                    {
                        self.state = VadState::Silence;
                        self.silence_start_ms = 0;
                        return true; // Speech ended
                    }
                } else {
                    self.silence_start_ms = 0;
                }
                false
            }
        }
    }

    pub fn state(&self) -> &VadState {
        &self.state
    }

    pub fn reset(&mut self) {
        self.state = VadState::Silence;
        self.silence_start_ms = 0;
        self.speech_start_ms = 0;
        self.current_time_ms = 0;
    }
}

/// Calculate Root Mean Square energy of audio samples
fn calculate_rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_silence_detection() {
        let mut vad = VoiceActivityDetector::new(16000);
        let silence = vec![0.001f32; 1600]; // 100ms of near-silence
        assert!(!vad.process_chunk(&silence));
        assert_eq!(*vad.state(), VadState::Silence);
    }

    #[test]
    fn test_speech_detection() {
        let mut vad = VoiceActivityDetector::new(16000);
        let speech = vec![0.1f32; 1600]; // 100ms of "speech"
        assert!(!vad.process_chunk(&speech));
        assert_eq!(*vad.state(), VadState::Speech);
    }

    #[test]
    fn test_speech_end_after_silence() {
        let mut vad = VoiceActivityDetector::new(16000);

        // Speech
        let speech = vec![0.1f32; 8000]; // 500ms
        vad.process_chunk(&speech);
        assert_eq!(*vad.state(), VadState::Speech);

        // Process silence in 500ms chunks to simulate real usage
        let silence_chunk = vec![0.001f32; 8000]; // 500ms
        let mut ended = false;
        for _ in 0..6 {
            // 6 * 500ms = 3000ms > SILENCE_DURATION_MS (2000ms)
            if vad.process_chunk(&silence_chunk) {
                ended = true;
                break;
            }
        }
        assert!(ended);
        assert_eq!(*vad.state(), VadState::Silence);
    }
}
