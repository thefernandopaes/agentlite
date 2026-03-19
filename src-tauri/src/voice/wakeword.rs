use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::AppHandle;

/// Wake word detector state.
///
/// In production this would use Picovoice Porcupine for local wake word detection.
/// Porcupine processes audio entirely on-device and only triggers on the exact
/// wake phrase ("Hey Agent"). No audio is ever sent to any server.
///
/// Architecture:
/// 1. When enabled, a background thread captures mic audio in 512-sample frames
/// 2. Each frame is fed to the Porcupine engine
/// 3. On detection → emit event to show floating orb (same as hotkey press)
/// 4. Mic stays open but only the wake word engine processes audio
/// 5. Once orb appears, normal STT takes over; wake word pauses until orb hides
pub struct WakeWordDetector {
    running: Arc<AtomicBool>,
    enabled: Arc<AtomicBool>,
}

impl WakeWordDetector {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            enabled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Check if Porcupine is available on this system
    pub fn is_available() -> bool {
        // Porcupine requires the native library to be present.
        // In a real build, check for the porcupine shared library
        // in the app's resource directory.
        false // Placeholder — set to true when Porcupine is bundled
    }

    /// Enable wake word detection. Starts the background listener.
    pub fn enable(&self, app: &AppHandle) -> Result<(), String> {
        if !Self::is_available() {
            return Err(
                "Wake word detection is not available. \
                 The Picovoice Porcupine library needs to be installed. \
                 You can still use the keyboard shortcut (Ctrl+Shift+A) to activate AgentLite."
                    .to_string(),
            );
        }

        if self.running.load(Ordering::SeqCst) {
            return Ok(()); // Already running
        }

        self.enabled.store(true, Ordering::SeqCst);
        self.running.store(true, Ordering::SeqCst);

        let running = self.running.clone();
        let app_handle = app.clone();

        // Spawn the wake word listener thread
        std::thread::spawn(move || {
            Self::listen_loop(running, app_handle);
        });

        Ok(())
    }

    /// Disable wake word detection. Stops the background listener and releases mic.
    pub fn disable(&self) {
        self.enabled.store(false, Ordering::SeqCst);
        self.running.store(false, Ordering::SeqCst);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// The background listening loop.
    /// In production, this would:
    /// 1. Open the default audio input device at 16kHz mono
    /// 2. Read 512-sample frames
    /// 3. Feed each frame to Porcupine::process()
    /// 4. On keyword detection (index >= 0), emit the toggle_floating event
    fn listen_loop(running: Arc<AtomicBool>, app: AppHandle) {
        // Placeholder implementation.
        // When Picovoice Porcupine is integrated:
        //
        // let porcupine = PorcupineBuilder::new_with_keywords(
        //     access_key,
        //     &[BuiltinKeyword::Custom("Hey Agent")]
        // ).init().expect("Failed to init Porcupine");
        //
        // let recorder = PvRecorder::new(porcupine.frame_length()).init()
        //     .expect("Failed to init audio recorder");
        // recorder.start().expect("Failed to start recording");
        //
        // while running.load(Ordering::SeqCst) {
        //     let frame = recorder.read().expect("Failed to read audio frame");
        //     let keyword_index = porcupine.process(&frame)
        //         .expect("Failed to process audio frame");
        //     if keyword_index >= 0 {
        //         // Wake word detected!
        //         crate::commands::window::toggle_floating(&app);
        //     }
        // }
        //
        // recorder.stop().expect("Failed to stop recording");

        // For now, just sleep until disabled
        while running.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }

        let _ = app; // Suppress unused warning
    }
}

impl Default for WakeWordDetector {
    fn default() -> Self {
        Self::new()
    }
}
