export type SoundName =
  | 'click'
  | 'select'
  | 'deal'
  | 'chip'
  | 'luck'
  | 'win'
  | 'lose'
  | 'error';

let enabled = true;
let ctx: AudioContext | null = null;

export function setSoundEnabled(value: boolean) {
  enabled = value;
}

function getContext(): AudioContext | null {
  if (!enabled || typeof window === 'undefined') return null;
  try {
    if (!ctx) {
      const Ctor = window.AudioContext ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
      if (!Ctor) return null;
      ctx = new Ctor();
    }
    if (ctx.state === 'suspended') void ctx.resume();
    return ctx;
  } catch {
    return null;
  }
}

function tone(
  audio: AudioContext,
  freq: number,
  duration: number,
  options: { type?: OscillatorType; gain?: number; delay?: number; slideTo?: number } = {},
) {
  const { type = 'sine', gain = 0.035, delay = 0, slideTo } = options;
  const t0 = audio.currentTime + delay;
  const osc = audio.createOscillator();
  const env = audio.createGain();
  osc.type = type;
  osc.frequency.setValueAtTime(freq, t0);
  if (slideTo) osc.frequency.exponentialRampToValueAtTime(Math.max(20, slideTo), t0 + duration);
  env.gain.setValueAtTime(0.0001, t0);
  env.gain.exponentialRampToValueAtTime(gain, t0 + 0.012);
  env.gain.exponentialRampToValueAtTime(0.0001, t0 + duration);
  osc.connect(env).connect(audio.destination);
  osc.start(t0);
  osc.stop(t0 + duration + 0.03);
}

function noise(audio: AudioContext, duration: number, gain: number, delay = 0, filterFreq = 1400) {
  const t0 = audio.currentTime + delay;
  const frames = Math.floor(audio.sampleRate * duration);
  const buffer = audio.createBuffer(1, frames, audio.sampleRate);
  const data = buffer.getChannelData(0);
  for (let i = 0; i < frames; i++) data[i] = (Math.random() * 2 - 1) * (1 - i / frames);
  const source = audio.createBufferSource();
  source.buffer = buffer;
  const filter = audio.createBiquadFilter();
  filter.type = 'bandpass';
  filter.frequency.value = filterFreq;
  filter.Q.value = 0.9;
  const env = audio.createGain();
  env.gain.setValueAtTime(gain, t0);
  env.gain.exponentialRampToValueAtTime(0.0001, t0 + duration);
  source.connect(filter).connect(env).connect(audio.destination);
  source.start(t0);
}

export function playSound(name: SoundName) {
  const audio = getContext();
  if (!audio) return;
  try {
    switch (name) {
      case 'click':
        tone(audio, 520, 0.055, { type: 'triangle', gain: 0.03, slideTo: 360 });
        break;
      case 'select':
        tone(audio, 760, 0.05, { type: 'triangle', gain: 0.025, slideTo: 600 });
        break;
      case 'deal':
        noise(audio, 0.09, 0.045, 0, 1500);
        tone(audio, 150, 0.08, { type: 'sine', gain: 0.035 });
        break;
      case 'chip':
        noise(audio, 0.035, 0.035, 0, 3300);
        noise(audio, 0.035, 0.025, 0.055, 3800);
        break;
      case 'luck':
        tone(audio, 784, 0.3, { type: 'sine', gain: 0.04, delay: 0 });
        tone(audio, 1175, 0.34, { type: 'sine', gain: 0.034, delay: 0.085 });
        tone(audio, 1568, 0.45, { type: 'sine', gain: 0.028, delay: 0.17 });
        break;
      case 'win':
        [523, 659, 784, 1047].forEach((freq, i) =>
          tone(audio, freq, 0.42, { type: 'triangle', gain: 0.035, delay: i * 0.09 }),
        );
        break;
      case 'lose':
        tone(audio, 392, 0.32, { type: 'sawtooth', gain: 0.02, slideTo: 280 });
        tone(audio, 262, 0.45, { type: 'sawtooth', gain: 0.018, delay: 0.18, slideTo: 190 });
        break;
      case 'error':
        tone(audio, 170, 0.13, { type: 'square', gain: 0.018, slideTo: 140 });
        break;
    }
  } catch {
    // Audio is a nicety; never let it block gameplay.
  }
}
