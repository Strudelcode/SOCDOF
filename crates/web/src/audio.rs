//! Interface sounds of the browser host.
//!
//! The reference plays a short click for interface actions (`sounds.playClick`), gated by the
//! account's `sound_enabled` and `sound_volume_percent` preferences. A browser tab can synthesise
//! that tone with the Web Audio API, so the switches of `Sound & Lautstärke` are audible instead of
//! only stored. The context is created once and reused: browsers allow only a handful per page, and
//! a suspended context (before the first gesture) is resumed on the next sound.

/// One lazily created audio context plus the last failure state.
#[derive(Default)]
pub struct Audio {
    context: Option<web_sys::AudioContext>,
    /// Set once the browser refused to create a context, so the host stops retrying every frame.
    unavailable: bool,
}

impl std::fmt::Debug for Audio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Audio")
            .field("ready", &self.context.is_some())
            .field("unavailable", &self.unavailable)
            .finish()
    }
}

impl Audio {
    /// Plays the interface click at `volume_percent` (`0`–`100`); silent at `0`.
    ///
    /// A missing or blocked audio context is not an error the user has to see: the click simply
    /// stays silent, exactly like a browser that blocks autoplay until the first interaction.
    pub fn click(&mut self, volume_percent: u8) {
        if volume_percent == 0 || self.unavailable {
            return;
        }
        let volume = (volume_percent.min(100) as f32 / 100.0) * 0.12;
        if self.context.is_none() {
            match web_sys::AudioContext::new() {
                Ok(context) => self.context = Some(context),
                Err(_) => {
                    self.unavailable = true;
                    return;
                }
            }
        }
        let Some(context) = self.context.as_ref() else {
            return;
        };
        if context.state() == web_sys::AudioContextState::Suspended {
            let _ = context.resume();
        }
        let Ok(oscillator) = context.create_oscillator() else {
            return;
        };
        let Ok(gain) = context.create_gain() else {
            return;
        };
        let start = context.current_time();
        oscillator.set_type(web_sys::OscillatorType::Sine);
        oscillator.frequency().set_value(880.0);
        gain.gain().set_value(volume);
        // A short fade keeps the click from ending in a pop. A blocked ramp leaves the constant
        // gain in place, which is still a quiet, valid click.
        let _ = gain.gain().set_value_at_time(volume, start);
        let _ = gain.gain().linear_ramp_to_value_at_time(0.0, start + 0.07);
        if oscillator
            .connect_with_audio_node(&gain)
            .and_then(|_| gain.connect_with_audio_node(&context.destination()))
            .is_err()
        {
            return;
        }
        if oscillator.start().is_err() {
            return;
        }
        let _ = oscillator.stop_with_when(start + 0.08);
        // A tab cannot record its own speakers; the counter lets the parity scripts and the preview
        // prove that a tone was started (and that the mute really stops it).
        if let Some(window) = web_sys::window() {
            let key = wasm_bindgen::JsValue::from_str("__socdofSoundClicks");
            let played = js_sys::Reflect::get(&window, &key)
                .ok()
                .and_then(|value| value.as_f64())
                .unwrap_or(0.0);
            let _ = js_sys::Reflect::set(&window, &key, &(played + 1.0).into());
        }
    }
}
