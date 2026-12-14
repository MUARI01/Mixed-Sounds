use crate::win_audio::{LoopbackTarget, ProcessLoopbackHandle};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, Stream, StreamConfig};
use ringbuf::traits::{Consumer, Observer, Producer, Split};
use ringbuf::{HeapCons, HeapProd, HeapRb};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ChannelMode {
    Stereo = 0,
    Mono = 1,
    LeftOnly = 2,
    RightOnly = 3,
}

impl ChannelMode {
    pub fn from_u8(val: u8) -> Self {
        match val {
            1 => Self::Mono,
            2 => Self::LeftOnly,
            3 => Self::RightOnly,
            _ => Self::Stereo,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Stereo => "Stereo",
            Self::Mono => "Mono",
            Self::LeftOnly => "Sadece Sol (L)",
            Self::RightOnly => "Sadece Sağ (R)",
        }
    }
}

pub struct TargetMetrics {
    pub peak: AtomicU32,
    pub volume: AtomicU32,
    pub muted: AtomicBool,
    pub channel_mode: AtomicU8,
    pub latency_ms: AtomicU32,
    pub active: AtomicBool,
    pub error: AtomicBool,
}

impl TargetMetrics {
    pub fn new(volume: f32, latency_ms: u32, channel_mode: u8) -> Arc<Self> {
        Arc::new(Self {
            peak: AtomicU32::new(0.0_f32.to_bits()),
            volume: AtomicU32::new(volume.to_bits()),
            muted: AtomicBool::new(false),
            channel_mode: AtomicU8::new(channel_mode),
            latency_ms: AtomicU32::new(latency_ms),
            active: AtomicBool::new(false),
            error: AtomicBool::new(false),
        })
    }
}

pub fn set_atomic_f32(target: &AtomicU32, val: f32) {
    target.store(val.to_bits(), Ordering::Relaxed);
}

pub fn get_atomic_f32(target: &AtomicU32) -> f32 {
    f32::from_bits(target.load(Ordering::Relaxed))
}

pub struct AudioRouter {
    _process_captures: Vec<ProcessLoopbackHandle>,
    _mixer_thread: Option<AudioMixerThread>,
    _output_streams: Vec<Stream>,
    pub primary_peak: Arc<AtomicU32>,
    pub is_running: Arc<AtomicBool>,
    pub input_error: Arc<AtomicBool>,
}

struct AudioMixerThread {
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<JoinHandle<()>>,
}

impl AudioMixerThread {
    fn start(
        mut inputs: Vec<HeapCons<f32>>,
        mut outputs: Vec<HeapProd<f32>>,
        primary_peak: Arc<AtomicU32>,
    ) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_worker = Arc::clone(&stop_flag);
        let join_handle = std::thread::spawn(move || {
            let source_gain = 1.0 / (inputs.len() as f32).sqrt();
            let mut mixed = Vec::with_capacity(2 * 1024);

            while !stop_worker.load(Ordering::Relaxed) {
                let available_frames = mix_available_frames(&mut inputs, &mut mixed, source_gain);
                if available_frames == 0 {
                    std::thread::sleep(Duration::from_millis(1));
                    continue;
                }

                push_normalized_multi(&mixed, 2, &mut outputs, &primary_peak);
            }
        });

        Self {
            stop_flag,
            join_handle: Some(join_handle),
        }
    }

    fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for AudioMixerThread {
    fn drop(&mut self) {
        self.stop();
    }
}

fn mix_available_frames(
    inputs: &mut [HeapCons<f32>],
    mixed: &mut Vec<f32>,
    source_gain: f32,
) -> usize {
    let frames = inputs
        .iter()
        .map(|input| input.occupied_len() / 2)
        .min()
        .unwrap_or(0)
        .min(1024);
    if frames == 0 {
        return 0;
    }

    mixed.resize(frames * 2, 0.0);
    for frame in mixed.chunks_exact_mut(2) {
        let mut left = 0.0;
        let mut right = 0.0;
        for input in inputs.iter_mut() {
            left += input.try_pop().unwrap_or(0.0);
            right += input.try_pop().unwrap_or(0.0);
        }
        frame[0] = left * source_gain;
        frame[1] = right * source_gain;
    }
    frames
}

pub struct LatencyTest {
    _streams: Vec<Stream>,
    finishes_at: Instant,
    error: Arc<AtomicBool>,
}

impl LatencyTest {
    pub fn start(targets: &[(&Device, u32)]) -> Result<Self, String> {
        if targets.is_empty() {
            return Err("Gecikme testi için en az bir çıkış seçin".into());
        }

        let start_at = Instant::now() + Duration::from_millis(300);
        let max_delay_ms = targets.iter().map(|(_, delay)| *delay).max().unwrap_or(0);
        let error = Arc::new(AtomicBool::new(false));
        let mut streams = Vec::with_capacity(targets.len());

        for (device, delay_ms) in targets {
            streams.push(build_latency_test_stream(
                device,
                start_at,
                *delay_ms,
                Arc::clone(&error),
            )?);
        }

        for stream in &streams {
            stream
                .play()
                .map_err(|error| format!("Gecikme test sesi başlatılamadı: {error}"))?;
        }

        Ok(Self {
            _streams: streams,
            finishes_at: start_at + Duration::from_millis(u64::from(max_delay_ms) + 250),
            error,
        })
    }

    pub fn is_finished(&self) -> bool {
        Instant::now() >= self.finishes_at
    }

    pub fn has_error(&self) -> bool {
        self.error.load(Ordering::Relaxed)
    }
}

impl AudioRouter {
    pub fn new() -> Self {
        Self {
            _process_captures: Vec::new(),
            _mixer_thread: None,
            _output_streams: Vec::new(),
            primary_peak: Arc::new(AtomicU32::new(0.0_f32.to_bits())),
            is_running: Arc::new(AtomicBool::new(false)),
            input_error: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn list_output_devices() -> Vec<(String, Device)> {
        let host = cpal::default_host();
        let Ok(devices) = host.output_devices() else {
            return Vec::new();
        };
        devices
            .filter_map(|dev| dev.name().ok().map(|name| (name, dev)))
            .collect()
    }

    pub fn default_output_name() -> Option<String> {
        cpal::default_host()
            .default_output_device()
            .and_then(|d| d.name().ok())
    }

    fn build_target_streams(
        &self,
        in_rate: f64,
        targets: &[(&Device, Arc<TargetMetrics>)],
    ) -> Result<(Vec<HeapProd<f32>>, Vec<Stream>), String> {
        if targets.is_empty() {
            return Err("En az bir ikincil çıkış cihazı ekleyin".into());
        }

        let mut producers: Vec<HeapProd<f32>> = Vec::with_capacity(targets.len());
        let mut out_streams: Vec<Stream> = Vec::with_capacity(targets.len());

        for (sec_dev, t_metrics) in targets {
            t_metrics.error.store(false, Ordering::Relaxed);
            t_metrics.active.store(false, Ordering::Relaxed);

            let rb = HeapRb::<f32>::new(48_000 * 2 * 2);
            let (prod, cons) = rb.split();

            match build_target_output_stream(sec_dev, in_rate, cons, Arc::clone(t_metrics)) {
                Ok(stream) => {
                    t_metrics.active.store(true, Ordering::Relaxed);
                    producers.push(prod);
                    out_streams.push(stream);
                }
                Err(_) => {
                    t_metrics.error.store(true, Ordering::Relaxed);
                }
            }
        }

        if out_streams.is_empty() {
            return Err("Seçili ikincil cihazların hiçbirine bağlanılamadı".into());
        }

        Ok((producers, out_streams))
    }

    pub fn start_loopback_sources(
        &mut self,
        sources: &[LoopbackTarget],
        targets: &[(&Device, Arc<TargetMetrics>)],
    ) -> Result<usize, String> {
        self.stop();
        self.input_error.store(false, Ordering::Relaxed);
        if sources.is_empty() {
            return Err("En az bir ses kaynağı seçin".into());
        }

        let (producers, out_streams) = self.build_target_streams(48_000.0, targets)?;

        let (capture_handles, mixer_thread) = if sources.len() == 1 {
            let handle = match ProcessLoopbackHandle::start(
                sources[0],
                producers,
                Arc::clone(&self.primary_peak),
                Arc::clone(&self.input_error),
            ) {
                Ok(handle) => handle,
                Err(error) => {
                    for (_, metrics) in targets {
                        metrics.active.store(false, Ordering::Relaxed);
                    }
                    return Err(error);
                }
            };
            (vec![handle], None)
        } else {
            let mut inputs = Vec::with_capacity(sources.len());
            let mut handles = Vec::with_capacity(sources.len());
            for source in sources {
                let rb = HeapRb::<f32>::new(48_000 * 2 * 2);
                let (producer, consumer) = rb.split();
                let source_peak = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
                match ProcessLoopbackHandle::start(
                    *source,
                    vec![producer],
                    source_peak,
                    Arc::clone(&self.input_error),
                ) {
                    Ok(handle) => {
                        inputs.push(consumer);
                        handles.push(handle);
                    }
                    Err(error) => {
                        for (_, metrics) in targets {
                            metrics.active.store(false, Ordering::Relaxed);
                        }
                        return Err(error);
                    }
                }
            }
            (
                handles,
                Some(AudioMixerThread::start(
                    inputs,
                    producers,
                    Arc::clone(&self.primary_peak),
                )),
            )
        };

        for stream in &out_streams {
            if let Err(error) = stream.play() {
                for (_, metrics) in targets {
                    metrics.active.store(false, Ordering::Relaxed);
                    metrics.error.store(true, Ordering::Relaxed);
                }
                return Err(error.to_string());
            }
        }

        let active_count = out_streams.len();
        self._process_captures = capture_handles;
        self._mixer_thread = mixer_thread;
        self._output_streams = out_streams;
        self.is_running.store(true, Ordering::Relaxed);
        Ok(active_count)
    }

    pub fn stop(&mut self) {
        for mut cap in self._process_captures.drain(..) {
            cap.stop();
        }
        if let Some(mut mixer) = self._mixer_thread.take() {
            mixer.stop();
        }
        self._output_streams.clear();
        self.is_running.store(false, Ordering::Relaxed);
        set_atomic_f32(&self.primary_peak, 0.0);
    }
}

fn build_latency_test_stream(
    device: &Device,
    start_at: Instant,
    delay_ms: u32,
    error: Arc<AtomicBool>,
) -> Result<Stream, String> {
    let supported = device
        .default_output_config()
        .map_err(|error| format!("Test cihazı yapılandırması okunamadı: {error}"))?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = config.channels as usize;
    let sample_rate = config.sample_rate.0 as f64;
    let tone_start = start_at + Duration::from_millis(u64::from(delay_ms));

    let stream = match sample_format {
        SampleFormat::F32 => {
            let callback_error = Arc::clone(&error);
            let mut tone = LatencyTestTone::new(tone_start, sample_rate);
            device.build_output_stream(
                &config,
                move |data: &mut [f32], _| {
                    tone.render_f32(data, channels);
                },
                move |_| callback_error.store(true, Ordering::Relaxed),
                None,
            )
        }
        SampleFormat::I16 => {
            let callback_error = Arc::clone(&error);
            let mut tone = LatencyTestTone::new(tone_start, sample_rate);
            device.build_output_stream(
                &config,
                move |data: &mut [i16], _| {
                    tone.render_i16(data, channels);
                },
                move |_| callback_error.store(true, Ordering::Relaxed),
                None,
            )
        }
        _ => return Err("Test sesi için desteklenmeyen ses biçimi".into()),
    }
    .map_err(|error| format!("Test sesi için çıkış akışı kurulamadı: {error}"))?;

    Ok(stream)
}

struct LatencyTestTone {
    starts_at: Instant,
    sample_rate: f64,
    next_frame: Option<i64>,
}

impl LatencyTestTone {
    fn new(starts_at: Instant, sample_rate: f64) -> Self {
        Self {
            starts_at,
            sample_rate,
            next_frame: None,
        }
    }

    fn synchronize(&mut self, now: Instant) {
        if self.next_frame.is_none() {
            let elapsed = if now >= self.starts_at {
                now.duration_since(self.starts_at).as_secs_f64()
            } else {
                -self.starts_at.duration_since(now).as_secs_f64()
            };
            self.next_frame = Some((elapsed * self.sample_rate).round() as i64);
        }
    }

    fn next_sample(&mut self) -> f32 {
        let frame = self.next_frame.unwrap_or_default();
        self.next_frame = Some(frame + 1);
        latency_test_sample(frame, self.sample_rate)
    }

    fn render_f32(&mut self, data: &mut [f32], channels: usize) {
        self.synchronize(Instant::now());
        for frame in data.chunks_mut(channels) {
            frame.fill(self.next_sample());
        }
    }

    fn render_i16(&mut self, data: &mut [i16], channels: usize) {
        self.synchronize(Instant::now());
        for frame in data.chunks_mut(channels) {
            let sample = (self.next_sample() * i16::MAX as f32) as i16;
            frame.fill(sample);
        }
    }
}

fn latency_test_sample(frame: i64, sample_rate: f64) -> f32 {
    const TONE_DURATION_SECONDS: f64 = 0.15;
    const FADE_DURATION_SECONDS: f64 = 0.005;
    const FREQUENCY_HZ: f64 = 880.0;
    const TONE_LEVEL: f32 = 0.1;

    let tone_frames = (TONE_DURATION_SECONDS * sample_rate) as i64;
    if !(0..tone_frames).contains(&frame) {
        return 0.0;
    }

    let tone_time = frame as f64 / sample_rate;
    let fade_frames = (FADE_DURATION_SECONDS * sample_rate) as i64;
    let fade = (frame as f64 / fade_frames as f64)
        .min((tone_frames - frame) as f64 / fade_frames as f64)
        .clamp(0.0, 1.0);
    (std::f64::consts::TAU * FREQUENCY_HZ * tone_time).sin() as f32 * fade as f32 * TONE_LEVEL
}

fn build_target_output_stream(
    secondary: &Device,
    in_rate: f64,
    mut cons: HeapCons<f32>,
    metrics_out: Arc<TargetMetrics>,
) -> Result<Stream, String> {
    let out_supported = secondary
        .default_output_config()
        .map_err(|e| format!("Cihaz yapılandırması okunamadı: {e}"))?;

    let out_format = out_supported.sample_format();
    let out_cfg: StreamConfig = out_supported.into();
    let out_rate = out_cfg.sample_rate.0 as f64;
    let out_channels = out_cfg.channels as usize;

    let ratio = in_rate / out_rate;
    let mut phase = 0.0_f64;
    let mut last_frame = [0.0_f32; 2];
    let mut next_frame = [0.0_f32; 2];
    let mut primed = false;
    let mut previous_latency_ms = metrics_out.latency_ms.load(Ordering::Relaxed);

    let render_metrics = Arc::clone(&metrics_out);
    let mut render_stereo = move |frames: usize, out_buf: &mut Vec<f32>| {
        out_buf.clear();
        out_buf.resize(frames * out_channels, 0.0);

        let latency_ms = render_metrics.latency_ms.load(Ordering::Relaxed) as usize;
        let target_stereo_samples = (latency_ms * (in_rate as usize) * 2) / 1000;
        if latency_ms as u32 != previous_latency_ms {
            let previous_target_samples =
                (previous_latency_ms as usize * (in_rate as usize) * 2) / 1000;
            if target_stereo_samples < previous_target_samples {
                trim_buffer_to_target(&mut cons, target_stereo_samples);
            }
            previous_latency_ms = latency_ms as u32;
            primed = false;
            phase = 0.0;
        }

        let available = cons.occupied_len();

        if !primed {
            if available < target_stereo_samples + 128 {
                set_atomic_f32(&render_metrics.peak, 0.0);
                return;
            }
            last_frame = [cons.try_pop().unwrap_or(0.0), cons.try_pop().unwrap_or(0.0)];
            next_frame = [cons.try_pop().unwrap_or(0.0), cons.try_pop().unwrap_or(0.0)];
            primed = true;
        }

        let max_allowed = target_stereo_samples + ((in_rate as usize) / 15) * 2;
        if available > max_allowed {
            let excess = (available - target_stereo_samples) & !1;
            cons.skip(excess);
        }

        let muted = render_metrics.muted.load(Ordering::Relaxed);
        let mode = ChannelMode::from_u8(render_metrics.channel_mode.load(Ordering::Relaxed));
        let raw_vol = get_atomic_f32(&render_metrics.volume);
        let gain = if muted {
            0.0
        } else if raw_vol <= 1.0 {
            raw_vol * raw_vol
        } else {
            raw_vol
        };

        let mut peak = 0.0_f32;

        for f in 0..frames {
            while phase >= 1.0 {
                phase -= 1.0;
                last_frame = next_frame;
                if cons.occupied_len() >= 2 {
                    next_frame = [cons.try_pop().unwrap_or(0.0), cons.try_pop().unwrap_or(0.0)];
                } else {
                    next_frame = [0.0, 0.0];
                    if latency_ms > 0 {
                        primed = false;
                    }
                }
            }

            let t = phase as f32;
            let mut l = soft_limit((last_frame[0] + (next_frame[0] - last_frame[0]) * t) * gain);
            let mut r = soft_limit((last_frame[1] + (next_frame[1] - last_frame[1]) * t) * gain);

            match mode {
                ChannelMode::Stereo => {}
                ChannelMode::Mono => {
                    let m = (l + r) * 0.5;
                    l = m;
                    r = m;
                }
                ChannelMode::LeftOnly => {
                    r = 0.0;
                }
                ChannelMode::RightOnly => {
                    l = 0.0;
                }
            }

            peak = peak.max(l.abs()).max(r.abs());

            if out_channels == 1 {
                out_buf[f] = (l + r) * 0.5;
            } else {
                out_buf[f * out_channels] = l;
                out_buf[f * out_channels + 1] = r;
            }

            phase += ratio;
        }

        let prev_peak = get_atomic_f32(&render_metrics.peak);
        set_atomic_f32(&render_metrics.peak, peak.max(prev_peak * 0.85));
    };

    let err_flag = Arc::clone(&metrics_out);
    let mut scratch = Vec::with_capacity(4096);

    let stream = match out_format {
        SampleFormat::F32 => secondary.build_output_stream(
            &out_cfg,
            move |data: &mut [f32], _| {
                let frames = data.len() / out_channels;
                render_stereo(frames, &mut scratch);
                data.copy_from_slice(&scratch[..data.len()]);
            },
            move |_| {
                err_flag.error.store(true, Ordering::Relaxed);
                err_flag.active.store(false, Ordering::Relaxed);
            },
            None,
        ),
        SampleFormat::I16 => secondary.build_output_stream(
            &out_cfg,
            move |data: &mut [i16], _| {
                let frames = data.len() / out_channels;
                render_stereo(frames, &mut scratch);
                for (dst, &src) in data.iter_mut().zip(scratch.iter()) {
                    *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
                }
            },
            move |_| {
                err_flag.error.store(true, Ordering::Relaxed);
                err_flag.active.store(false, Ordering::Relaxed);
            },
            None,
        ),
        _ => return Err("Desteklenmeyen ses formatı".into()),
    }
    .map_err(|e| format!("Çıkış akışı kurulamadı: {e}"))?;

    Ok(stream)
}

fn soft_limit(x: f32) -> f32 {
    if x.abs() > 0.88 {
        x.signum() * (0.88 + (x.abs() - 0.88).tanh() * 0.12)
    } else {
        x
    }
}

fn trim_buffer_to_target(cons: &mut HeapCons<f32>, target_samples: usize) {
    let available = cons.occupied_len();
    if available > target_samples {
        cons.skip((available - target_samples) & !1);
    }
}

pub(crate) fn push_normalized_multi(
    data: &[f32],
    channels: usize,
    producers: &mut [HeapProd<f32>],
    primary_peak: &AtomicU32,
) {
    let mut peak = 0.0_f32;
    if channels == 1 {
        for &s in data {
            peak = peak.max(s.abs());
            for prod in producers.iter_mut() {
                let _ = prod.try_push(s);
                let _ = prod.try_push(s);
            }
        }
    } else {
        for frame in data.chunks_exact(channels) {
            let l = frame[0];
            let r = frame[1];
            peak = peak.max(l.abs()).max(r.abs());
            for prod in producers.iter_mut() {
                let _ = prod.try_push(l);
                let _ = prod.try_push(r);
            }
        }
    }
    let prev = get_atomic_f32(primary_peak);
    set_atomic_f32(primary_peak, peak.max(prev * 0.85));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowering_latency_discards_oldest_buffered_audio_immediately() {
        let rb = HeapRb::<f32>::new(16);
        let (mut prod, mut cons) = rb.split();
        for sample in 0..12 {
            prod.try_push(sample as f32).unwrap();
        }

        trim_buffer_to_target(&mut cons, 4);

        assert_eq!(cons.occupied_len(), 4);
        assert_eq!(cons.try_pop(), Some(8.0));
    }

    #[test]
    fn latency_test_tone_starts_after_selected_delay_and_is_short() {
        let sample_rate = 48_000.0;
        assert_eq!(latency_test_sample(-48, sample_rate), 0.0);
        assert!(latency_test_sample(1104, sample_rate).abs() > 0.01);
        assert_eq!(latency_test_sample(7680, sample_rate), 0.0);
    }

    #[test]
    fn latency_test_tone_uses_ten_percent_level() {
        let sample = latency_test_sample(1214, 48_000.0);

        assert!((sample - 0.1).abs() < 0.01);
    }

    #[test]
    fn latency_test_tone_phase_continues_across_audio_buffers() {
        let mut tone = LatencyTestTone::new(Instant::now(), 48_000.0);
        tone.next_frame = Some(1213);
        let first = tone.next_sample();
        let second = tone.next_sample();

        assert!((second - first).abs() < 0.02);
    }

    #[test]
    fn audio_mixer_sums_selected_sources_into_stereo_frames() {
        let rb_a = HeapRb::<f32>::new(8);
        let rb_b = HeapRb::<f32>::new(8);
        let (mut prod_a, cons_a) = rb_a.split();
        let (mut prod_b, cons_b) = rb_b.split();
        for sample in [1.0, 0.0, 1.0, 0.0] {
            prod_a.try_push(sample).unwrap();
        }
        for sample in [0.0, 1.0, 0.0, 1.0] {
            prod_b.try_push(sample).unwrap();
        }
        let mut inputs = vec![cons_a, cons_b];
        let mut mixed = Vec::new();
        let gain = 1.0 / (inputs.len() as f32).sqrt();

        assert_eq!(mix_available_frames(&mut inputs, &mut mixed, gain), 2);
        assert_eq!(mixed.len(), 4);
        assert!((mixed[0] - gain).abs() < f32::EPSILON);
        assert!((mixed[1] - gain).abs() < f32::EPSILON);
        assert!((mixed[2] - gain).abs() < f32::EPSILON);
        assert!((mixed[3] - gain).abs() < f32::EPSILON);
    }
}
